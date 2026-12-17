#[allow(unused)]
use crate::errors::TppCompilerError;
use crate::{
    errors::TppResult,
    parser::{CstNode, CstNodeKind},
    semantic::{SemanticAnalyser, symbols::SymbolId},
    span::Span,
    token::{CanBeOfKind, TokenKind},
};

impl<'this> SemanticAnalyser<'this> {
    /// Gets the first child of `node` or else generates a semantic [`TppCompilerError`].
    pub(super) fn get_first_child<'a, 't>(&mut self, node: &'a CstNode<'t>) -> TppResult<&'a CstNode<'t>> {
        node.children()
            .first()
            .ok_or_else(|| self.generate_unexpected_err(node))
    }

    /// Gets the name and a span of the first `Ident` terminal directly under `node`.
    pub(super) fn get_ident_of_node(&mut self, node: &CstNode<'_>) -> TppResult<(String, Span)> {
        for child in node.children() {
            if let CstNodeKind::Terminal(token) = child.kind()
                && token.is_of_kind(TokenKind::Ident)
            {
                return Ok((token.value().to_string(), token.into()));
            }
        }

        Err(self.generate_unexpected_err(node))
    }

    /// Resolves `name` to its symbol. When it isn't declared, the error is emitted (not returned,
    /// so the remaining errors of the program are still found) and a fresh, unregistered
    /// [`SymbolId`] stands in for it.
    pub(super) fn resolve_or_report(
        &mut self,
        name: &str,
        span: &Span,
        error_key: &'static str,
        name_arg: &'static str,
    ) -> SymbolId {
        if let Some(s_id) = self.resolve(name) {
            return s_id;
        }
        let error = self
            .generate_error(error_key, Some(span.clone()))
            .with_extra_arg(name_arg, name);

        self.emit_error(error);
        SymbolId::new()
    }
}
