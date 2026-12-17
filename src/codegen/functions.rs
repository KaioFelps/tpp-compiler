use inkwell::{
    AddressSpace,
    types::{BasicMetadataTypeEnum, BasicType, BasicTypeEnum},
    values::{BasicMetadataValueEnum, BasicValueEnum},
};

use crate::{
    errors::TppResult,
    semantic::{
        ast::{Block, DataType, Decl, Expr, Program},
        symbols::{SymbolEntry, SymbolId},
    },
    span::Span,
};

use super::{Generator, VariableInfo, statements::expand_expr_tuples};

impl<'ctx, 'src> Generator<'ctx, 'src> {
    pub(super) fn declare_function(
        &mut self,
        id: &SymbolId,
        name: &str,
        return_type: &DataType,
        parameters: &[SymbolId],
        span: &Span,
    ) -> TppResult<()> {
        let mut param_types = Vec::with_capacity(parameters.len());
        for param_id in parameters {
            let Some(entry) = self.symbol_entry(param_id) else {
                return Err(self.unexpected_error(
                    Some(span.clone()),
                    format_args!("parâmetro #{} ausente na tabela de símbolos", param_id.get_inner()),
                ));
            };
            let SymbolEntry::Variable { d_type, decl_span, .. } = entry else {
                return Err(self.unexpected_error(
                    Some(span.clone()),
                    format_args!("símbolo de parâmetro #{} não é variável", param_id.get_inner()),
                ));
            };
            let param_ty: BasicMetadataTypeEnum = if matches!(d_type, DataType::ArrayOf(..)) {
                self.context.ptr_type(AddressSpace::default()).into()
            } else {
                self.scalar_type(d_type, Some(decl_span.clone()))?.into()
            };
            param_types.push(param_ty);
        }

        let fn_type = match self.function_return_type(return_type, Some(span.clone()))? {
            Some(ret) => ret.fn_type(&param_types, false),
            None => self.context.void_type().fn_type(&param_types, false),
        };
        let llvm_name = if name == "principal" {
            "main".to_owned()
        } else {
            format!("{name}.{}", id.get_inner())
        };

        let function = self.module.add_function(&llvm_name, fn_type, None);
        self.functions.insert(id.clone(), function);
        Ok(())
    }

    pub(super) fn emit_function_body(
        &mut self,
        program: &Program,
        id: &SymbolId,
        parameters: &[SymbolId],
        block: &Block,
        span: &Span,
    ) -> TppResult<()> {
        let Some(&function) = self.functions.get(id) else {
            return Err(self.unexpected_error(
                Some(span.clone()),
                format_args!("função #{} não declarada no codegen", id.get_inner()),
            ));
        };

        self.current_function = Some(function);
        let entry = self.context.append_basic_block(function, "entry");
        self.builder.position_at_end(entry);

        for (index, param_id) in parameters.iter().enumerate() {
            let Some(entry_symbol) = self.symbol_entry(param_id) else {
                return Err(self.unexpected_error(
                    Some(span.clone()),
                    format_args!("parâmetro #{} ausente na tabela de símbolos", param_id.get_inner()),
                ));
            };
            let SymbolEntry::Variable {
                name,
                d_type,
                decl_span,
                ..
            } = entry_symbol
            else {
                return Err(self.unexpected_error(
                    Some(span.clone()),
                    format_args!("símbolo de parâmetro #{} não é variável", param_id.get_inner()),
                ));
            };
            let Some(arg) = function.get_nth_param(index as u32) else {
                return Err(self.unexpected_error(
                    Some(decl_span.clone()),
                    format_args!(
                        "argumento LLVM #{index} ausente na função `{}`",
                        function.get_name().to_string_lossy()
                    ),
                ));
            };

            if matches!(d_type, DataType::ArrayOf(..)) {
                let storage_type = self.array_param_element_type(d_type, Some(decl_span.clone()))?;
                self.variables.insert(
                    param_id.clone(),
                    VariableInfo {
                        ptr: arg.into_pointer_value(),
                        d_type: d_type.clone(),
                        storage_type,
                        is_array_parameter: true,
                    },
                );
            } else {
                let ty = self.scalar_type(d_type, Some(decl_span.clone()))?;
                let slot = self.map_llvm_err(
                    self.builder.build_alloca(ty, &format!("{name}.addr")),
                    Some(decl_span.clone()),
                    "build_alloca (parâmetro)",
                )?;
                self.map_llvm_err(
                    self.builder.build_store(slot, arg),
                    Some(decl_span.clone()),
                    "build_store (parâmetro)",
                )?;
                self.variables.insert(
                    param_id.clone(),
                    VariableInfo {
                        ptr: slot,
                        d_type: d_type.clone(),
                        storage_type: ty,
                        is_array_parameter: false,
                    },
                );
            }
        }

        // this is what emits the (non-const) globals initializations in the begin of the main func
        if function.get_name().to_str().unwrap_or("") == "main" {
            let deferred = self.deferred_global_inits.clone();
            for idx in deferred {
                if let Decl::VarInit {
                    targets,
                    targets_values,
                    span: init_span,
                } = &program.declarations[idx]
                {
                    self.emit_assignment(targets, targets_values, init_span)?;
                }
            }
        }

        self.emit_block_body(block)?;

        if !self.current_block_terminated() {
            match function.get_type().get_return_type() {
                None => {
                    self.map_llvm_err(
                        self.builder.build_return(None),
                        Some(span.clone()),
                        "build_return (void implícito)",
                    )?;
                }
                Some(ret_ty) if function.get_name().to_str().unwrap_or("") == "main" => {
                    let zero = ret_ty.const_zero();
                    self.map_llvm_err(
                        self.builder.build_return(Some(&zero)),
                        Some(span.clone()),
                        "build_return (main implícito)",
                    )?;
                }
                Some(_) => {
                    self.map_llvm_err(
                        self.builder.build_unreachable(),
                        Some(span.clone()),
                        "build_unreachable",
                    )?;
                }
            }
        }

        self.current_function = None;
        Ok(())
    }

