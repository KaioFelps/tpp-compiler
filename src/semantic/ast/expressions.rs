use crate::{
    errors::TppResult,
    parser::{CstNode, CstNodeKind, grammar::NonTerminal},
    semantic::{
        SemanticAnalyser,
        ast::{BinaryOperator, DataType, Expr, UnaryOperator},
        symbols::SymbolId,
    },
    span::Span,
    token::TokenKind,
};

impl<'this> SemanticAnalyser<'this> {
    /// Lowers every [`Expr`] under `node`, descending into `ExprList`s ([`Vec<Expr>`]).
    /// (This ignores punctuations).
    pub(super) fn collect_exprs(&mut self, node: &CstNode<'_>) -> TppResult<Vec<Expr>> {
        let mut out = Vec::new();

        for child in node.children() {
            match child.kind() {
                CstNodeKind::Terminal(_) => {}
                CstNodeKind::NonTerminal(NonTerminal::Expr) => out.push(self.lower_expr(child)?),
                CstNodeKind::NonTerminal(NonTerminal::ExprList) => out.extend(self.collect_exprs(child)?),
                CstNodeKind::NonTerminal(_) => return Err(self.generate_unexpected_err(child)),
            }
        }

        Ok(out)
    }

    pub(super) fn lower_expr(&mut self, node: &CstNode<'_>) -> TppResult<Expr> {
        let Some(non_term) = node.non_terminal() else {
            return Err(self.generate_unexpected_err(node));
        };

        match non_term {
            NonTerminal::Expr | NonTerminal::SimpleExpr | NonTerminal::AdditionExpr | NonTerminal::ProductExpr => {
                self.lower_binary_chain(node)
            }
            NonTerminal::UnaryExpr => self.lower_unary(node),
            NonTerminal::Factor => self.lower_factor(node),
            NonTerminal::Var => self.lower_var_use(node),
            NonTerminal::Number => self.lower_number(node),
            NonTerminal::FuncCall => self.lower_func_call(node),
            NonTerminal::Tuple => Ok(Expr::Tuple(self.collect_exprs(node)?, node.into())),
            NonTerminal::ArrInitialization => Ok(Expr::ArrayInit(self.collect_exprs(node)?, node.into())),
            _ => Err(self.generate_unexpected_err(node)),
        }
    }

    /// Handles `operand (operator operand)*` nested binary expressions, always folding to the left.
    /// A single child is simply traversed.
    pub(super) fn lower_binary_chain(&mut self, node: &CstNode<'_>) -> TppResult<Expr> {
        let mut children = node.children().iter();
        let first = children.next().ok_or_else(|| self.generate_unexpected_err(node))?;
        let start: Span = first.into();
        let mut left = self.lower_expr(first)?;

        while let Some(op_node) = children.next() {
            let operator = self.lower_binary_operator(op_node)?;
            let rhs_node = children.next().ok_or_else(|| self.generate_unexpected_err(op_node))?;
            let right = self.lower_expr(rhs_node)?;

            left = Expr::Binary {
                operator,
                left_hand: Box::new(left),
                right_hand: Box::new(right),
                span: start.clone().merge(rhs_node.into()),
            };
        }

        Ok(left)
    }

    pub(super) fn lower_binary_operator(&mut self, node: &CstNode<'_>) -> TppResult<BinaryOperator> {
        use BinaryOperator as BinOp;

        let Some(kind) = node.operator_kind() else {
            return Err(self.generate_unexpected_err(node));
        };

        match kind {
            TokenKind::Mais => Ok(BinOp::Sum),
            TokenKind::Menos => Ok(BinOp::Sub),
            TokenKind::Vezes => Ok(BinOp::Mult),
            TokenKind::Divide => Ok(BinOp::Div),
            TokenKind::E => Ok(BinOp::And),
            TokenKind::Ou => Ok(BinOp::Or),
            TokenKind::Menor => Ok(BinOp::LessThan),
            TokenKind::Maior => Ok(BinOp::GreaterThan),
            TokenKind::MenorIgual => Ok(BinOp::LessOrEq),
            TokenKind::MaiorIgual => Ok(BinOp::GreaterOrEq),
            TokenKind::Igual => Ok(BinOp::EqualTo),
            TokenKind::Diferente => Ok(BinOp::NotEqualTo),
            _ => Err(self.generate_unexpected_err(node)),
        }
    }

