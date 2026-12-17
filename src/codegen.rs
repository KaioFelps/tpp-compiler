mod arrays;
mod constants;
mod expressions;
mod functions;
mod io;
mod statements;
mod variables;

use std::{collections::HashMap, fmt::Display};

use inkwell::{
    FloatPredicate, IntPredicate,
    builder::Builder,
    context::Context,
    module::Module,
    types::{BasicType, BasicTypeEnum},
    values::{BasicValueEnum, FunctionValue, GlobalValue, IntValue, PointerValue},
};
use log::error;

use crate::{
    errors::{TppCompilerError, TppResult},
    semantic::{
        ast::{DataType, Decl, Expr, Program},
        symbols::{SymbolEntry, SymbolId, SymbolTable},
    },
    span::Span,
};

#[derive(Clone)]
struct VariableInfo<'ctx> {
    ptr: PointerValue<'ctx>,
    d_type: DataType,
    /// For scalars, the LLVM type that has been actually allocated
    /// For arrays, the elements' LLVM type that has been actually allocated
    storage_type: BasicTypeEnum<'ctx>,
    is_array_parameter: bool,
}

pub struct CodeGenOutput {
    pub llvm_ir: String,
    pub output_path: String,
}

pub struct Generator<'ctx, 'src> {
    context: &'ctx Context,
    pub(crate) module: Module<'ctx>,
    builder: Builder<'ctx>,
    symbol_tables: &'src [SymbolTable],
    source: &'src str,
    source_filename: &'src str,
    force_error_key: bool,
    functions: HashMap<SymbolId, FunctionValue<'ctx>>,
    globals: HashMap<SymbolId, GlobalValue<'ctx>>,
    variables: HashMap<SymbolId, VariableInfo<'ctx>>,
    /// Global variables that are to be initialized later, like global variable declarations.
    /// These are emitted inside the main body in the LLVM-IR code.
    deferred_global_inits: Vec<usize>,
    current_function: Option<FunctionValue<'ctx>>,
    printf: Option<FunctionValue<'ctx>>,
    scanf: Option<FunctionValue<'ctx>>,
    strings: HashMap<String, PointerValue<'ctx>>,
    pub(crate) const_int_values: HashMap<SymbolId, i64>,
}

impl<'ctx, 'src> Generator<'ctx, 'src> {
    pub fn new(
        context: &'ctx Context,
        module_name: &str,
        symbol_tables: &'src [SymbolTable],
        source: &'src str,
        source_filename: &'src str,
        force_error_key: bool,
    ) -> Self {
        let module = context.create_module(module_name);
        let builder = context.create_builder();

        Self {
            context,
            module,
            builder,
            symbol_tables,
            source,
            source_filename,
            force_error_key,
            functions: HashMap::new(),
            globals: HashMap::new(),
            variables: HashMap::new(),
            deferred_global_inits: Vec::new(),
            current_function: None,
            printf: None,
            scanf: None,
            strings: HashMap::new(),
            const_int_values: HashMap::new(),
        }
    }

    pub(crate) fn unexpected_error(&self, span: Option<Span>, details: impl Display) -> TppCompilerError {
        match &span {
            Some(s) => error!(
                "[codegen::{}:{}:{}] {details}",
                self.source_filename,
                s.get_line(),
                s.get_col()
            ),
            None => error!("[codegen::{}] {details}", self.source_filename),
        }

        TppCompilerError::new_codegen(
            "ERR-CODEGEN-INESPERADO",
            self.force_error_key,
            self.source_filename.to_owned(),
            span,
        )
    }

    fn map_llvm_err<T, E: Display>(&self, result: Result<T, E>, span: Option<Span>, context: &str) -> TppResult<T> {
        result.map_err(|err| self.unexpected_error(span, format_args!("{context}: {err}")))
    }

