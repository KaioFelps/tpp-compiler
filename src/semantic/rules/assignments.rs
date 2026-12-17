use crate::{
    register_semantic_rule,
    semantic::{
        ast::{Block, DataType, Decl, Expr, Program, Statement},
        rules::{RuleContext, base_scalar_type, is_numeric_coercion},
        symbols::SymbolEntry,
    },
    span::Span,
};

fn check_assignments(ctx: &mut RuleContext, program: &Program) {
    for decl in &program.declarations {
        match decl {
            Decl::VarInit {
                targets,
                targets_values,
                span,
            } => {
                validate_attribution(ctx, targets, targets_values, span);
            }
            Decl::Func { block, .. } => {
                visit_block_assignments(ctx, block);
            }
            Decl::Var { .. } => {}
        }
    }
}

fn visit_block_assignments(ctx: &mut RuleContext, block: &Block) {
    for stmt in &block.body {
        match stmt {
            Statement::Attribution {
                targets,
                targets_values,
                span,
            } => {
                validate_attribution(ctx, targets, targets_values, span);
            }
            Statement::If { block, else_stmt, .. } => {
                visit_block_assignments(ctx, block);
                if let Some(el) = else_stmt {
                    visit_block_assignments(ctx, &el.block);
                }
            }
            Statement::Loop { block, .. } => {
                visit_block_assignments(ctx, block);
            }
            _ => {}
        }
    }
}

/// Destructures the tuple if the (left or right) `side` has a single expression
/// and it's a [`Expr::Tuple`]. (Otherwise, returns the `side` itself.)
fn unwrap_side(side: &[Expr]) -> Vec<&Expr> {
    if side.len() == 1
        && let Expr::Tuple(elems, _) = &side[0]
    {
        return elems.iter().collect();
    }

    side.iter().collect()
}

fn validate_attribution(ctx: &mut RuleContext, raw_targets: &[Expr], raw_values: &[Expr], stmt_span: &Span) {
    let targets = unwrap_side(raw_targets);
    let values = unwrap_side(raw_values);

    // 5.1: each target **must** be a variable (`Expr::Variable`)
    let mut all_targets_valid = true;
    for target in &targets {
        if !matches!(target, Expr::Variable { .. }) {
            all_targets_valid = false;
            let t_span = target.span();
            ctx.emit(
                "ERR-SEM-ATR-INVALID-TARGET",
                Some(t_span.clone()),
                &[("target", ctx.snippet(&t_span).to_string())],
            );
        }
    }

    // 5.2: the amount of targets must equal the values (also handles functions with multiple return types)
    if values.len() == 1
        && let Expr::FuncCall { s_id, .. } = values[0]
        && let Some(SymbolEntry::Function {
            name: func_name,
            return_type: DataType::Tuple(ret_types),
            ..
        }) = ctx.find_symbol(s_id)
    {
        let func_name = func_name.clone();
        let ret_types = ret_types.clone();
        if targets.len() != ret_types.len() {
            ctx.emit(
                "ERR-SEM-ATR-DIFF-NUM-TARGETS-VALUES",
                Some(stmt_span.clone()),
                &[
                    ("num_targets", targets.len().to_string()),
                    ("num_values", ret_types.len().to_string()),
                ],
            );
            return;
        }
        if all_targets_valid {
            for (target, ret_type) in targets.iter().zip(ret_types.iter()) {
                let target_type = ctx.infer_type(target);
                if is_numeric_coercion(ret_type, &target_type) {
                    let target_span = target.span();
                    ctx.emit(
                        "WAR-SEM-ATR-DIFF-TYPES-IMP-COERC-OF-RET-VAL",
                        Some(target_span.clone()),
                        &[
                            ("func", func_name.clone()),
                            ("src_type", ret_type.to_string()),
                            ("target", ctx.snippet(&target_span).to_string()),
                            ("target_type", target_type.to_string()),
                        ],
                    );
                }
            }
        }
        return;
    }

    if targets.len() != values.len() {
        ctx.emit(
            "ERR-SEM-ATR-DIFF-NUM-TARGETS-VALUES",
            Some(stmt_span.clone()),
            &[
                ("num_targets", targets.len().to_string()),
                ("num_values", values.len().to_string()),
            ],
        );
        return;
    }

    if !all_targets_valid {
        return;
    }

    // 3: verifies implicit casting for each pair of target-value
    for (target, value) in targets.iter().zip(values.iter()) {
        check_assignment_coercion(ctx, target, value);
    }
}

pub(crate) fn check_assignment_coercion(ctx: &mut RuleContext, target: &Expr, value: &Expr) {
    let target_ty = base_scalar_type(&ctx.infer_type(target));
    let target_name = ctx.snippet(&target.span()).to_string();

    if let Expr::ArrayInit(elems, _) = value {
        for elem in elems {
            check_assignment_coercion(ctx, target, elem);
        }

        return;
    }

    let value_type = base_scalar_type(&ctx.infer_type(value));
    if !is_numeric_coercion(&value_type, &target_ty) {
        return;
    }

    let value_span = value.span();
    match value {
        Expr::Variable { .. } => {
            ctx.emit(
                "WAR-SEM-ATR-DIFF-TYPES-IMP-COERC-OF-VAR",
                Some(value_span.clone()),
                &[
                    ("src", ctx.snippet(&value_span).to_string()),
                    ("src_type", value_type.to_string()),
                    ("target", target_name),
                    ("target_type", target_ty.to_string()),
                ],
            );
        }
        Expr::Literal(_, _) => {
            ctx.emit(
                "WAR-SEM-ATR-DIFF-TYPES-IMP-COERC-OF-NUM",
                Some(value_span.clone()),
                &[
                    ("value", ctx.snippet(&value_span).to_string()),
                    ("src_type", value_type.to_string()),
                    ("target", target_name),
                    ("target_type", target_ty.to_string()),
                ],
            );
        }
        Expr::FuncCall { s_id, .. } => {
            let func_name = match ctx.find_symbol(s_id) {
                Some(SymbolEntry::Function { name, .. }) => name.clone(),
                _ => ctx.snippet(&value_span).to_string(),
            };
            ctx.emit(
                "WAR-SEM-ATR-DIFF-TYPES-IMP-COERC-OF-RET-VAL",
                Some(value_span),
                &[
                    ("func", func_name),
                    ("src_type", value_type.to_string()),
                    ("target", target_name),
                    ("target_type", target_ty.to_string()),
                ],
            );
        }
        _ => {
            ctx.emit(
                "WAR-SEM-ATR-DIFF-TYPES-IMP-COERC-OF-EXP",
                Some(value_span.clone()),
                &[
                    ("expr", ctx.snippet(&value_span).to_string()),
                    ("src_type", value_type.to_string()),
                    ("target", target_name),
                    ("target_type", target_ty.to_string()),
                ],
            );
        }
    }
}

register_semantic_rule!(check_assignments);
