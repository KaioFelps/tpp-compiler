use crate::{
    register_semantic_rule,
    semantic::{
        ast::{BinaryOperator, Block, DataType, Decl, Expr, Program, Statement},
        rules::RuleContext,
        symbols::SymbolEntry,
    },
};

fn check_expressions(ctx: &mut RuleContext, program: &Program) {
    for decl in &program.declarations {
        match decl {
            Decl::VarInit {
                targets,
                targets_values,
                ..
            } => {
                check_attribution_side_exprs(ctx, targets, false);
                check_attribution_side_exprs(ctx, targets_values, true);
            }
            Decl::Func { block, .. } => {
                visit_block_exprs(ctx, block);
            }
            Decl::Var { .. } => {}
        }
    }
}

fn visit_block_exprs(ctx: &mut RuleContext, block: &Block) {
    for stmt in &block.body {
        match stmt {
            Statement::Expr(expr) => {
                // 7.1: expressions as statements (commands) produces unused results (unless it is a function call)
                if !matches!(expr, Expr::FuncCall { .. }) {
                    ctx.emit("WAR-SEM-EXP-STMT-NO-EFFECT", Some(expr.span()), &[]);
                }

                visit_expr(ctx, expr, false, false);
            }
            Statement::Attribution {
                targets,
                targets_values,
                ..
            } => {
                check_attribution_side_exprs(ctx, targets, false);
                check_attribution_side_exprs(ctx, targets_values, true);
            }
            Statement::Read(e) | Statement::Write(e) => {
                visit_expr(ctx, e, false, false);
            }
            Statement::Return(exprs, ..) => {
                for e in exprs {
                    visit_expr(ctx, e, false, false);
                }
            }
            Statement::If {
                condition,
                block,
                else_stmt,
            } => {
                visit_expr(ctx, condition, false, false);
                visit_block_exprs(ctx, block);

                if let Some(else_stmt) = else_stmt {
                    if let Some(c) = &else_stmt.condition {
                        visit_expr(ctx, c, false, false);
                    }
                    visit_block_exprs(ctx, &else_stmt.block);
                }
            }
            Statement::Loop { stop_cond, block } => {
                visit_block_exprs(ctx, block);
                visit_expr(ctx, stop_cond, false, false);
            }
            Statement::Decl(_) => {}
        }
    }
}

fn check_attribution_side_exprs(ctx: &mut RuleContext, side: &[Expr], allow_multi_ret: bool) {
    let single = side.len() == 1;

    for expr in side {
        visit_expr(ctx, expr, single, single && allow_multi_ret);
    }
}

fn is_relational(operator: &BinaryOperator) -> bool {
    matches!(
        operator,
        BinaryOperator::LessThan
            | BinaryOperator::GreaterThan
            | BinaryOperator::LessOrEq
            | BinaryOperator::GreaterOrEq
            | BinaryOperator::EqualTo
            | BinaryOperator::NotEqualTo
    )
}

fn visit_expr(ctx: &mut RuleContext, expr: &Expr, tuple_allowed: bool, allow_multi_return: bool) {
    match expr {
        Expr::Tuple(elems, span) => {
            // 5.3:tuples are only allowed in the right side of an attribution
            if !tuple_allowed {
                ctx.emit("ERR-SEM-TUPLE-NOT-ALLOWED", Some(span.clone()), &[]);
            }

            for element in elems {
                visit_expr(ctx, element, false, false);
            }
        }
        Expr::FuncCall { s_id, params, span } => {
            // 6.2: functions with multiple returns used in an expression
            // is the same as using a tuple in an expression, and it's forbidden
            if !allow_multi_return
                && let Some(SymbolEntry::Function {
                    name,
                    return_type: DataType::Tuple(return_types),
                    ..
                }) = ctx.find_symbol(s_id)
                && return_types.len() > 1
            {
                ctx.emit(
                    "ERR-SEM-CALL-FUNC-MULTI-RET-IN-EXP",
                    Some(span.clone()),
                    &[("func", name.clone()), ("ret_count", return_types.len().to_string())],
                );
            }

            for param in params {
                visit_expr(ctx, param, false, false);
            }
        }
        Expr::Binary {
            operator,
            left_hand,
            right_hand,
            span,
        } => {
            // 7.2: chained comparison
            if is_relational(operator) {
                let left_is_relational_comp = matches!(
                    left_hand.as_ref(),
                    Expr::Binary { operator: op, .. } if is_relational(op)
                );
                let right_is_relational_comp = matches!(
                    right_hand.as_ref(),
                    Expr::Binary { operator: op, .. } if is_relational(op)
                );
                if left_is_relational_comp || right_is_relational_comp {
                    ctx.emit("WAR-SEM-REL-CHAIN", Some(span.clone()), &[]);
                }
            }
            visit_expr(ctx, left_hand, false, false);
            visit_expr(ctx, right_hand, false, false);
        }
        Expr::Unary { operand, .. } => {
            visit_expr(ctx, operand, false, false);
        }
        Expr::Variable { indexes, .. } => {
            for idx in indexes {
                visit_expr(ctx, idx, false, false);
            }
        }
        Expr::ArrayInit(elems, _) => {
            for e in elems {
                visit_expr(ctx, e, false, false);
            }
        }
        Expr::Literal(_, _) => {}
    }
}

register_semantic_rule!(check_expressions);
