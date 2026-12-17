use inkwell::{types::BasicTypeEnum, values::BasicValueEnum};

use crate::{
    errors::TppResult,
    semantic::ast::{Block, ElseStatement, Expr, Statement},
    span::Span,
};

use super::Generator;

pub(super) fn expand_expr_tuples(exprs: &[Expr]) -> Vec<&Expr> {
    let mut out = Vec::with_capacity(exprs.len());
    for expr in exprs {
        if let Expr::Tuple(items, _) = expr {
            out.extend(expand_expr_tuples(items));
        } else {
            out.push(expr);
        }
    }
    out
}

impl<'ctx, 'src> Generator<'ctx, 'src> {
    pub(super) fn emit_block_body(&mut self, block: &Block) -> TppResult<()> {
        for statement in &block.body {
            if self.current_block_terminated() {
                break;
            }
            self.emit_statement(statement)?;
        }
        Ok(())
    }

    fn emit_statement(&mut self, stmt: &Statement) -> TppResult<()> {
        match stmt {
            Statement::Expr(expr) => {
                let _ = self.emit_expr(expr)?;
            }
            Statement::Decl(decls) => {
                for decl in decls {
                    self.emit_local_decl(decl)?;
                }
            }
            Statement::Attribution {
                targets,
                targets_values,
                span,
            } => self.emit_assignment(targets, targets_values, span)?,
            Statement::If {
                condition,
                block,
                else_stmt,
            } => self.emit_if(condition, block, else_stmt.as_ref())?,
            Statement::Loop { stop_cond, block } => self.emit_loop(stop_cond, block)?,
            Statement::Read(expr) => self.emit_read(expr)?,
            Statement::Write(expr) => self.emit_write(expr)?,
            Statement::Return(values, span) => self.emit_return(values, span)?,
        }

        Ok(())
    }

    fn emit_if(&mut self, condition: &Expr, then_block: &Block, else_stmt: Option<&ElseStatement>) -> TppResult<()> {
        let cond_span = condition.span();
        let Some(function) = self.current_function else {
            return Err(self.unexpected_error(Some(cond_span), "comando `se` fora de função"));
        };

        let condition_value = self.emit_expr(condition)?;
        let cond = self.to_bool(condition_value, Some(cond_span.clone()))?;
        let then_bb = self.context.append_basic_block(function, "if.then");

        let Some(else_stmt) = else_stmt else {
            let end_bb = self.context.append_basic_block(function, "if.end");
            self.map_llvm_err(
                self.builder.build_conditional_branch(cond, then_bb, end_bb),
                Some(cond_span.clone()),
                "build_conditional_branch (if)",
            )?;

            self.builder.position_at_end(then_bb);
            self.emit_block_body(then_block)?;
            if !self.current_block_terminated() {
                self.map_llvm_err(
                    self.builder.build_unconditional_branch(end_bb),
                    Some(cond_span),
                    "build_unconditional_branch (if.then -> if.end)",
                )?;
            }

            self.builder.position_at_end(end_bb);
            return Ok(());
        };

        let else_bb = self.context.append_basic_block(function, "if.else");
        self.map_llvm_err(
            self.builder.build_conditional_branch(cond, then_bb, else_bb),
            Some(cond_span.clone()),
            "build_conditional_branch (if/else)",
        )?;

        self.builder.position_at_end(then_bb);
        self.emit_block_body(then_block)?;
        let then_end = self.builder.get_insert_block();
        let then_terminated = self.current_block_terminated();

        self.builder.position_at_end(else_bb);
        if let Some(else_condition) = &else_stmt.condition {
            let else_cond_span = else_condition.span();
            let condition_value = self.emit_expr(else_condition)?;
            let cond = self.to_bool(condition_value, Some(else_cond_span.clone()))?;
            let nested_then = self.context.append_basic_block(function, "else.if.then");
            let nested_end = self.context.append_basic_block(function, "else.if.end");
            self.map_llvm_err(
                self.builder.build_conditional_branch(cond, nested_then, nested_end),
                Some(else_cond_span.clone()),
                "build_conditional_branch (else if)",
            )?;

            self.builder.position_at_end(nested_then);
            self.emit_block_body(&else_stmt.block)?;
            if !self.current_block_terminated() {
                self.map_llvm_err(
                    self.builder.build_unconditional_branch(nested_end),
                    Some(else_cond_span),
                    "build_unconditional_branch (else.if.then -> else.if.end)",
                )?;
            }
            self.builder.position_at_end(nested_end);
        } else {
            self.emit_block_body(&else_stmt.block)?;
        }
        let else_end = self.builder.get_insert_block();
        let else_terminated = self.current_block_terminated();

        if !then_terminated || !else_terminated {
            let end_bb = self.context.append_basic_block(function, "if.end");
            if !then_terminated && let Some(bb) = then_end {
                self.builder.position_at_end(bb);
                self.map_llvm_err(
                    self.builder.build_unconditional_branch(end_bb),
                    Some(cond_span.clone()),
                    "build_unconditional_branch (then -> if.end)",
                )?;
            }
            if !else_terminated && let Some(bb) = else_end {
                self.builder.position_at_end(bb);
                self.map_llvm_err(
                    self.builder.build_unconditional_branch(end_bb),
                    Some(cond_span),
                    "build_unconditional_branch (else -> if.end)",
                )?;
            }
            self.builder.position_at_end(end_bb);
        }

        Ok(())
    }

