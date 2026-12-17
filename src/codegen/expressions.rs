use inkwell::{FloatPredicate, IntPredicate, types::BasicTypeEnum, values::BasicValueEnum};

use crate::{
    errors::TppResult,
    semantic::ast::{BinaryOperator, DataType, Expr, UnaryOperator},
    span::Span,
};

use super::Generator;

impl<'ctx, 'src> Generator<'ctx, 'src> {
    pub(super) fn emit_expr(&mut self, expr: &Expr) -> TppResult<BasicValueEnum<'ctx>> {
        match expr {
            Expr::Literal(ty, span) => self.emit_literal(ty, span),
            Expr::Variable {
                s_id,
                indexes,
                access_span,
            } => {
                let Some(info) = self.variables.get(s_id).cloned() else {
                    return Err(self.unexpected_error(
                        Some(access_span.clone()),
                        format_args!("variável #{} não encontrada no codegen", s_id.get_inner()),
                    ));
                };

                if indexes.is_empty() && matches!(info.d_type, DataType::ArrayOf(..)) {
                    return Ok(info.ptr.into());
                }

                let ptr = self.emit_lvalue(expr)?;
                let d_type = self.pointer_value_type(expr)?;
                // matrix partial indexing lowered to a ptr rather than the actual type
                if matches!(d_type, BasicTypeEnum::ArrayType(_)) {
                    return Ok(ptr.into());
                }
                self.map_llvm_err(
                    self.builder.build_load(d_type, ptr, "var.load"),
                    Some(access_span.clone()),
                    "build_load",
                )
            }
            Expr::Unary {
                operator,
                operand,
                span,
            } => {
                let value = self.emit_expr(operand)?;
                match operator {
                    UnaryOperator::Neg => match value {
                        BasicValueEnum::FloatValue(v) => Ok(self
                            .map_llvm_err(
                                self.builder.build_float_neg(v, "fneg"),
                                Some(span.clone()),
                                "build_float_neg",
                            )?
                            .into()),
                        BasicValueEnum::IntValue(v) => {
                            let v = if v.get_type().get_bit_width() == 1 {
                                self.map_llvm_err(
                                    self.builder.build_int_z_extend(v, self.context.i32_type(), "zext"),
                                    Some(span.clone()),
                                    "build_int_z_extend (unary neg)",
                                )?
                            } else {
                                v
                            };
                            Ok(self
                                .map_llvm_err(
                                    self.builder.build_int_neg(v, "ineg"),
                                    Some(span.clone()),
                                    "build_int_neg",
                                )?
                                .into())
                        }
                        _ => Err(self.unexpected_error(
                            Some(span.clone()),
                            format_args!("tipo inválido para negação unária: {}", value.get_type()),
                        )),
                    },
                    UnaryOperator::Not => {
                        let value = self.to_bool(value, Some(span.clone()))?;
                        Ok(self
                            .map_llvm_err(self.builder.build_not(value, "not"), Some(span.clone()), "build_not")?
                            .into())
                    }
                }
            }
            Expr::Binary {
                operator,
                left_hand,
                right_hand,
                span,
            } => self.emit_binary(operator, left_hand, right_hand, span),
            Expr::FuncCall { s_id, params, span } => self.emit_call(s_id, params, span),
            Expr::Tuple(items, span) => {
                let values = items
                    .iter()
                    .map(|item| self.emit_expr(item))
                    .collect::<TppResult<Vec<_>>>()?;
                let fields = values.iter().map(BasicValueEnum::get_type).collect::<Vec<_>>();
                let struct_ty = self.context.struct_type(&fields, false);
                let mut aggregate = struct_ty.const_zero();
                for (i, value) in values.into_iter().enumerate() {
                    aggregate = self
                        .map_llvm_err(
                            self.builder
                                .build_insert_value(aggregate, value, i as u32, "tuple.insert"),
                            Some(span.clone()),
                            "build_insert_value (tupla)",
                        )?
                        .into_struct_value();
                }
                Ok(aggregate.into())
            }
            Expr::ArrayInit(_, span) => Err(self.unexpected_error(
                Some(span.clone()),
                "inicializador de array não pode ser emitido como expressão",
            )),
        }
    }

    fn emit_literal(&self, ty: &DataType, span: &Span) -> TppResult<BasicValueEnum<'ctx>> {
        let text = span.slice(self.source).trim();
        match ty {
            DataType::Integer => {
                let value = text.parse::<i64>().map_err(|err| {
                    self.unexpected_error(
                        Some(span.clone()),
                        format_args!("literal inteiro inválido `{text}`: {err}"),
                    )
                })?;
                Ok(self.context.i32_type().const_int(value as u64, true).into())
            }
            DataType::Float => {
                let value = text.parse::<f64>().map_err(|err| {
                    self.unexpected_error(
                        Some(span.clone()),
                        format_args!("literal flutuante inválido `{text}`: {err}"),
                    )
                })?;
                Ok(self.context.f32_type().const_float(value).into())
            }
            _ => Err(self.unexpected_error(Some(span.clone()), format_args!("literal com tipo inesperado `{ty}`"))),
        }
    }

    fn emit_binary(
        &mut self,
        op: &BinaryOperator,
        left: &Expr,
        right: &Expr,
        span: &Span,
    ) -> TppResult<BasicValueEnum<'ctx>> {
        let lhs = self.emit_expr(left)?;
        match op {
            BinaryOperator::And | BinaryOperator::Or => {
                let lhs = self.to_bool(lhs, Some(left.span()))?;
                let Some(function) = self.current_function else {
                    return Err(self.unexpected_error(Some(span.clone()), "expressão lógica fora de função"));
                };
                let Some(lhs_block) = self.builder.get_insert_block() else {
                    return Err(self.unexpected_error(Some(span.clone()), "bloco LLVM ausente em expressão lógica"));
                };

                let rhs_block = self.context.append_basic_block(function, "logic.rhs");
                let end_block = self.context.append_basic_block(function, "logic.end");
                let is_and = matches!(op, BinaryOperator::And);

                if is_and {
                    self.map_llvm_err(
                        self.builder.build_conditional_branch(lhs, rhs_block, end_block),
                        Some(span.clone()),
                        "build_conditional_branch (and)",
                    )?;
                } else {
                    self.map_llvm_err(
                        self.builder.build_conditional_branch(lhs, end_block, rhs_block),
                        Some(span.clone()),
                        "build_conditional_branch (or)",
                    )?;
                }

                self.builder.position_at_end(rhs_block);
                let rhs_value = self.emit_expr(right)?;
                let rhs = self.to_bool(rhs_value, Some(right.span()))?;
                let Some(rhs_end) = self.builder.get_insert_block() else {
                    return Err(self.unexpected_error(Some(span.clone()), "bloco LLVM ausente após rhs lógico"));
                };
                let rhs_terminated = self.current_block_terminated();
                if !rhs_terminated {
                    self.map_llvm_err(
                        self.builder.build_unconditional_branch(end_block),
                        Some(span.clone()),
                        "build_unconditional_branch (logic.end)",
                    )?;
                }

                self.builder.position_at_end(end_block);
                let phi = self.map_llvm_err(
                    self.builder.build_phi(self.context.bool_type(), "logic.result"),
                    Some(span.clone()),
                    "build_phi (logic)",
                )?;
                let short_value = self.context.bool_type().const_int(u64::from(!is_and), false);
                if rhs_terminated {
                    phi.add_incoming(&[(&short_value, lhs_block)]);
                } else {
                    phi.add_incoming(&[(&short_value, lhs_block), (&rhs, rhs_end)]);
                }
                Ok(phi.as_basic_value())
            }
            _ => {
                let rhs = self.emit_expr(right)?;
                let is_float =
                    matches!(lhs, BasicValueEnum::FloatValue(_)) || matches!(rhs, BasicValueEnum::FloatValue(_));

                if is_float {
                    let lhs = self
                        .cast_value(lhs, self.context.f32_type().into(), Some(left.span()))?
                        .into_float_value();
                    let rhs = self
                        .cast_value(rhs, self.context.f32_type().into(), Some(right.span()))?
                        .into_float_value();
                    let s = Some(span.clone());
                    Ok(match op {
                        BinaryOperator::Sum => self
                            .map_llvm_err(self.builder.build_float_add(lhs, rhs, "fadd"), s, "build_float_add")?
                            .into(),
                        BinaryOperator::Sub => self
                            .map_llvm_err(self.builder.build_float_sub(lhs, rhs, "fsub"), s, "build_float_sub")?
                            .into(),
                        BinaryOperator::Mult => self
                            .map_llvm_err(self.builder.build_float_mul(lhs, rhs, "fmul"), s, "build_float_mul")?
                            .into(),
                        BinaryOperator::Div => self
                            .map_llvm_err(self.builder.build_float_div(lhs, rhs, "fdiv"), s, "build_float_div")?
                            .into(),
                        BinaryOperator::LessThan => self
                            .map_llvm_err(
                                self.builder.build_float_compare(FloatPredicate::OLT, lhs, rhs, "fcmp"),
                                s,
                                "build_float_compare",
                            )?
                            .into(),
                        BinaryOperator::GreaterThan => self
                            .map_llvm_err(
                                self.builder.build_float_compare(FloatPredicate::OGT, lhs, rhs, "fcmp"),
                                s,
                                "build_float_compare",
                            )?
                            .into(),
                        BinaryOperator::LessOrEq => self
                            .map_llvm_err(
                                self.builder.build_float_compare(FloatPredicate::OLE, lhs, rhs, "fcmp"),
                                s,
                                "build_float_compare",
                            )?
                            .into(),
                        BinaryOperator::GreaterOrEq => self
                            .map_llvm_err(
                                self.builder.build_float_compare(FloatPredicate::OGE, lhs, rhs, "fcmp"),
                                s,
                                "build_float_compare",
                            )?
                            .into(),
                        BinaryOperator::EqualTo => self
                            .map_llvm_err(
                                self.builder.build_float_compare(FloatPredicate::OEQ, lhs, rhs, "fcmp"),
                                s,
                                "build_float_compare",
                            )?
                            .into(),
                        BinaryOperator::NotEqualTo => self
                            .map_llvm_err(
                                self.builder.build_float_compare(FloatPredicate::ONE, lhs, rhs, "fcmp"),
                                s,
                                "build_float_compare",
                            )?
                            .into(),
                        BinaryOperator::And | BinaryOperator::Or => unreachable!(),
                    })
                } else {
                    let lhs = self
                        .cast_value(lhs, self.context.i32_type().into(), Some(left.span()))?
                        .into_int_value();
                    let rhs = self
                        .cast_value(rhs, self.context.i32_type().into(), Some(right.span()))?
                        .into_int_value();
                    let s = Some(span.clone());
                    Ok(match op {
                        BinaryOperator::Sum => self
                            .map_llvm_err(self.builder.build_int_add(lhs, rhs, "add"), s, "build_int_add")?
                            .into(),
                        BinaryOperator::Sub => self
                            .map_llvm_err(self.builder.build_int_sub(lhs, rhs, "sub"), s, "build_int_sub")?
                            .into(),
                        BinaryOperator::Mult => self
                            .map_llvm_err(self.builder.build_int_mul(lhs, rhs, "mul"), s, "build_int_mul")?
                            .into(),
                        BinaryOperator::Div => self
                            .map_llvm_err(
                                self.builder.build_int_signed_div(lhs, rhs, "sdiv"),
                                s,
                                "build_int_signed_div",
                            )?
                            .into(),
                        BinaryOperator::LessThan => self
                            .map_llvm_err(
                                self.builder.build_int_compare(IntPredicate::SLT, lhs, rhs, "icmp"),
                                s,
                                "build_int_compare",
                            )?
                            .into(),
                        BinaryOperator::GreaterThan => self
                            .map_llvm_err(
                                self.builder.build_int_compare(IntPredicate::SGT, lhs, rhs, "icmp"),
                                s,
                                "build_int_compare",
                            )?
                            .into(),
                        BinaryOperator::LessOrEq => self
                            .map_llvm_err(
                                self.builder.build_int_compare(IntPredicate::SLE, lhs, rhs, "icmp"),
                                s,
                                "build_int_compare",
                            )?
                            .into(),
                        BinaryOperator::GreaterOrEq => self
                            .map_llvm_err(
                                self.builder.build_int_compare(IntPredicate::SGE, lhs, rhs, "icmp"),
                                s,
                                "build_int_compare",
                            )?
                            .into(),
                        BinaryOperator::EqualTo => self
                            .map_llvm_err(
                                self.builder.build_int_compare(IntPredicate::EQ, lhs, rhs, "icmp"),
                                s,
                                "build_int_compare",
                            )?
                            .into(),
                        BinaryOperator::NotEqualTo => self
                            .map_llvm_err(
                                self.builder.build_int_compare(IntPredicate::NE, lhs, rhs, "icmp"),
                                s,
                                "build_int_compare",
                            )?
                            .into(),
                        BinaryOperator::And | BinaryOperator::Or => unreachable!(),
                    })
                }
            }
        }
    }
}
