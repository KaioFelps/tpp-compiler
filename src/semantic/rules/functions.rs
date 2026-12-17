use crate::{
    register_semantic_rule,
    semantic::{
        ast::{Block, DataType, Decl, Expr, Program, Statement},
        rules::{RuleContext, base_scalar_type, is_numeric_coercion},
        symbols::SymbolEntry,
    },
};

/// 1.1: every TPP program **must** have one function called `principal`
fn check_main_exists(ctx: &mut RuleContext, program: &Program) {
    // TODO: change the symbol table inner name table to maybe get to use it to
    // find out whether it's been declared.
    // cant do this rn cuz both variables and functions might be registered
    // in the symbol table's name map, and it's allowed a variable and a function
    // to have the same name in the same scope (i guess, since they have different
    // symbol ids)... i would have to test this better before doing this

    let has_main = program.declarations.iter().any(|decl| match decl {
        Decl::Func { identifier, .. } => identifier == "principal",
        _ => false,
    });

    if !has_main {
        ctx.emit("ERR-SEM-MAIN-NOT-DECL", None, &[]);
    }
}

/// 1.3, 1.5 (calls to `principal`) and 3 (args coercion).
fn check_function_calls(ctx: &mut RuleContext, program: &Program) {
    for decl in &program.declarations {
        match decl {
            Decl::VarInit {
                targets,
                targets_values,
                ..
            } => {
                for expr in targets.iter().chain(targets_values.iter()) {
                    visit_expr_calls(ctx, program, expr, None);
                }
            }
            Decl::Func { identifier, block, .. } => {
                visit_block_calls(ctx, program, block, Some(identifier.as_str()));
            }
            Decl::Var { .. } => (),
        }
    }
}

fn visit_block_calls(ctx: &mut RuleContext, program: &Program, block: &Block, current_func: Option<&str>) {
    for stmt in &block.body {
        match stmt {
            Statement::Expr(e) | Statement::Read(e) | Statement::Write(e) => {
                visit_expr_calls(ctx, program, e, current_func);
            }
            Statement::Attribution {
                targets,
                targets_values,
                ..
            } => {
                for e in targets.iter().chain(targets_values.iter()) {
                    visit_expr_calls(ctx, program, e, current_func);
                }
            }
            Statement::If {
                condition,
                block,
                else_stmt,
            } => {
                visit_expr_calls(ctx, program, condition, current_func);
                visit_block_calls(ctx, program, block, current_func);

                if let Some(else_stmt) = else_stmt {
                    if let Some(cond) = &else_stmt.condition {
                        visit_expr_calls(ctx, program, cond, current_func);
                    }

                    visit_block_calls(ctx, program, &else_stmt.block, current_func);
                }
            }
            Statement::Loop { stop_cond, block } => {
                visit_block_calls(ctx, program, block, current_func);
                visit_expr_calls(ctx, program, stop_cond, current_func);
            }
            Statement::Return(exprs, ..) => {
                for expr in exprs {
                    visit_expr_calls(ctx, program, expr, current_func);
                }
            }
            Statement::Decl(_) => {}
        }
    }
}

fn visit_expr_calls(ctx: &mut RuleContext, program: &Program, expr: &Expr, current_func: Option<&str>) {
    match expr {
        Expr::FuncCall { s_id, params, span } => {
            for arg in params {
                visit_expr_calls(ctx, program, arg, current_func);
            }

            let Some(Decl::Func {
                identifier,
                parameters: formal_params,
                ..
            }) = ctx.find_func_decl(program, s_id)
            else {
                return;
            };

            // 1.5: check calls to `principal` function
            if identifier == "principal" {
                if current_func == Some("principal") {
                    ctx.emit("WAR-SEM-CALL-REC-FUNC-MAIN", Some(span.clone()), &[]);
                } else {
                    ctx.emit("ERR-SEM-CALL-FUNC-MAIN-NOT-ALLOWED", Some(span.clone()), &[]);
                }
            }

            // 1.3: amount of parameters must match
            if params.len() < formal_params.len() {
                ctx.emit(
                    "ERR-SEM-CALL-FUNC-WITH-FEW-ARGS",
                    Some(span.clone()),
                    &[("func", identifier.clone())],
                );
            } else if params.len() > formal_params.len() {
                ctx.emit(
                    "ERR-SEM-CALL-FUNC-WITH-MANY-ARGS",
                    Some(span.clone()),
                    &[("func", identifier.clone())],
                );
            }

            // 3: implicit coercion of params
            for (arg_expr, param_id) in params.iter().zip(formal_params.iter()) {
                let Some(SymbolEntry::Variable { d_type: param_type, .. }) = ctx.find_symbol(param_id) else {
                    continue;
                };

                let arg_type = ctx.infer_type(arg_expr);
                let arg_base = base_scalar_type(&arg_type);
                let param_base = base_scalar_type(param_type);

                if is_numeric_coercion(&arg_base, &param_base) {
                    ctx.emit(
                        "WAR-SEM-ATR-DIFF-TYPES-IMP-COERC-OF-FUNC-ARG",
                        Some(arg_expr.span()),
                        &[
                            ("func", identifier.clone()),
                            ("arg_type", arg_base.to_string()),
                            ("param_type", param_base.to_string()),
                        ],
                    );
                }
            }
        }
        Expr::Unary { operand, .. } => {
            visit_expr_calls(ctx, program, operand, current_func);
        }
        Expr::Binary {
            left_hand, right_hand, ..
        } => {
            visit_expr_calls(ctx, program, left_hand, current_func);
            visit_expr_calls(ctx, program, right_hand, current_func);
        }
        Expr::Variable { indexes, .. } => {
            for idx in indexes {
                visit_expr_calls(ctx, program, idx, current_func);
            }
        }
        Expr::Tuple(elems, _) | Expr::ArrayInit(elems, _) => {
            for e in elems {
                visit_expr_calls(ctx, program, e, current_func);
            }
        }
        Expr::Literal(_, _) => {}
    }
}