    pub fn generate_program(&mut self, program: &Program) -> TppResult<()> {
        // first pass: decalres globals and func signatures
        // registers const ints (useful to resolving vectors dimensions that uses these variables)
        for decl in &program.declarations {
            match decl {
                Decl::Var {
                    s_id,
                    identifier,
                    d_type,
                    dimensions,
                    span,
                    ..
                } => self.declare_global(s_id, identifier, d_type, dimensions, span)?,
                Decl::Func {
                    s_id,
                    identifier,
                    return_type,
                    parameters,
                    span,
                    ..
                } => self.declare_function(s_id, identifier, return_type, parameters, span)?,
                Decl::VarInit {
                    targets,
                    targets_values,
                    ..
                } => self.update_const_int_values(targets, targets_values),
            }
        }

        // second pass: evaluates (at compile time) global initializations and
        // cleans the map so that they're not reassigned further on
        self.const_int_values.clear();
        for (idx, decl) in program.declarations.iter().enumerate() {
            if let Decl::VarInit {
                targets,
                targets_values,
                span,
            } = decl
            {
                let can_emit_const = self.deferred_global_inits.is_empty()
                    && self.try_emit_const_global_init(targets, targets_values, span)?;
                if can_emit_const {
                    self.update_const_int_values(targets, targets_values);
                } else {
                    self.invalidate_const_int_targets(targets);
                    self.deferred_global_inits.push(idx);
                }
            }
        }

        // third pass: emits functions' bodies
        let global_consts = self.const_int_values.clone();
        for decl in &program.declarations {
            if let Decl::Func {
                s_id,
                parameters,
                block,
                span,
                ..
            } = decl
            {
                self.const_int_values = global_consts.clone();
                self.emit_function_body(program, s_id, parameters, block, span)?;
            }
        }

        Ok(())
    }

    fn symbol_entry(&self, id: &SymbolId) -> Option<&SymbolEntry> {
        self.symbol_tables.iter().find_map(|table| table.get(id.clone()))
    }

    fn current_block_terminated(&self) -> bool {
        self.builder
            .get_insert_block()
            .and_then(|b| b.get_terminator())
            .is_some()
    }

