use crate::{
    register_semantic_rule,
    semantic::{
        ast::{Block, DataType, Decl, Expr, Program, Statement},
        rules::{RuleContext, array_dims, eval_const_int},
        symbols::SymbolEntry,
    },
};

fn check_arrays(ctx: &mut RuleContext, program: &Program) {
    for decl in &program.declarations {
        match decl {
            Decl::Var {
                identifier, dimensions, ..
            } => {
                check_var_decl_dimensions(ctx, identifier, dimensions);
            }
            Decl::VarInit {
                targets,
                targets_values,
                ..
            } => {
                check_attribution_arrays(ctx, targets, targets_values);
            }
            Decl::Func { block, .. } => {
                visit_block_arrays(ctx, block);
            }
        }
    }
}

fn visit_block_arrays(ctx: &mut RuleContext, block: &Block) {
    for stmt in &block.body {
        match stmt {
            Statement::Decl(decls) => {
                for decl in decls {
                    if let Decl::Var {
                        identifier, dimensions, ..
                    } = decl
                    {
                        check_var_decl_dimensions(ctx, identifier, dimensions);
                    }
                }
            }
            Statement::Attribution {
                targets,
                targets_values,
                ..
            } => {
                check_attribution_arrays(ctx, targets, targets_values);
            }
            Statement::Expr(expr) | Statement::Read(expr) | Statement::Write(expr) => {
                visit_expr_arrays(ctx, expr, false);
            }
            Statement::Return(exprs, ..) => {
                for expr in exprs {
                    visit_expr_arrays(ctx, expr, false);
                }
            }
            Statement::If {
                condition,
                block,
                else_stmt,
            } => {
                visit_expr_arrays(ctx, condition, false);
                visit_block_arrays(ctx, block);

                if let Some(else_stmt) = else_stmt {
                    if let Some(else_condition) = &else_stmt.condition {
                        visit_expr_arrays(ctx, else_condition, false);
                    }

                    visit_block_arrays(ctx, &else_stmt.block);
                }
            }
            Statement::Loop { stop_cond, block } => {
                visit_block_arrays(ctx, block);
                visit_expr_arrays(ctx, stop_cond, false);
            }
        }
    }
}

fn check_attribution_arrays(ctx: &mut RuleContext, targets: &[Expr], values: &[Expr]) {
    for target in targets {
        visit_expr_arrays(ctx, target, false);
    }

    for (i, val) in values.iter().enumerate() {
        if let Expr::ArrayInit(_, _) = val {
            if let Some(target) = targets.get(i) {
                let target_ty = ctx.infer_type(target);
                let target_dims = array_dims(&target_ty);
                let target_name = ctx.snippet(&target.span()).to_string();
                validate_array_init(ctx, val, &target_dims, &target_name);
            }

            visit_expr_arrays(ctx, val, true);
            continue;
        }

        visit_expr_arrays(ctx, val, false);
    }
}

fn validate_array_init(ctx: &mut RuleContext, init: &Expr, remaining_dimensions: &[Option<usize>], target_name: &str) {
    let Expr::ArrayInit(elems, span) = init else {
        return;
    };

    let is_scalar = remaining_dimensions.is_empty();
    if is_scalar {
        if elems.iter().any(|e| matches!(e, Expr::ArrayInit(_, _))) {
            ctx.emit(
                "ERR-SEM-ARRAY-INIT-DIM",
                Some(span.clone()),
                &[("var", target_name.to_string())],
            );
        } else if elems.len() > 1 {
            ctx.emit(
                "WAR-SEM-ARRAY-INIT-EXCESS-ELEMS",
                Some(span.clone()),
                &[("var", target_name.to_string())],
            );
        }
        return;
    }

    if let Some(max_len) = remaining_dimensions[0] {
        let has_excedent_elements_in_current_dimension = elems.len() > max_len;
        if has_excedent_elements_in_current_dimension {
            ctx.emit(
                "WAR-SEM-ARRAY-INIT-EXCESS-ELEMS",
                Some(span.clone()),
                &[("var", target_name.to_string())],
            );
        }
    }

    for elem in elems {
        if matches!(elem, Expr::ArrayInit(_, _)) {
            if remaining_dimensions.len() == 1 {
                ctx.emit(
                    "ERR-SEM-ARRAY-INIT-DIM",
                    Some(elem.span()),
                    &[("var", target_name.to_string())],
                );

                continue;
            }

            validate_array_init(ctx, elem, &remaining_dimensions[1..], target_name);
        }
    }
}