    /// Lowers unary expressions.
    ///
    /// ## Example
    /// `factor`, `- factor`, and `! factor` subtrees are all lowered to [`Expr::Unary`].
    ///
    /// ### Note
    /// `+ factor` nodes are tree-shaken to `factor`.
    pub(super) fn lower_unary(&mut self, node: &CstNode<'_>) -> TppResult<Expr> {
        match node.children() {
            [operand] => self.lower_expr(operand),
            [op, operand] => {
                let operator = match op.operator_kind() {
                    Some(TokenKind::Nao) => UnaryOperator::Not,
                    Some(TokenKind::Menos) => UnaryOperator::Neg,
                    // Unary plus is the same as the operand alone, so we ignore it
                    Some(TokenKind::Mais) => return self.lower_expr(operand),
                    _ => return Err(self.generate_unexpected_err(op)),
                };

                Ok(Expr::Unary {
                    operator,
                    operand: Box::new(self.lower_expr(operand)?),
                    span: node.into(),
                })
            }
            _ => Err(self.generate_unexpected_err(node)),
        }
    }

    /// Lowers a factor as an expression.
    ///
    /// ## Returns
    /// The factor itself as an [`Expr`].
    ///
    /// If `node` has only one children, it's lowered into an [`Expr`].
    /// Otherwise, `node` is traversed towards its first [`NonTerminal::Expr`] node, which
    /// will then be lowered into an [`Expr`].
    pub(super) fn lower_factor(&mut self, node: &CstNode<'_>) -> TppResult<Expr> {
        match node.children() {
            [only] => self.lower_expr(only),
            _ => {
                let inner = node
                    .get_first_child_of_non_terminal(&NonTerminal::Expr)
                    .ok_or_else(|| self.generate_unexpected_err(node))?;
                self.lower_expr(inner)
            }
        }
    }

    /// Lowers a `node` into a number represented as a [`Expr`].
    pub(super) fn lower_number(&mut self, node: &CstNode<'_>) -> TppResult<Expr> {
        let leaf = self.get_first_child(node)?;
        let d_type = match leaf.get_token_kind() {
            Some(TokenKind::NumInteiro) => DataType::Integer,
            Some(TokenKind::NumPontoFlutuante | TokenKind::NumNotacaoCientifica) => DataType::Float,
            _ => return Err(self.generate_unexpected_err(leaf)),
        };

        Ok(Expr::Literal(d_type, node.into()))
    }

    /// A use (as a read or write operation target) of a declared variable (e.g.: `x` or `x[i][j]`).
    pub(super) fn lower_var_use(&mut self, node: &CstNode<'_>) -> TppResult<Expr> {
        let (name, _) = self.get_ident_of_node(node)?;
        let span = node.into();
        let s_id = self.resolve_or_report(&name, &span, "ERR-SEM-VAR-NOT-DECL", "var");

        let was_write_target = self.in_write_target;
        if !was_write_target {
            self.record_reference(&s_id);
        }

        self.in_write_target = false;
        let mut indexes = Vec::new();
        for child in node.children() {
            if !child.is_of_non_terminal(&NonTerminal::Expr) {
                continue;
            }

            match self.lower_expr(child) {
                Ok(expr) => indexes.push(expr),
                Err(err) => {
                    self.in_write_target = was_write_target;
                    return Err(err);
                }
            }
        }
        self.in_write_target = was_write_target;

        Ok(Expr::Variable {
            s_id,
            indexes,
            access_span: span,
        })
    }

    pub(super) fn lower_func_call(&mut self, node: &CstNode<'_>) -> TppResult<Expr> {
        let (name, _) = self.get_ident_of_node(node)?;
        let span: Span = node.into();

        let s_id = if name == "principal" && self.resolve("principal").is_none() {
            let err = self.generate_error("ERR-SEM-CALL-FUNC-MAIN-NOT-ALLOWED", Some(span.clone()));
            self.emit_error(err);
            SymbolId::new()
        } else {
            self.resolve_or_report(&name, &span, "ERR-SEM-CALL-FUNC-NOT-DECL", "func")
        };

        self.record_reference(&s_id);

        let was_write_target = self.in_write_target;
        self.in_write_target = false;
        let params = self.collect_exprs(node);
        self.in_write_target = was_write_target;

        Ok(Expr::FuncCall {
            s_id,
            params: params?,
            span,
        })
    }
}
