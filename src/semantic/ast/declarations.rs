use crate::{
    errors::TppResult,
    parser::{CstNode, CstNodeKind, grammar::NonTerminal},
    semantic::{
        SemanticAnalyser,
        ast::{Block, DataType, Decl, Expr, Statement},
        symbols::SymbolId,
    },
    span::Span,
    token::{CanBeOfKind, TokenKind},
};

impl<'this> SemanticAnalyser<'this> {
    pub(super) fn lower_declaration(&mut self, node: &CstNode<'_>) -> TppResult<Vec<Decl>> {
        let inner = self.get_first_child(node)?;
        match inner.non_terminal() {
            Some(NonTerminal::VarDeclaration) => self.lower_var_declaration(inner),
            Some(NonTerminal::VarInitialization) => Ok(vec![self.lower_var_initialization(inner)?]),
            Some(NonTerminal::FuncDeclaration) => Ok(vec![self.lower_func_declaration(inner)?]),
            _ => Err(self.generate_unexpected_err(inner)),
        }
    }

    fn lower_type(&mut self, node: &CstNode<'_>) -> TppResult<DataType> {
        let leaf = self.get_first_child(node)?;
        match leaf.get_token_kind() {
            Some(TokenKind::Inteiro) => Ok(DataType::Integer),
            Some(TokenKind::Flutuante) => Ok(DataType::Float),
            _ => Err(self.generate_unexpected_err(leaf)),
        }
    }

    /// Lowers a concrete syntax subtree of var declaration into a vector of declarations
    ///
    /// ## Example
    /// `tipo : a, b[10], c` is parsed as a vector with one [`Decl::Var`] per declared name.
    pub(super) fn lower_var_declaration(&mut self, node: &CstNode<'_>) -> TppResult<Vec<Decl>> {
        let type_node = node
            .get_first_child_of_non_terminal(&NonTerminal::Type)
            .ok_or_else(|| self.generate_unexpected_err(node))?;

        let list = node
            .get_first_child_of_non_terminal(&NonTerminal::TargetList)
            .ok_or_else(|| self.generate_unexpected_err(node))?;

        let init_expr_list = node.get_first_child_of_non_terminal(&NonTerminal::ExprList);
        let init_chained = node.get_first_child_of_non_terminal(&NonTerminal::ChainedAttribution);
        let has_initializer = init_expr_list.is_some() || init_chained.is_some();

        let base_data_type = self.lower_type(type_node)?;

        let mut decls = Vec::new();
        let mut declared_targets = Vec::new();

        for var in list.children() {
            match var.kind() {
                CstNodeKind::Terminal(_) => continue, // commas are simply ignored
                CstNodeKind::NonTerminal(NonTerminal::Var) => (),
                CstNodeKind::NonTerminal(_) => return Err(self.generate_unexpected_err(var)),
            };

            let (name, _) = self.get_ident_of_node(var)?;
            let span: Span = var.into();

            // `v[2][3]` becomes ArrayOf(ArrayOf(base, 3), 2);
            // a non-literal (e.g. an expression) size becomes `None`.
            let mut dimension_exprs = Vec::new();
            let mut dimension_actual_sizes = Vec::new();
            for child in var.children() {
                if child.is_of_non_terminal(&NonTerminal::Expr) {
                    dimension_actual_sizes.push(try_parse_const_usize_silently(child));
                    dimension_exprs.push(self.lower_expr(child)?);
                }
            }

            // this is how we format the multiple dimensions in `DataType::ArrayOf` instances
            let d_type = dimension_actual_sizes
                .into_iter()
                .rev()
                .fold(base_data_type.clone(), |d_type, size| {
                    DataType::ArrayOf(Box::new(d_type), size)
                });

            let s_id = self.declare_variable(&name, span.clone(), &d_type, has_initializer, false);

            declared_targets.push(Expr::Variable {
                s_id: s_id.clone(),
                indexes: Vec::new(),
                access_span: span.clone(),
            });

            decls.push(Decl::Var {
                s_id,
                identifier: name,
                d_type,
                d_type_cast: None,
                span,
                dimensions: dimension_exprs,
            });
        }

        if let Some(expr_list) = init_expr_list {
            let targets_values = self.collect_exprs(expr_list)?;
            decls.push(Decl::VarInit {
                targets: declared_targets,
                targets_values,
                span: node.into(),
            });
        } else if let Some(chained) = init_chained {
            let chain_decls = self.lower_chained_attribution(chained)?;
            let targets_values = match chain_decls.last() {
                Some(Decl::VarInit { targets: inner, .. }) => inner.clone(),
                _ => return Err(self.generate_unexpected_err(chained)),
            };

            for expr in &targets_values {
                if let Expr::Variable { s_id, .. } = expr {
                    self.record_reference(s_id);
                }
            }

            decls.extend(chain_decls);
            decls.push(Decl::VarInit {
                targets: declared_targets,
                targets_values,
                span: node.into(),
            });
        }

        Ok(decls)
    }