    pub(super) fn emit_call(&mut self, id: &SymbolId, params: &[Expr], span: &Span) -> TppResult<BasicValueEnum<'ctx>> {
        let Some(&function) = self.functions.get(id) else {
            return Err(self.unexpected_error(
                Some(span.clone()),
                format_args!("função #{} não declarada no codegen", id.get_inner()),
            ));
        };

        let mut args = Vec::with_capacity(params.len());
        for (i, param) in params.iter().enumerate() {
            let param_span = param.span();
            let value = self.emit_expr(param)?;
            if let Some(formal) = function.get_nth_param(i as u32) {
                let value = if matches!(formal, BasicValueEnum::PointerValue(_)) {
                    value
                } else {
                    self.cast_value(value, formal.get_type(), Some(param_span))?
                };
                args.push(BasicMetadataValueEnum::from(value));
            } else {
                args.push(value.into());
            }
        }

        let call = self.map_llvm_err(
            self.builder.build_call(function, &args, "call"),
            Some(span.clone()),
            "build_call",
        )?;

        Ok(call
            .try_as_basic_value()
            .basic()
            .unwrap_or_else(|| self.context.i32_type().const_zero().into()))
    }

    pub(super) fn emit_return(&mut self, values: &[Expr], span: &Span) -> TppResult<()> {
        let Some(function) = self.current_function else {
            return Err(self.unexpected_error(Some(span.clone()), "retorna fora de função"));
        };

        if values.is_empty() {
            self.map_llvm_err(
                self.builder.build_return(None),
                Some(span.clone()),
                "build_return (void)",
            )?;
            return Ok(());
        }

        let Some(ret_ty) = function.get_type().get_return_type() else {
            return Err(self.unexpected_error(Some(span.clone()), "retorno com valor em função void"));
        };

        let mut emitted = Vec::new();
        for value in expand_expr_tuples(values) {
            let val_span = value.span();
            let result = self.emit_expr(value)?;
            if matches!(value, Expr::FuncCall { .. }) && matches!(result.get_type(), BasicTypeEnum::StructType(_)) {
                if values.len() == 1 && result.get_type() == ret_ty {
                    self.map_llvm_err(
                        self.builder.build_return(Some(&result)),
                        Some(span.clone()),
                        "build_return (struct)",
                    )?;
                    return Ok(());
                }
                let struct_val = result.into_struct_value();
                for i in 0..struct_val.get_type().count_fields() {
                    let part = self.map_llvm_err(
                        self.builder.build_extract_value(struct_val, i, "ret.part"),
                        Some(val_span.clone()),
                        "build_extract_value (return)",
                    )?;
                    emitted.push(part);
                }
            } else {
                emitted.push(result);
            }
        }

        if emitted.len() == 1 && emitted[0].get_type() == ret_ty {
            self.map_llvm_err(
                self.builder.build_return(Some(&emitted[0])),
                Some(span.clone()),
                "build_return",
            )?;
            return Ok(());
        }

        if let BasicTypeEnum::StructType(struct_ty) = ret_ty {
            let field_types = struct_ty.get_field_types();
            if emitted.len() != field_types.len() {
                return Err(self.unexpected_error(
                    Some(span.clone()),
                    format_args!(
                        "quantidade de retornos incompatível: esperava {}, obteve {}",
                        field_types.len(),
                        emitted.len()
                    ),
                ));
            }
            let mut aggregate = struct_ty.const_zero();
            for (i, (value, field_ty)) in emitted.into_iter().zip(field_types).enumerate() {
                let cast = self.cast_value(value, field_ty, Some(span.clone()))?;
                aggregate = self
                    .map_llvm_err(
                        self.builder
                            .build_insert_value(aggregate, cast, i as u32, "return.insert"),
                        Some(span.clone()),
                        "build_insert_value (return)",
                    )?
                    .into_struct_value();
            }
            self.map_llvm_err(
                self.builder.build_return(Some(&aggregate)),
                Some(span.clone()),
                "build_return (tupla)",
            )?;
        } else {
            let Some(&value) = emitted.first() else {
                return Err(self.unexpected_error(Some(span.clone()), "retorno sem valor em função não-void"));
            };
            let cast = self.cast_value(value, ret_ty, Some(span.clone()))?;
            self.map_llvm_err(
                self.builder.build_return(Some(&cast)),
                Some(span.clone()),
                "build_return (escalar)",
            )?;
        }

        Ok(())
    }
}