    fn emit_loop(&mut self, stop_cond: &Expr, block: &Block) -> TppResult<()> {
        let cond_span = stop_cond.span();
        let Some(function) = self.current_function else {
            return Err(self.unexpected_error(Some(cond_span), "laço `repita` fora de função"));
        };

        let body_bb = self.context.append_basic_block(function, "repeat.body");
        self.map_llvm_err(
            self.builder.build_unconditional_branch(body_bb),
            Some(cond_span.clone()),
            "build_unconditional_branch (repeat.body)",
        )?;

        self.builder.position_at_end(body_bb);
        self.emit_block_body(block)?;

        if !self.current_block_terminated() {
            let cond_bb = self.context.append_basic_block(function, "repeat.condition");
            let end_bb = self.context.append_basic_block(function, "repeat.end");

            self.map_llvm_err(
                self.builder.build_unconditional_branch(cond_bb),
                Some(cond_span.clone()),
                "build_unconditional_branch (repeat.condition)",
            )?;

            self.builder.position_at_end(cond_bb);
            let condition_value = self.emit_expr(stop_cond)?;
            let cond = self.to_bool(condition_value, Some(cond_span.clone()))?;
            self.map_llvm_err(
                self.builder.build_conditional_branch(cond, end_bb, body_bb),
                Some(cond_span),
                "build_conditional_branch (repeat)",
            )?;

            self.builder.position_at_end(end_bb);
        }

        Ok(())
    }

    pub(super) fn emit_assignment(&mut self, targets: &[Expr], values: &[Expr], span: &Span) -> TppResult<()> {
        let expanded_targets = expand_expr_tuples(targets);

        if expanded_targets.len() == 1
            && values.len() == 1
            && let Expr::ArrayInit(elements, init_span) = &values[0]
        {
            let ptr = self.emit_lvalue(expanded_targets[0])?;
            let ty = self.pointer_value_type(expanded_targets[0])?;
            self.emit_array_initializer(ptr, ty, elements, init_span)?;
            self.invalidate_const_int_targets(targets);
            return Ok(());
        }

        let mut evaluated: Vec<BasicValueEnum<'ctx>> = Vec::new();
        for value in expand_expr_tuples(values) {
            let val_span = value.span();
            let result = self.emit_expr(value)?;
            if matches!(value, Expr::FuncCall { .. }) {
                if let BasicTypeEnum::StructType(struct_ty) = result.get_type() {
                    let struct_val = result.into_struct_value();
                    for i in 0..struct_ty.count_fields() {
                        let part = self.map_llvm_err(
                            self.builder.build_extract_value(struct_val, i, "ret.part"),
                            Some(val_span.clone()),
                            "build_extract_value (atribuição)",
                        )?;
                        evaluated.push(part);
                    }
                } else {
                    evaluated.push(result);
                }
            } else {
                evaluated.push(result);
            }
        }

        if expanded_targets.len() != evaluated.len() {
            return Err(self.unexpected_error(
                Some(span.clone()),
                format_args!(
                    "quantidade de alvos ({}) difere da quantidade de valores ({}) na atribuição",
                    expanded_targets.len(),
                    evaluated.len()
                ),
            ));
        }

        let mut addresses = Vec::with_capacity(expanded_targets.len());
        for target in &expanded_targets {
            addresses.push(self.emit_lvalue(target)?);
        }

        for ((ptr, target), value) in addresses.into_iter().zip(expanded_targets).zip(evaluated) {
            let target_span = target.span();
            let target_ty = self.pointer_value_type(target)?;
            let value = self.cast_value(value, target_ty, Some(target_span.clone()))?;
            self.map_llvm_err(
                self.builder.build_store(ptr, value),
                Some(target_span),
                "build_store (atribuição)",
            )?;
        }

        self.update_const_int_values(targets, values);
        Ok(())
    }
}