/// 1.5 e 6.1: validates the types and amount of values from `retorna` statements
fn check_function_returns(ctx: &mut RuleContext, program: &Program) {
    for decl in &program.declarations {
        let Decl::Func {
            identifier,
            return_type,
            span,
            block,
            ..
        } = decl
        else {
            continue;
        };

        let expected_types: Vec<DataType> = match return_type {
            DataType::Void => vec![],
            DataType::Tuple(ts) => ts.clone(),
            other => vec![other.clone()],
        };

        let mut found_return = false;
        visit_block_returns(ctx, block, identifier, &expected_types, &mut found_return);

        let func_should_return_but_didnt = !expected_types.is_empty() && !found_return;
        if func_should_return_but_didnt {
            ctx.emit(
                "ERR-SEM-FUNC-RET-TYPE-ERROR",
                Some(span.clone()),
                &[
                    ("func", identifier.clone()),
                    ("expected_type", return_type.to_string()),
                    ("actual_type", DataType::Void.to_string()),
                ],
            );
        }
    }
}

fn visit_block_returns(
    ctx: &mut RuleContext,
    block: &Block,
    func_name: &str,
    expected_types: &[DataType],
    found_return: &mut bool,
) {
    for stmt in &block.body {
        match stmt {
            Statement::Return(exprs, span) => {
                *found_return = true;

                let func_should_return_nothing_but_did = expected_types.is_empty() && !exprs.is_empty();
                if func_should_return_nothing_but_did {
                    let actual = if exprs.len() == 1 {
                        ctx.infer_type(&exprs[0]).to_string()
                    } else {
                        DataType::Tuple(exprs.iter().map(|e| ctx.infer_type(e)).collect()).to_string()
                    };
                    ctx.emit(
                        "ERR-SEM-FUNC-RET-TYPE-ERROR",
                        Some(span.clone()),
                        &[
                            ("func", func_name.to_string()),
                            ("expected_type", DataType::Void.to_string()),
                            ("actual_type", actual),
                        ],
                    );
                    continue;
                }

                // 6.1: returned different amount of values than its signature
                if expected_types.len() != exprs.len() {
                    if expected_types.len() > 1 || exprs.len() > 1 {
                        ctx.emit(
                            "ERR-SEM-FUNC-RET-NUM-ERROR",
                            Some(span.clone()),
                            &[
                                ("func", func_name.to_string()),
                                ("expected_count", expected_types.len().to_string()),
                                ("actual_count", exprs.len().to_string()),
                            ],
                        );
                    } else {
                        ctx.emit(
                            "ERR-SEM-FUNC-RET-TYPE-ERROR",
                            Some(span.clone()),
                            &[
                                ("func", func_name.to_string()),
                                ("expected_type", expected_types[0].to_string()),
                                ("actual_type", DataType::Void.to_string()),
                            ],
                        );
                    }
                    continue;
                }

                // 1.5: checks the type of each returned value
                for (expected, expr) in expected_types.iter().zip(exprs.iter()) {
                    let actual = ctx.infer_type(expr);
                    if !matches!(actual, DataType::Unresolved)
                        && std::mem::discriminant(expected) != std::mem::discriminant(&actual)
                    {
                        ctx.emit(
                            "ERR-SEM-FUNC-RET-TYPE-ERROR",
                            Some(expr.span()),
                            &[
                                ("func", func_name.to_string()),
                                ("expected_type", expected.to_string()),
                                ("actual_type", actual.to_string()),
                            ],
                        );
                    }
                }
            }
            Statement::If { block, else_stmt, .. } => {
                visit_block_returns(ctx, block, func_name, expected_types, found_return);
                if let Some(el) = else_stmt {
                    visit_block_returns(ctx, &el.block, func_name, expected_types, found_return);
                }
            }
            Statement::Loop { block, .. } => {
                visit_block_returns(ctx, block, func_name, expected_types, found_return);
            }
            _ => {}
        }
    }
}

register_semantic_rule!(check_main_exists);
register_semantic_rule!(check_function_calls);
register_semantic_rule!(check_function_returns);
