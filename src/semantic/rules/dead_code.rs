use std::collections::{HashSet, VecDeque};

use crate::{
    register_semantic_rule,
    semantic::{
        ast::{Decl, Program},
        rules::RuleContext,
        symbols::{SymbolEntry, SymbolId},
    },
};

/// Analyses and reports declared but unreachable symbols
///
/// ## Note
/// This performs a BFS search from the `principal` function using its [`SymbolEntry::Function::referenced_symbols`]
fn check_dead_symbols(ctx: &mut RuleContext, program: &Program) {
    let mut reachable = HashSet::<SymbolId>::new();
    let mut queue = VecDeque::<SymbolId>::new();

    let main_func_id = program.declarations.iter().find_map(|decl| match decl {
        Decl::Func { s_id, identifier, .. } if identifier == "principal" => Some(s_id.clone()),
        _ => None,
    });

    if let Some(id) = main_func_id {
        reachable.insert(id.clone());
        queue.push_back(id);
    }

    while let Some(sym_id) = queue.pop_front() {
        if let Some(SymbolEntry::Function { referenced_symbols, .. }) = ctx.find_symbol(&sym_id) {
            for target_id in referenced_symbols {
                if reachable.insert(target_id.clone()) {
                    queue.push_back(target_id.clone());
                }
            }
        }
    }

    for decl in &program.declarations {
        if let Decl::Func {
            s_id, identifier, span, ..
        } = decl
            && !reachable.contains(s_id)
        {
            ctx.emit(
                "WAR-SEM-FUNC-DECL-NOT-USED",
                Some(span.clone()),
                &[("func", identifier.clone())],
            );
        }
    }
}

register_semantic_rule!(check_dead_symbols);