    fn scalar_type(&self, ty: &DataType, span: Option<Span>) -> TppResult<BasicTypeEnum<'ctx>> {
        Ok(match ty {
            DataType::Integer => self.context.i32_type().into(),
            DataType::Float => self.context.f32_type().into(),
            DataType::ArrayOf(inner, _) => self.scalar_type(inner, span)?,
            DataType::Tuple(items) => {
                let fields = items
                    .iter()
                    .map(|t| self.scalar_type(t, span.clone()))
                    .collect::<TppResult<Vec<_>>>()?;
                self.context.struct_type(&fields, false).into()
            }
            DataType::Void => {
                return Err(self.unexpected_error(span, "tipo `vazio` não pode ser usado como valor"));
            }
            DataType::Unresolved => {
                return Err(self.unexpected_error(span, "tipo não resolvido durante a geração de código"));
            }
        })
    }

    fn llvm_type(&self, d_type: &DataType, dimensions: &[Expr], span: Option<Span>) -> TppResult<BasicTypeEnum<'ctx>> {
        match d_type {
            DataType::ArrayOf(_, _) => {
                let mut array_dims_from_type = arrays::array_dimensions(d_type);
                for (i, expr) in dimensions.iter().enumerate() {
                    if i < array_dims_from_type.len() && array_dims_from_type[i].is_none() {
                        array_dims_from_type[i] = constants::eval_const_int(expr, self.source, &self.const_int_values)
                            .and_then(|num| usize::try_from(num).ok());
                    }
                }
                if array_dims_from_type.iter().any(Option::is_none) {
                    return Err(self.unexpected_error(
                        span,
                        format_args!("dimensão de array não constante ou ausente: {array_dims_from_type:?}"),
                    ));
                }
                let mut result = self.scalar_type(&arrays::array_base(d_type), span)?;
                for dim in array_dims_from_type.iter().rev().flatten() {
                    result = result.array_type(*dim as u32).into();
                }
                Ok(result)
            }
            _ => self.scalar_type(d_type, span),
        }
    }

    fn function_return_type(&self, ty: &DataType, span: Option<Span>) -> TppResult<Option<BasicTypeEnum<'ctx>>> {
        match ty {
            DataType::Void => Ok(None),
            _ => Ok(Some(self.scalar_type(ty, span)?)),
        }
    }

    fn cast_value(
        &self,
        value: BasicValueEnum<'ctx>,
        target: BasicTypeEnum<'ctx>,
        span: Option<Span>,
    ) -> TppResult<BasicValueEnum<'ctx>> {
        if value.get_type() == target {
            return Ok(value);
        }
        match (value, target) {
            (BasicValueEnum::IntValue(v), BasicTypeEnum::FloatType(t)) if v.get_type().get_bit_width() == 1 => Ok(self
                .map_llvm_err(
                    self.builder.build_unsigned_int_to_float(v, t, "uitofp"),
                    span,
                    "build_unsigned_int_to_float",
                )?
                .into()),
            (BasicValueEnum::IntValue(v), BasicTypeEnum::FloatType(t)) => Ok(self
                .map_llvm_err(
                    self.builder.build_signed_int_to_float(v, t, "sitofp"),
                    span,
                    "build_signed_int_to_float",
                )?
                .into()),
            (BasicValueEnum::FloatValue(v), BasicTypeEnum::IntType(t)) if t.get_bit_width() == 1 => {
                Ok(self.to_bool(v.into(), span)?.into())
            }
            (BasicValueEnum::FloatValue(v), BasicTypeEnum::IntType(t)) => Ok(self
                .map_llvm_err(
                    self.builder.build_float_to_signed_int(v, t, "fptosi"),
                    span,
                    "build_float_to_signed_int",
                )?
                .into()),
            (BasicValueEnum::IntValue(v), BasicTypeEnum::IntType(t)) if v.get_type().get_bit_width() == 1 => Ok(self
                .map_llvm_err(
                    self.builder.build_int_z_extend(v, t, "zext"),
                    span,
                    "build_int_z_extend",
                )?
                .into()),
            (BasicValueEnum::IntValue(v), BasicTypeEnum::IntType(t)) if t.get_bit_width() == 1 => {
                Ok(self.to_bool(v.into(), span)?.into())
            }
            (BasicValueEnum::IntValue(v), BasicTypeEnum::IntType(t)) => Ok(self
                .map_llvm_err(self.builder.build_int_cast(v, t, "intcast"), span, "build_int_cast")?
                .into()),
            (BasicValueEnum::FloatValue(v), BasicTypeEnum::FloatType(t)) => Ok(self
                .map_llvm_err(
                    self.builder.build_float_cast(v, t, "floatcast"),
                    span,
                    "build_float_cast",
                )?
                .into()),
            _ => Err(self.unexpected_error(
                span,
                format_args!("conversão LLVM não suportada de {} para {}", value.get_type(), target),
            )),
        }
    }

    fn to_bool(&self, value: BasicValueEnum<'ctx>, span: Option<Span>) -> TppResult<IntValue<'ctx>> {
        match value {
            BasicValueEnum::IntValue(v) if v.get_type().get_bit_width() == 1 => Ok(v),
            BasicValueEnum::IntValue(v) => self.map_llvm_err(
                self.builder
                    .build_int_compare(IntPredicate::NE, v, v.get_type().const_zero(), "tobool"),
                span,
                "build_int_compare (to_bool)",
            ),
            BasicValueEnum::FloatValue(v) => self.map_llvm_err(
                self.builder
                    .build_float_compare(FloatPredicate::ONE, v, v.get_type().const_zero(), "tobool"),
                span,
                "build_float_compare (to_bool)",
            ),
            _ => Err(self.unexpected_error(
                span,
                format_args!(
                    "valor do tipo {} não pode ser convertido para booleano",
                    value.get_type()
                ),
            )),
        }
    }
}