fn visit_expr_arrays(ctx: &mut RuleContext, expr: &Expr, allow_array_init: bool) {
    match expr {
        Expr::ArrayInit(elements, span) => {
            if !allow_array_init {
                ctx.emit("ERR-SEM-ARRAY-INIT-IN-EXP", Some(span.clone()), &[]);
            }

            for elem in elements {
                visit_expr_arrays(ctx, elem, allow_array_init);
            }
        }
        Expr::Variable { s_id, indexes, .. } => {
            let (var_name, dimensions) = match ctx.find_symbol(s_id) {
                Some(SymbolEntry::Variable { name, d_type, .. }) => (name.clone(), array_dims(d_type)),
                _ => return,
            };

            for (dimension_idx, index_expr) in indexes.iter().enumerate() {
                visit_expr_arrays(ctx, index_expr, false);

                // 4.1: indexes must be integers
                let idx_ty = ctx.infer_type(index_expr);
                if !matches!(idx_ty, DataType::Integer | DataType::Unresolved) {
                    ctx.emit(
                        "ERR-SEM-ARRAY-INDEX-NOT-INT",
                        Some(index_expr.span()),
                        &[("var", var_name.clone())],
                    );
                    continue;
                }

                // 4.2: const indexes must be within [0, size[ range
                if let Some(const_value) = eval_const_int(index_expr, ctx.source_code) {
                    let out_of_range = const_value < 0
                        || dimensions
                            .get(dimension_idx)
                            .and_then(|d| *d)
                            .is_some_and(|max| (const_value as usize) >= max);

                    if out_of_range {
                        ctx.emit(
                            "ERR-SEM-ARRAY-INDEX-OUT-OF-RANGE",
                            Some(index_expr.span()),
                            &[("var", var_name.clone())],
                        );
                    }
                }
            }
        }
        Expr::Unary { operand, .. } => visit_expr_arrays(ctx, operand, false),
        Expr::Binary {
            left_hand, right_hand, ..
        } => {
            visit_expr_arrays(ctx, left_hand, false);
            visit_expr_arrays(ctx, right_hand, false);
        }
        Expr::FuncCall { params, .. } => {
            for param in params {
                visit_expr_arrays(ctx, param, false);
            }
        }
        Expr::Tuple(elements, _) => {
            for elem in elements {
                visit_expr_arrays(ctx, elem, false);
            }
        }
        Expr::Literal(_, _) => {}
    }
}

fn check_var_decl_dimensions(ctx: &mut RuleContext, identifier: &str, dimensions: &[Expr]) {
    for dim_expr in dimensions {
        // handle cases where the index is the result of another array access (e.g.: `v[u[1.5]]`)
        visit_expr_arrays(ctx, dim_expr, false);

        // 4.1: the size of the dimension must be an integer
        let dim_ty = ctx.infer_type(dim_expr);
        if !matches!(dim_ty, DataType::Integer | DataType::Unresolved) {
            ctx.emit(
                "ERR-SEM-ARRAY-INDEX-NOT-INT",
                Some(dim_expr.span()),
                &[("var", identifier.to_string())],
            );
            continue;
        }

        // 4.2: const sizes in the declaration stmts must be > 0
        if let Some(const_val) = eval_const_int(dim_expr, ctx.source_code)
            && const_val <= 0
        {
            ctx.emit(
                "ERR-SEM-ARRAY-INDEX-OUT-OF-RANGE",
                Some(dim_expr.span()),
                &[("var", identifier.to_string())],
            );
        }
    }
}

register_semantic_rule!(check_arrays);
