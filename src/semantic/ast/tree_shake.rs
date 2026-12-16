use crate::{
    errors::TppResult,
    parser::{CstNode, CstNodeKind, grammar::NonTerminal},
    semantic::{SemanticAnalyser, ast::Program},
    token::TokenKind,
};

/// Tree-shakes away intermediary [`CstNode`]s and parses the remaining tree
/// to the structured AST nodes.
///
/// # Errors
/// It emits errors unless it's irrecoverable such that it is impossible to continue parsing the AST
/// (in which case it early returns).
///
/// ## Note
/// Symbols are declared/resolved on the fly through the `analyser`, so declarations must appear
/// in symbol tables before they're actually used.
pub fn tree_shake(analyser: &mut SemanticAnalyser, cst_root: CstNode<'_>) -> TppResult<Program> {
    // we use an assert here because this is a developer error rather than an error from the compiler,
    // so it's not fair even to use the unexpected semantic error at all... Let it crash
    assert!(
        cst_root.is_root(),
        "Error: `tree_shake` expected the `Program` root CST node, but got a {:?}",
        match cst_root.kind() {
            CstNodeKind::NonTerminal(non_term) => format!("non-terminal \"{non_term:?}\""),
            CstNodeKind::Terminal(token) => format!("terminal of kind \"{:?}\"", token.kind()),
        }
    );

    let mut declarations = Vec::new();

    for child in cst_root.children() {
        match child.kind() {
            CstNodeKind::Terminal(token) if *token.kind() == TokenKind::FimDeSentenca => continue,
            CstNodeKind::Terminal(token) => {
                return Err(analyser.generate_error("ERR-SEM-INESPERADO", Some(token.into())));
            }
            CstNodeKind::NonTerminal(NonTerminal::Declaration) => {
                declarations.extend(analyser.lower_declaration(child)?);
            }
            CstNodeKind::NonTerminal(_) => return Err(analyser.generate_unexpected_err(child)),
        }
    }

    Ok(Program { declarations })
}