    fn lower_chained_attribution(&mut self, node: &CstNode<'_>) -> TppResult<Vec<Decl>> {
        let list = node
            .get_first_child_of_non_terminal(&NonTerminal::TargetList)
            .ok_or_else(|| self.generate_unexpected_err(node))?;

        self.in_write_target = true;
        let targets = self.lower_target_list(list);
        self.in_write_target = false;
        let targets = targets?;

        if let Some(expr_list) = node.get_first_child_of_non_terminal(&NonTerminal::ExprList) {
            let targets_values = self.collect_exprs(expr_list)?;
            return Ok(vec![Decl::VarInit {
                targets,
                targets_values,
                span: node.into(),
            }]);
        }

        if let Some(nested) = node.get_first_child_of_non_terminal(&NonTerminal::ChainedAttribution) {
            let mut decls = self.lower_chained_attribution(nested)?;
            let targets_values = match decls.last() {
                Some(Decl::VarInit { targets: inner, .. }) => inner.clone(),
                _ => return Err(self.generate_unexpected_err(nested)),
            };

            for expr in &targets_values {
                if let Expr::Variable { s_id, .. } = expr {
                    self.record_reference(s_id);
                }
            }

            decls.push(Decl::VarInit {
                targets,
                targets_values,
                span: node.into(),
            });
            return Ok(decls);
        }

        Err(self.generate_unexpected_err(node))
    }

    /// Tree-shakes subtrees of statements such as `a, b := e1, e2` (optionally with the targets wrapped in parentheses).
    fn lower_var_initialization(&mut self, node: &CstNode<'_>) -> TppResult<Decl> {
        let list = node
            .get_first_child_of_non_terminal(&NonTerminal::TargetList)
            .ok_or_else(|| self.generate_unexpected_err(node))?;

        let values = node
            .get_first_child_of_non_terminal(&NonTerminal::ExprList)
            .ok_or_else(|| self.generate_unexpected_err(node))?;

        let targets = self.lower_target_list(list)?;
        let targets_values = self.collect_exprs(values)?;

        Ok(Decl::VarInit {
            targets,
            targets_values,
            span: node.into(),
        })
    }

    fn lower_target_list(&mut self, list: &CstNode<'_>) -> TppResult<Vec<Expr>> {
        let mut targets = Vec::new();
        for var in list.children() {
            match var.kind() {
                CstNodeKind::Terminal(_) => continue,
                CstNodeKind::NonTerminal(NonTerminal::Var) => targets.push(self.lower_var_use(var)?),
                CstNodeKind::NonTerminal(_) => return Err(self.generate_unexpected_err(var)),
            }
        }

        Ok(targets)
    }

    fn lower_func_declaration(&mut self, node: &CstNode<'_>) -> TppResult<Decl> {
        let mut return_type = DataType::Void;
        let mut header = None;

        for child in node.children() {
            match child.non_terminal() {
                Some(NonTerminal::Type) => return_type = self.lower_type(child)?,
                Some(NonTerminal::ReturnType) => return_type = self.lower_return_type(child)?,
                Some(NonTerminal::FuncHeader) => header = Some(child),
                _ => return Err(self.generate_unexpected_err(child)),
            }
        }

        let header = header.ok_or_else(|| self.generate_unexpected_err(node))?;
        let (name, _) = self.get_ident_of_node(header)?;
        let span: Span = node.into();

        // we must declare the function before checking its body and registering its symbols, so that it
        // can call itself recursively (since it's been registered at the symbol table after this point)
        let (s_id, function_scope) = self.declare_function(&name, span.clone(), &return_type);

        // we must declare this function in `scope`
        self.enter_existing_scope(function_scope);
        self.current_function = Some(s_id.clone());
        // we must exit the function scope before handling the error because otherwise
        // the analyser would be stuck in the wrong scope after recovering from this error
        let result = self.lower_func_body(header);
        self.current_function = None;
        self.exit_current_scope();
        let (parameters, body) = result?;

        Ok(Decl::Func {
            s_id,
            identifier: name,
            return_type,
            return_type_cast: None,
            parameters,
            span,
            block: Block {
                symbol_table: function_scope,
                body,
            },
        })
    }

