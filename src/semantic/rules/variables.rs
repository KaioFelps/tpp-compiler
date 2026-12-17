use std::collections::HashMap;

use crate::{
    register_semantic_rule,
    semantic::{
        ast::{Block, DataType, Decl, Expr, Program, Statement},
        rules::RuleContext,
        symbols::SymbolId,
    },
    span::Span,
};

// we repeat a lot of properties from the symbol table in purpose:
// we **cannot** modify the symbol table during the semantic checks, since
// validation functions receive an immutable reference to the master vec
// (of symbol tables).
//
// a further pass might be performed over the symble table to update some of
// these values according to the `VarInfo` insatnces
struct VarInfo {
    name: String,
    decl_span: Span,
    // might be used to provide more specific warnings related to unused variables,
    // since parameters **are** variables (local to the function's scope)
    #[allow(unused)]
    is_param: bool,
    initialized: bool,
    read: bool,
    warned_uninit: bool,
}

fn check_variables_lifecycle(ctx: &mut RuleContext, program: &Program) {
    let mut vars: HashMap<SymbolId, VarInfo> = HashMap::new();
    let mut global_names: HashMap<String, DataType> = HashMap::new();

    // 1. global declarations and parameters
    for decl in &program.declarations {
        match decl {
            Decl::Var {
                s_id,
                identifier,
                d_type,
                span,
                ..
            } => {
                if let Some(prev_type) = global_names.get(identifier) {
                    ctx.emit(
                        "WAR-SEM-VAR-DECL-PREV",
                        Some(span.clone()),
                        &[("var", identifier.clone()), ("prev_type", prev_type.to_string())],
                    );
                } else {
                    global_names.insert(identifier.clone(), d_type.clone());
                }

                vars.insert(
                    s_id.clone(),
                    VarInfo {
                        name: identifier.clone(),
                        decl_span: span.clone(),
                        is_param: false,
                        initialized: false,
                        read: false,
                        warned_uninit: false,
                    },
                );
            }
            Decl::VarInit {
                targets,
                targets_values,
                ..
            } => {
                for value in targets_values {
                    mark_expr_reads(ctx, value, &mut vars);
                }

                for target in targets {
                    mark_target_writes(ctx, target, &mut vars);
                }
            }
            Decl::Func { parameters, block, .. } => {
                let mut local_names: HashMap<String, DataType> = HashMap::new();

                for param_s_id in parameters {
                    if let Some(crate::semantic::symbols::SymbolEntry::Variable {
                        name,
                        d_type,
                        decl_span,
                        ..
                    }) = ctx.find_symbol(param_s_id)
                    {
                        local_names.insert(name.clone(), d_type.clone());
                        vars.insert(
                            param_s_id.clone(),
                            VarInfo {
                                name: name.clone(),
                                decl_span: decl_span.clone(),
                                is_param: true,
                                initialized: true,
                                read: false,
                                warned_uninit: false,
                            },
                        );
                    }
                }

                visit_block_vars(ctx, block, &mut vars, &mut local_names);
            }
        }
    }

    // 2. reports variables that has been declared but never read (including parameters)
    for info in vars.values() {
        if info.read {
            continue;
        }
        if info.initialized {
            ctx.emit(
                "WAR-SEM-VAR-DECL-INIT-NOT-USED",
                Some(info.decl_span.clone()),
                &[("var", info.name.clone())],
            );
        } else {
            ctx.emit(
                "WAR-SEM-VAR-DECL-NOT-USED",
                Some(info.decl_span.clone()),
                &[("var", info.name.clone())],
            );
        }
    }
}

