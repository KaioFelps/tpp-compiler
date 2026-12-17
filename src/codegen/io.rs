use inkwell::{
    AddressSpace,
    types::BasicTypeEnum,
    values::{BasicMetadataValueEnum, BasicValueEnum, FunctionValue, PointerValue},
};

use crate::{errors::TppResult, semantic::ast::Expr, span::Span};

use super::Generator;

impl<'ctx, 'src> Generator<'ctx, 'src> {
    pub(super) fn emit_read(&mut self, expr: &Expr) -> TppResult<()> {
        let span = expr.span();
        let ptr = self.emit_lvalue(expr)?;
        let ty = self.pointer_value_type(expr)?;
        let format = match ty {
            BasicTypeEnum::FloatType(_) => "%f",
            BasicTypeEnum::IntType(_) => "%d",
            _ => {
                return Err(self.unexpected_error(
                    Some(span),
                    format_args!("`leia` aceita apenas variáveis escalares, recebeu {ty}"),
                ));
            }
        };
        let fmt = self.global_string(format, Some(span.clone()))?;
        let scanf = self.get_scanf();
        self.map_llvm_err(
            self.builder.build_call(scanf, &[fmt.into(), ptr.into()], "scanf"),
            Some(span),
            "build_call (scanf)",
        )?;
        self.invalidate_const_int_targets(std::slice::from_ref(expr));

        Ok(())
    }

    pub(super) fn emit_write(&mut self, expr: &Expr) -> TppResult<()> {
        let span = expr.span();
        let value = self.emit_expr(expr)?;
        let (format, arg): (&str, BasicMetadataValueEnum) = match value {
            BasicValueEnum::FloatValue(v) => (
                "%f\n",
                self.map_llvm_err(
                    self.builder.build_float_ext(v, self.context.f64_type(), "fpext"),
                    Some(span.clone()),
                    "build_float_ext (printf)",
                )?
                .into(),
            ),
            BasicValueEnum::IntValue(v) => {
                let promoted = if v.get_type().get_bit_width() < 32 {
                    self.map_llvm_err(
                        self.builder.build_int_z_extend(v, self.context.i32_type(), "zext"),
                        Some(span.clone()),
                        "build_int_z_extend (printf)",
                    )?
                } else {
                    v
                };
                ("%d\n", promoted.into())
            }
            _ => {
                return Err(self.unexpected_error(
                    Some(span),
                    format_args!(
                        "`escreva` aceita apenas valores escalares, recebeu {}",
                        value.get_type()
                    ),
                ));
            }
        };
        let fmt = self.global_string(format, Some(span.clone()))?;
        let printf = self.get_printf();
        self.map_llvm_err(
            self.builder.build_call(printf, &[fmt.into(), arg], "printf"),
            Some(span),
            "build_call (printf)",
        )?;
        Ok(())
    }

    fn get_printf(&mut self) -> FunctionValue<'ctx> {
        if let Some(f) = self.printf {
            return f;
        }
        let ptr_ty = self.context.ptr_type(AddressSpace::default());
        let ty = self.context.i32_type().fn_type(&[ptr_ty.into()], true);
        let f = self.module.add_function("printf", ty, None);
        self.printf = Some(f);
        f
    }

    fn get_scanf(&mut self) -> FunctionValue<'ctx> {
        if let Some(f) = self.scanf {
            return f;
        }
        let ptr_ty = self.context.ptr_type(AddressSpace::default());
        let ty = self.context.i32_type().fn_type(&[ptr_ty.into()], true);
        let f = self.module.add_function("scanf", ty, None);
        self.scanf = Some(f);
        f
    }

    fn global_string(&mut self, text: &str, span: Option<Span>) -> TppResult<PointerValue<'ctx>> {
        if let Some(&ptr) = self.strings.get(text) {
            return Ok(ptr);
        }
        let ptr = self
            .map_llvm_err(
                self.builder.build_global_string_ptr(text, "fmt"),
                span,
                "build_global_string_ptr",
            )?
            .as_pointer_value();
        self.strings.insert(text.to_owned(), ptr);
        Ok(ptr)
    }
}
