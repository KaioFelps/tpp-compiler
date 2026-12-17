use inkwell::{types::BasicTypeEnum, values::PointerValue};

use crate::{
    errors::TppResult,
    semantic::{
        ast::{DataType, Decl, Expr},
        symbols::SymbolId,
    },
    span::Span,
};

use super::{Generator, VariableInfo, arrays::array_dimensions, statements::expand_expr_tuples};

impl<'ctx, 'src> Generator<'ctx, 'src> {
    pub(super) fn declare_global(
        &mut self,
        id: &SymbolId,
        name: &str,
        ty: &DataType,
        dimensions: &[Expr],
        span: &Span,
    ) -> TppResult<()> {
        let llvm_ty = self.llvm_type(ty, dimensions, Some(span.clone()))?;
        let global = self
            .module
            .add_global(llvm_ty, None, &format!("{name}.{}", id.get_inner()));
        global.set_initializer(&llvm_ty.const_zero());

        self.globals.insert(id.clone(), global);
        self.variables.insert(
            id.clone(),
            VariableInfo {
                ptr: global.as_pointer_value(),
                d_type: ty.clone(),
                storage_type: llvm_ty,
                is_array_parameter: false,
            },
        );
        Ok(())
    }

    /// Tries to emit a LLVM const global initializer.
    ///
    /// Returns `Ok(false)` when the initialization must be executed at runtime (in the begin of the main func)
    pub(super) fn try_emit_const_global_init(
        &mut self,
        targets: &[Expr],
        values: &[Expr],
        span: &Span,
    ) -> TppResult<bool> {
        let expanded_targets = expand_expr_tuples(targets);
        let expanded_values = expand_expr_tuples(values);

        if expanded_targets.len() != expanded_values.len() {
            return Ok(false);
        }

        let mut resolved = Vec::with_capacity(expanded_targets.len());
        for (target, value) in expanded_targets.iter().zip(expanded_values.iter()) {
            let Expr::Variable { s_id, indexes, .. } = target else {
                return Ok(false);
            };
            if !indexes.is_empty() {
                return Ok(false);
            }

            let Some(info) = self.variables.get(s_id) else {
                return Err(self.unexpected_error(
                    Some(span.clone()),
                    format_args!("variável global #{} não declarada no codegen", s_id.get_inner()),
                ));
            };
            let Some(&global) = self.globals.get(s_id) else {
                return Err(self.unexpected_error(
                    Some(span.clone()),
                    format_args!("global LLVM #{} ausente", s_id.get_inner()),
                ));
            };

            let constant = match value {
                Expr::ArrayInit(items, _) => match self.const_array_initializer(info.storage_type, items) {
                    Some(c) => c,
                    None => return Ok(false),
                },
                _ => match self.const_expr_as(value, info.storage_type) {
                    Some(c) => c,
                    None => return Ok(false),
                },
            };
            resolved.push((global, constant));
        }

        for (global, constant) in resolved {
            global.set_initializer(&constant);
        }
        Ok(true)
    }

    pub(super) fn emit_local_decl(&mut self, decl: &Decl) -> TppResult<()> {
        match decl {
            Decl::Var {
                s_id,
                identifier,
                d_type,
                dimensions,
                span,
                ..
            } => {
                let ty = self.llvm_type(d_type, dimensions, Some(span.clone()))?;
                let ptr =
                    self.alloca_in_entry(ty, &format!("{identifier}.{}", s_id.get_inner()), Some(span.clone()))?;
                self.variables.insert(
                    s_id.clone(),
                    VariableInfo {
                        ptr,
                        d_type: d_type.clone(),
                        storage_type: ty,
                        is_array_parameter: false,
                    },
                );
            }
            Decl::VarInit {
                targets,
                targets_values,
                span,
            } => self.emit_assignment(targets, targets_values, span)?,
            Decl::Func { span, .. } => {
                return Err(self.unexpected_error(
                    Some(span.clone()),
                    "declaração de função aninhada não é suportada no codegen",
                ));
            }
        }
        Ok(())
    }

    pub(super) fn alloca_in_entry(
        &self,
        ty: BasicTypeEnum<'ctx>,
        name: &str,
        span: Option<Span>,
    ) -> TppResult<PointerValue<'ctx>> {
        let Some(function) = self.current_function else {
            return Err(self.unexpected_error(span, "alocação local fora de função"));
        };
        let Some(entry) = function.get_first_basic_block() else {
            return Err(self.unexpected_error(span, "função sem bloco `entry`"));
        };

        let entry_builder = self.context.create_builder();
        if let Some(first) = entry.get_first_instruction() {
            entry_builder.position_before(&first);
        } else {
            entry_builder.position_at_end(entry);
        }