fn visit_block_vars(
    ctx: &mut RuleContext,
    block: &Block,
    vars: &mut HashMap<SymbolId, VarInfo>,
    scope_names: &mut HashMap<String, DataType>,
) {
    for stmt in &block.body {
        match stmt {
            Statement::Decl(decls) => {
                for d in decls {
                    if let Decl::Var {
                        s_id,
                        identifier,
                        d_type,
                        span,
                        ..
                    } = d
                    {
                        if let Some(prev_type) = scope_names.get(identifier) {
                            ctx.emit(
                                "WAR-SEM-VAR-DECL-PREV",
                                Some(span.clone()),
                                &[("var", identifier.clone()), ("prev_type", prev_type.to_string())],
                            );
                        } else {
                            scope_names.insert(identifier.clone(), d_type.clone());
                        }

                        vars.insert(
                            s_id.clone(),
                            VarInfo {
                                name: identifier.clone(),
                                decl_span: span.clone(),
                                is_param: false,
                                initialized: false,
                                read: false,
                                warned_uninit: false,
                            },
                        );
                    }
                }
            }
            Statement::Attribution {
                targets,
                targets_values,
                ..
            } => {
                // right hands are evaluated before the targets, this is what
                // gives support for snippets such as `a, b := b, a`
                for value in targets_values {
                    mark_expr_reads(ctx, value, vars);
                }

                for target in targets {
                    mark_target_writes(ctx, target, vars);
                }
            }
            Statement::Read(target) => {
                mark_target_writes(ctx, target, vars);
            }
            Statement::Write(expr) | Statement::Expr(expr) => {
                mark_expr_reads(ctx, expr, vars);
            }
            Statement::Return(exprs, ..) => {
                for expr in exprs {
                    mark_expr_reads(ctx, expr, vars);
                }
            }
            Statement::If {
                condition,
                block,
                else_stmt,
            } => {
                mark_expr_reads(ctx, condition, vars);
                let mut inner_names = HashMap::new();
                visit_block_vars(ctx, block, vars, &mut inner_names);

                if let Some(el) = else_stmt {
                    if let Some(c) = &el.condition {
                        mark_expr_reads(ctx, c, vars);
                    }

                    let mut else_names = HashMap::new();
                    visit_block_vars(ctx, &el.block, vars, &mut else_names);
                }
            }
            Statement::Loop { stop_cond, block } => {
                let mut inner_names = HashMap::new();
                visit_block_vars(ctx, block, vars, &mut inner_names);
                mark_expr_reads(ctx, stop_cond, vars);
            }
        }
    }
}

fn mark_target_writes(ctx: &mut RuleContext, target: &Expr, vars: &mut HashMap<SymbolId, VarInfo>) {
    match target {
        Expr::Variable { s_id, indexes, .. } => {
            for idx in indexes {
                mark_expr_reads(ctx, idx, vars);
            }
            if let Some(info) = vars.get_mut(s_id) {
                info.initialized = true;
            }
        }
        Expr::Tuple(expressions, _) => {
            for expr in expressions {
                mark_target_writes(ctx, expr, vars);
            }
        }
        _ => {}
    }
}

fn mark_expr_reads(ctx: &mut RuleContext, expr: &Expr, vars: &mut HashMap<SymbolId, VarInfo>) {
    match expr {
        Expr::Variable {
            s_id,
            indexes,
            access_span,
        } => {
            for idx in indexes {
                mark_expr_reads(ctx, idx, vars);
            }
            if let Some(info) = vars.get_mut(s_id) {
                info.read = true;

                if !info.initialized && !info.warned_uninit {
                    info.warned_uninit = true;
                    ctx.emit(
                        "WAR-SEM-VAR-DECL-NOT-INIT",
                        Some(access_span.clone()),
                        &[("var", info.name.clone())],
                    );
                }
            }
        }
        Expr::Unary { operand, .. } => mark_expr_reads(ctx, operand, vars),
        Expr::Binary {
            left_hand, right_hand, ..
        } => {
            mark_expr_reads(ctx, left_hand, vars);
            mark_expr_reads(ctx, right_hand, vars);
        }
        Expr::FuncCall { params, .. } => {
            for param in params {
                mark_expr_reads(ctx, param, vars);
            }
        }
        Expr::Tuple(elements, _) | Expr::ArrayInit(elements, _) => {
            for elem_expr in elements {
                mark_expr_reads(ctx, elem_expr, vars);
            }
        }
        Expr::Literal(_, _) => {}
    }
}

register_semantic_rule!(check_variables_lifecycle);