    /// Declares the parameters and lowers the body inside the (already entered) function scope.
    ///
    /// ## Note
    /// The callee **must** enter the function scope before calling this method.
    fn lower_func_body(&mut self, header: &CstNode<'_>) -> TppResult<(Vec<SymbolId>, Vec<Statement>)> {
        let mut parameters = Vec::new();
        let mut body = None;

        for child in header.children() {
            match child.non_terminal() {
                Some(NonTerminal::Param) => {
                    let (ty, name, span) = self.lower_param(child)?;
                    parameters.push(self.declare_variable(&name, span, &ty, true, true));
                }
                Some(NonTerminal::Block) => body = Some(self.lower_block_body(child)?),
                _ => (),
            };
        }

        let body = body.ok_or_else(|| self.generate_unexpected_err(header))?;
        Ok((parameters, body))
    }

    /// Recursively collect type-nodes into a `Vec<DataType`.
    fn collect_types(&mut self, node: &CstNode<'_>, out: &mut Vec<DataType>) -> TppResult<()> {
        for child in node.children() {
            match child.non_terminal() {
                Some(NonTerminal::Type) => out.push(self.lower_type(child)?),
                Some(NonTerminal::ReturnType) => self.collect_types(child, out)?,
                _ => (),
            };
        }

        Ok(())
    }

    /// Lowers the return type of a function and parses it as a [`DataType`].
    ///
    /// ## Example
    /// `(inteiro, flutuante)` is parsed to `DataType::Tuple([Integer, Float])`.
    ///
    /// `(inteiro)` is parsed to `DataType::Integer`.
    fn lower_return_type(&mut self, node: &CstNode<'_>) -> TppResult<DataType> {
        let mut types = Vec::new();
        self.collect_types(node, &mut types)?;
        match types.len() {
            0 => Err(self.generate_unexpected_err(node)),
            1 => Ok(types.remove(0)),
            _ => Ok(DataType::Tuple(types)),
        }
    }

    /// Lowers a node that describes one of the function parameters into a tuple
    /// containing its type, name and span.
    ///
    /// ## Example
    /// `type : name` or `param[]` (possibly nested/flattened). Returns the type, name and span.
    fn lower_param(&mut self, node: &CstNode<'_>) -> TppResult<(DataType, String, Span)> {
        let mut d_type = None;
        let mut name = None;
        let mut brackets = 0_usize;

        for child in node.children() {
            match child.kind() {
                CstNodeKind::NonTerminal(NonTerminal::Type) => d_type = Some(self.lower_type(child)?),
                CstNodeKind::NonTerminal(NonTerminal::Param) => {
                    let (inner_type, inner_name, _) = self.lower_param(child)?;
                    d_type = Some(inner_type);
                    name = Some(inner_name);
                }
                CstNodeKind::Terminal(token) if token.is_of_kind(TokenKind::Ident) => name = Some(token.value().into()),
                CstNodeKind::Terminal(token) if token.is_of_kind(TokenKind::AbreColchete) => brackets += 1,
                // no need to check for closing brackets because it's been analysed by the parser and thus we
                // are guaranteed that for each opening bracket there is a closing one here (otherwise it'd have been
                // a syntax error)
                _ => {}
            }
        }

        let (Some(mut d_type), Some(name)) = (d_type, name) else {
            return Err(self.generate_unexpected_err(node));
        };

        // The representation of multidimensional array datatypes.
        // See [`DataType::ArrayOf`] documentation.
        for _ in 0..brackets {
            d_type = DataType::ArrayOf(Box::new(d_type), None);
        }

        Ok((d_type, name, node.into()))
    }
}

/// Follows a single-child chain (e.g.: `Expr -> ... -> NumInteiro`) and tries to parse it an integer literal.
/// If it is not possible to parse it as an `usize`, then returns `None` rather than returning an error.
fn try_parse_const_usize_silently(node: &CstNode<'_>) -> Option<usize> {
    let mut cur = node;
    loop {
        match cur.kind() {
            CstNodeKind::Terminal(t) => {
                return if *t.kind() == TokenKind::NumInteiro {
                    t.value().parse().ok()
                } else {
                    None
                };
            }
            CstNodeKind::NonTerminal(_) => match cur.children() {
                [only] => cur = only,
                _ => return None,
            },
        }
    }
}