        self.map_llvm_err(entry_builder.build_alloca(ty, name), span, "build_alloca")
    }

    pub(super) fn pointer_value_type(&self, target: &Expr) -> TppResult<BasicTypeEnum<'ctx>> {
        let Expr::Variable {
            s_id,
            indexes,
            access_span,
        } = target
        else {
            return Err(self.unexpected_error(Some(target.span()), "alvo de atribuição não é variável"));
        };

        let Some(info) = self.variables.get(s_id) else {
            return Err(self.unexpected_error(
                Some(access_span.clone()),
                format_args!("variável #{} não alocada no codegen", s_id.get_inner()),
            ));
        };

        let mut ty = info.storage_type;
        if !info.is_array_parameter {
            for _ in indexes {
                let BasicTypeEnum::ArrayType(array) = ty else {
                    return Err(self.unexpected_error(
                        Some(access_span.clone()),
                        "quantidade de índices excede as dimensões do array",
                    ));
                };
                ty = array.get_element_type();
            }
        } else {
            for _ in indexes.iter().skip(1) {
                let BasicTypeEnum::ArrayType(array) = ty else {
                    return Err(self.unexpected_error(
                        Some(access_span.clone()),
                        "quantidade de índices excede as dimensões conhecidas do parâmetro de array",
                    ));
                };
                ty = array.get_element_type();
            }
        }
        Ok(ty)
    }

    pub(super) fn emit_lvalue(&mut self, expr: &Expr) -> TppResult<PointerValue<'ctx>> {
        let Expr::Variable {
            s_id,
            indexes,
            access_span,
        } = expr
        else {
            return Err(self.unexpected_error(Some(expr.span()), "expressão não pode ser usada como lvalue"));
        };

        let Some(info) = self.variables.get(s_id).cloned() else {
            return Err(self.unexpected_error(
                Some(access_span.clone()),
                format_args!("variável #{} ainda não declarada no codegen", s_id.get_inner()),
            ));
        };

        if indexes.is_empty() {
            return Ok(info.ptr);
        }

        if info.is_array_parameter {
            let dims = array_dimensions(&info.d_type);
            if indexes.len() > 1 && dims.iter().skip(1).any(Option::is_none) {
                return Err(self.unexpected_error(
                    Some(access_span.clone()),
                    "indexação multidimensional em parâmetro de array sem dimensões internas conhecidas",
                ));
            }
            let mut indices_ir = Vec::with_capacity(indexes.len());
            for index in indexes {
                let idx_span = index.span();
                let val = self.emit_expr(index)?;
                let idx = self
                    .cast_value(val, self.context.i32_type().into(), Some(idx_span))?
                    .into_int_value();
                indices_ir.push(idx);
            }
            self.map_llvm_err(
                unsafe {
                    self.builder
                        .build_gep(info.storage_type, info.ptr, &indices_ir, "array.param.gep")
                },
                Some(access_span.clone()),
                "build_gep (parâmetro de array)",
            )
        } else {
            let zero = self.context.i32_type().const_zero();
            let mut indices_ir = Vec::with_capacity(indexes.len() + 1);
            indices_ir.push(zero);
            for index in indexes {
                let idx_span = index.span();
                let val = self.emit_expr(index)?;
                let idx = self
                    .cast_value(val, self.context.i32_type().into(), Some(idx_span))?
                    .into_int_value();
                indices_ir.push(idx);
            }
            self.map_llvm_err(
                unsafe {
                    self.builder
                        .build_gep(info.storage_type, info.ptr, &indices_ir, "array.gep")
                },
                Some(access_span.clone()),
                "build_gep (array)",
            )
        }
    }

    pub(super) fn update_const_int_values(&mut self, targets: &[Expr], values: &[Expr]) {
        let expanded_targets = expand_expr_tuples(targets);
        let expanded_values = expand_expr_tuples(values);

        if expanded_targets.len() != expanded_values.len() {
            self.invalidate_const_int_targets(targets);
            return;
        }

        let evaluated: Vec<Option<i64>> = expanded_values
            .iter()
            .map(|val| super::constants::eval_const_int(val, self.source, &self.const_int_values))
            .collect();

        for (target, val) in expanded_targets.into_iter().zip(evaluated) {
            let Expr::Variable { s_id, indexes, .. } = target else {
                continue;
            };
            if !indexes.is_empty() {
                continue;
            }
            let is_int_scalar = self
                .variables
                .get(s_id)
                .is_some_and(|info| matches!(info.d_type, DataType::Integer));

            match (is_int_scalar, val) {
                (true, Some(n)) => {
                    self.const_int_values.insert(s_id.clone(), n);
                }
                _ => {
                    self.const_int_values.remove(s_id);
                }
            }
        }
    }

    pub(super) fn invalidate_const_int_targets(&mut self, targets: &[Expr]) {
        for target in expand_expr_tuples(targets) {
            if let Expr::Variable { s_id, indexes, .. } = target
                && indexes.is_empty()
            {
                self.const_int_values.remove(s_id);
            }
        }
    }
}
