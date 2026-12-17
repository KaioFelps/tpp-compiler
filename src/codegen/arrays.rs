use inkwell::{
    types::{BasicType, BasicTypeEnum},
    values::{BasicValueEnum, PointerValue},
};

use crate::{
    errors::TppResult,
    semantic::ast::{DataType, Expr},
    span::Span,
};

use super::Generator;

pub(super) fn array_dimensions(mut dimension_type: &DataType) -> Vec<Option<usize>> {
    let mut dims = Vec::new();
    while let DataType::ArrayOf(inner, size) = dimension_type {
        dims.push(*size);
        dimension_type = inner;
    }
    dims
}

pub(super) fn array_base(mut d_type: &DataType) -> DataType {
    while let DataType::ArrayOf(inner, _) = d_type {
        d_type = inner;
    }
    d_type.clone()
}

impl<'ctx, 'src> Generator<'ctx, 'src> {
    pub(super) fn array_param_element_type(&self, ty: &DataType, span: Option<Span>) -> TppResult<BasicTypeEnum<'ctx>> {
        let dims = array_dimensions(ty);
        let mut result = self.scalar_type(&array_base(ty), span.clone())?;
        for dim in dims.iter().skip(1).rev() {
            let Some(size) = dim else {
                // Dimensão interna aberta (`[][]`): guarda o escalar base;
                // `emit_lvalue` rejeitará indexação multidimensional sem stride conhecido.
                return self.scalar_type(&array_base(ty), span);
            };
            result = result.array_type(*size as u32).into();
        }
        Ok(result)
    }

    pub(super) fn emit_array_initializer(
        &mut self,
        ptr: PointerValue<'ctx>,
        ty: BasicTypeEnum<'ctx>,
        elements: &[Expr],
        span: &Span,
    ) -> TppResult<()> {
        self.map_llvm_err(
            self.builder.build_store(ptr, ty.const_zero()),
            Some(span.clone()),
            "build_store (zeroinitializer do array)",
        )?;

        let BasicTypeEnum::ArrayType(array_type) = ty else {
            return Err(self.unexpected_error(Some(span.clone()), "inicializador de array aplicado a tipo escalar"));
        };

        let zero = self.context.i32_type().const_zero();
        for (index, element) in elements.iter().enumerate().take(array_type.len() as usize) {
            let elem_span = element.span();
            let idx = self.context.i32_type().const_int(index as u64, false);
            let element_ptr = self.map_llvm_err(
                unsafe { self.builder.build_gep(array_type, ptr, &[zero, idx], "array.init.gep") },
                Some(elem_span.clone()),
                "build_gep (inicializador de array)",
            )?;
            let element_type = array_type.get_element_type();

            match element {
                Expr::ArrayInit(nested, nested_span) => {
                    self.emit_array_initializer(element_ptr, element_type, nested, nested_span)?;
                }
                _ => {
                    let value = self.emit_expr(element)?;
                    let value = self.cast_value(value, element_type, Some(elem_span.clone()))?;
                    self.map_llvm_err(
                        self.builder.build_store(element_ptr, value),
                        Some(elem_span),
                        "build_store (elemento de array)",
                    )?;
                }
            }
        }
        Ok(())
    }

    /// Silently tries to build a LLVM const for a global array initializer at compile-time.
    ///
    /// Returns `None` when some element depends on runtime evaluation
    pub(super) fn const_array_initializer(
        &self,
        ty: BasicTypeEnum<'ctx>,
        elements: &[Expr],
    ) -> Option<BasicValueEnum<'ctx>> {
        let BasicTypeEnum::ArrayType(array_ty) = ty else {
            return None;
        };
        let element_type = array_ty.get_element_type();
        let len = array_ty.len() as usize;

        match element_type {
            BasicTypeEnum::IntType(int_ty) => {
                let mut values = Vec::with_capacity(len);
                for index in 0..len {
                    let value = match elements.get(index) {
                        Some(expr) => self.const_expr_as(expr, element_type)?.into_int_value(),
                        None => int_ty.const_zero(),
                    };
                    values.push(value);
                }
                Some(int_ty.const_array(&values).into())
            }
            BasicTypeEnum::FloatType(float_ty) => {
                let mut values = Vec::with_capacity(len);
                for index in 0..len {
                    let value = match elements.get(index) {
                        Some(expr) => self.const_expr_as(expr, element_type)?.into_float_value(),
                        None => float_ty.const_zero(),
                    };
                    values.push(value);
                }
                Some(float_ty.const_array(&values).into())
            }
            BasicTypeEnum::ArrayType(inner_array_ty) => {
                let mut values = Vec::with_capacity(len);
                for index in 0..len {
                    let value = match elements.get(index) {
                        Some(Expr::ArrayInit(nested, _)) => {
                            self.const_array_initializer(element_type, nested)?.into_array_value()
                        }
                        Some(_) => return None,
                        None => inner_array_ty.const_zero(),
                    };
                    values.push(value);
                }
                // `inner_array_ty.const_array(&values)` produces `[len x inner_array_ty] == array_ty`.
                Some(inner_array_ty.const_array(&values).into())
            }
            _ => None,
        }
    }
}
