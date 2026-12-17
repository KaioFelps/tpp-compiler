//! # Concrete Syntax Tree
//! This module contains the structs and other artifacts needed to produce
//! an concrete syntax tree (CST) from [`Token`]s and [`TokenKind`]s.

use crate::{
    parser::grammar::NonTerminal,
    token::{CanBeOfKind, Token, TokenKind},
};

#[derive(Debug)]
pub enum CstNodeKind<'this> {
    NonTerminal(NonTerminal),
    Terminal(Token<'this>),
}

#[derive(Debug)]
pub struct CstNode<'this> {
    pub(super) kind: CstNodeKind<'this>,
    pub(super) children: Vec<CstNode<'this>>,
    is_root: bool,
}

impl<'this> CstNode<'this> {
    pub fn new_terminal(token: Token<'this>) -> Self {
        Self {
            kind: CstNodeKind::Terminal(token),
            children: Vec::new(),
            is_root: false,
        }
    }

    pub fn new_non_terminal(non_terminal: NonTerminal) -> Self {
        Self {
            kind: CstNodeKind::NonTerminal(non_terminal),
            children: Vec::new(),
            is_root: false,
        }
    }

    pub fn new_root() -> Self {
        Self {
            kind: CstNodeKind::NonTerminal(NonTerminal::Program),
            children: Vec::new(),
            is_root: true,
        }
    }

    pub fn append_child(&mut self, node: CstNode<'this>) {
        self.children.push(node);
    }

    /// Gets the rightmost token of its children or its own token if it has no children (i.e., it's a terminal).
    /// When being used to accuse an unexpected EOF error, the returned token is the closest token to the EOF.
    ///
    /// ## Note
    /// This method ignores nodes whose token's kind is [`TokenKind::FimDeSentenca`], since these tokens are
    /// virtual and thus are not visible in the actual source code.
    pub fn get_last_token(&self) -> Option<&Token<'this>> {
        match &self.kind {
            CstNodeKind::Terminal(token) if token.is_of_kind(TokenKind::FimDeSentenca) => None,
            CstNodeKind::Terminal(token) => Some(token),
            CstNodeKind::NonTerminal(_) => self.children.iter().rev().find_map(Self::get_last_token),
        }
    }

    /// Gets the leftmost token of its children or its own token if it has one (i.e., it's a terminal).
    ///
    /// ## Note
    /// This token is useful to getting the initial token of a statement or expression. If you want to accuse
    /// some syntax error such as unexpected EOF error, you might want to use [`CstNode::get_last_token`] instead.
    pub fn get_first_token(&self) -> Option<&Token<'this>> {
        match &self.kind {
            CstNodeKind::Terminal(token) if *token.kind() == TokenKind::FimDeSentenca => None,
            CstNodeKind::Terminal(token) => Some(token),
            CstNodeKind::NonTerminal(_) => self.children().iter().find_map(Self::get_first_token),
        }
    }

    pub fn with_child(mut self, node: CstNode<'this>) -> Self {
        self.children.push(node);
        self
    }

    pub fn is_root(&self) -> bool {
        self.is_root
    }

    pub fn kind(&self) -> &CstNodeKind<'_> {
        &self.kind
    }

    pub fn children(&self) -> &[CstNode<'this>] {
        &self.children
    }

    pub fn non_terminal(&self) -> Option<&NonTerminal> {
        match &self.kind {
            CstNodeKind::NonTerminal(non_terminal) => Some(non_terminal),
            CstNodeKind::Terminal(_) => None,
        }
    }

    pub fn is_of_non_terminal(&self, expected: &NonTerminal) -> bool {
        matches!(&self.kind, CstNodeKind::NonTerminal(kind) if kind.eq( expected))
    }

    pub fn get_token_kind(&self) -> Option<&TokenKind> {
        match &self.kind {
            CstNodeKind::Terminal(token) => Some(token.kind()),
            CstNodeKind::NonTerminal(_) => None,
        }
    }

    pub fn get_first_child_of_non_terminal(&self, expected: &NonTerminal) -> Option<&CstNode<'this>> {
        self.children().iter().find(|child| child.is_of_non_terminal(expected))
    }

    /// Gets the [`TokenKind`] of an operator node (i.e., a single-child node (chain)).
    pub fn operator_kind(&self) -> Option<&TokenKind> {
        match &self.kind {
            CstNodeKind::Terminal(token) => Some(token.kind()),
            CstNodeKind::NonTerminal(_) => match self.children() {
                [only_child] => only_child.get_token_kind(),
                _ => None,
            },
        }
    }
}
