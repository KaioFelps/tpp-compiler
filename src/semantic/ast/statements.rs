use crate::{
    errors::TppResult,
    parser::{CstNode, CstNodeKind, grammar::NonTerminal},
    semantic::{
        SemanticAnalyser,
        ast::{Block, ElseStatement, Statement},
    },
    token::TokenKind,
};

impl<'this> SemanticAnalyser<'this> {
    /// Walks the right-recursive `Block ::= Action FIM_DE_SENTENCA Block | ε` chain
    /// iteratively, in the **current** scope.
    pub(super) fn lower_block_body(&mut self, node: &CstNode<'_>) -> TppResult<Vec<Statement>> {
        let mut body = Vec::new();
        let mut current = node;

        loop {
            let mut next = None;
            for child in current.children() {
                match child.kind() {
                    CstNodeKind::Terminal(t) if *t.kind() == TokenKind::FimDeSentenca => {}
                    CstNodeKind::NonTerminal(NonTerminal::Action) => body.extend(self.lower_action(child)?),
                    CstNodeKind::NonTerminal(NonTerminal::Block) => next = Some(child),
                    _ => return Err(self.generate_unexpected_err(child)),
                }
            }
            match next {
                Some(n) => current = n,
                None => return Ok(body),
            }
        }
    }

    /// A nested block (`se`, `repita`, `senao`) with its own scope.
    pub(super) fn lower_block(&mut self, node: &CstNode<'_>) -> TppResult<Block> {
        let symbol_table = self.enter_new_scope();
        let body = self.lower_block_body(node);
        self.exit_current_scope();

        Ok(Block {
            symbol_table,
            body: body?,
        })
    }

    pub(super) fn lower_action(&mut self, node: &CstNode<'_>) -> TppResult<Vec<Statement>> {
        let inner = self.get_first_child(node)?;

        let Some(inner_as_non_term) = inner.non_terminal() else {
            return Err(self.generate_unexpected_err(inner));
        };

        match inner_as_non_term {
            NonTerminal::Expr => Ok(vec![Statement::Expr(self.lower_expr(inner)?)]),
            NonTerminal::Attribution => self.lower_attribution(inner),
            NonTerminal::If => Ok(vec![self.lower_if(inner)?]),
            NonTerminal::Loop => Ok(vec![self.lower_loop(inner)?]),
            NonTerminal::Return => Ok(vec![Statement::Return(self.collect_exprs(inner)?, inner.into())]),
            NonTerminal::VarDeclaration => {
                let var_decl = self.lower_var_declaration(inner)?;
                Ok(vec![Statement::Decl(var_decl)])
            }
            NonTerminal::Read => {
                let var = inner
                    .get_first_child_of_non_terminal(&NonTerminal::Var)
                    .ok_or_else(|| self.generate_unexpected_err(inner))?;

                self.in_write_target = true;
                let expr = self.lower_var_use(var);
                self.in_write_target = false;

                Ok(vec![Statement::Read(expr?)])
            }
            NonTerminal::Write => {
                let expr = inner
                    .get_first_child_of_non_terminal(&NonTerminal::Expr)
                    .ok_or_else(|| self.generate_unexpected_err(inner))?;

                Ok(vec![Statement::Write(self.lower_expr(expr)?)])
            }
            _ => Err(self.generate_unexpected_err(inner)),
        }
    }

    /// Lowers variable attributions.
    ///
    /// ## Note
    /// It **does handle chained attribution** by lowering them into multiple attribution statements.
    ///
    /// ## Examples
    /// `a, b := e1, e2` is parsed as a [`Statement::Attribution`].
    ///
    /// A chained `a := b := e` is lowered to `b := e; a := b` and then each attribution is
    /// parsed as a [`Statement::Attribution`].
    ///
    pub(super) fn lower_attribution(&mut self, node: &CstNode<'_>) -> TppResult<Vec<Statement>> {
        let mut children = node.children().iter();
        let target_list = children
            .next()
            .filter(|child| child.is_of_non_terminal(&NonTerminal::ExprList))
            .ok_or_else(|| self.generate_unexpected_err(node))?;

        let attribution_operator = children.next().ok_or_else(|| self.generate_unexpected_err(node))?;

        if attribution_operator.get_token_kind() != Some(&TokenKind::Atribuicao) {
            return Err(self.generate_unexpected_err(attribution_operator));
        }

        let rhs = children.next().ok_or_else(|| self.generate_unexpected_err(node))?;

        // whether every target is a plain variable (ERR-SEM-ATR-INVALID-TARGET) is checked by a later pass.
        // same goes for ensuring that each variable has one value attributed to it in the statement
        self.in_write_target = true;
        let targets = self.collect_exprs(target_list);
        self.in_write_target = false;
        let targets = targets?;

        match rhs.non_terminal() {
            Some(NonTerminal::ExprList) => {
                let targets_values = self.collect_exprs(rhs)?;

                Ok(vec![Statement::Attribution {
                    targets,
                    targets_values,
                    span: rhs.into(),
                }])
            }
            // handles chained attributions
            Some(NonTerminal::Attribution) => {
                let mut stmts = self.lower_attribution(rhs)?;
                let targets_values = match stmts.last() {
                    Some(Statement::Attribution { targets: inner, .. }) => inner.clone(),
                    _ => return Err(self.generate_unexpected_err(rhs)),
                };

                stmts.push(Statement::Attribution {
                    targets,
                    targets_values,
                    span: node.into(),
                });

                Ok(stmts)
            }
            _ => Err(self.generate_unexpected_err(rhs)),
        }
    }

    pub(super) fn lower_if(&mut self, node: &CstNode<'_>) -> TppResult<Statement> {
        let mut condition = None;
        let mut then_block = None;
        let mut else_block = None;

        for child in node.children() {
            match child.non_terminal() {
                Some(NonTerminal::Expr) => condition = Some(self.lower_expr(child)?),
                Some(NonTerminal::Block) if then_block.is_none() => then_block = Some(self.lower_block(child)?),
                Some(NonTerminal::Block) => else_block = Some(self.lower_block(child)?),
                _ => {}
            }
        }

        let (Some(condition), Some(block)) = (condition, then_block) else {
            return Err(self.generate_unexpected_err(node));
        };

        Ok(Statement::If {
            condition: Box::new(condition),
            block,
            else_stmt: else_block.map(|block| ElseStatement { condition: None, block }),
        })
    }

    pub(super) fn lower_loop(&mut self, node: &CstNode<'_>) -> TppResult<Statement> {
        let mut block = None;
        let mut stop_cond = None;

        for child in node.children() {
            match child.non_terminal() {
                Some(NonTerminal::Block) => block = Some(self.lower_block(child)?),
                Some(NonTerminal::Expr) => stop_cond = Some(self.lower_expr(child)?),
                _ => {}
            }
        }

        let (Some(block), Some(stop_cond)) = (block, stop_cond) else {
            return Err(self.generate_unexpected_err(node));
        };

        Ok(Statement::Loop {
            stop_cond: Box::new(stop_cond),
            block,
        })
    }
}
