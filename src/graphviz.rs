use anyhow::anyhow;
use log::debug;

use crate::cli::Args;
use crate::errors::TppCompilerError;
use crate::parser::{CstNode, CstNodeKind};
use crate::semantic::ast::{Block, DataType, Decl, Expr, Program, Statement};
use crate::semantic::symbols::{SymbolId, SymbolTable};
use crate::span::Span;
use std::fmt::Write as _;
use std::{fs::write, process::Command};

impl<'this> CstNode<'this> {
    pub fn to_graphviz(&self) -> String {
        let mut out = String::from("digraph CST {\n");
        out.push_str("    node [fontname=\"Helvetica\", fontsize=10];\n");
        let mut next_id = 0usize;
        self.write_dot(&mut out, &mut next_id);
        out.push_str("}\n");
        out
    }

    fn write_dot(&self, output: &mut String, next_id: &mut usize) -> usize {
        let current_id = *next_id;
        *next_id += 1;

        match self.kind() {
            CstNodeKind::NonTerminal(nt) => {
                let label = escape_dot_label(&format!("{nt:?}"));
                let _ = writeln!(
                    output,
                    "    n{current_id} [label=\"{label}\", shape=box, style=filled, fillcolor=\"#E8F0FE\"];"
                );
            }
            CstNodeKind::Terminal(token) => {
                let label = escape_dot_label(&format!("{:?}\n{}", token.kind(), token.value()));
                let _ = writeln!(
                    output,
                    "    n{current_id} [label=\"{label}\", shape=ellipse, style=filled, fillcolor=\"#E6F4EA\"];"
                );
            }
        }

        for child in self.children() {
            let child_id = child.write_dot(output, next_id);
            let _ = writeln!(output, "    n{current_id} -> n{child_id};");
        }

        current_id
    }
}

fn escape_dot_label(s: &str) -> String {
    s.replace('\\', "\\\\").replace('"', "\\\"")
}

pub fn export_cst_graphviz(args: &Args, file: &str, cst: &CstNode<'_>) -> anyhow::Result<()> {
    let dot_path = format!("{file}.cst.dot");
    let png_path = format!("{file}.cst.png");

    write(&dot_path, cst.to_graphviz())?;
    debug!("[export_cst_graphviz::{file}] Arquivo DOT gerado em {dot_path}");

    let status = Command::new("dot")
        .args(["-Tpng", &dot_path, "-o", &png_path])
        .status()
        .map_err(|_err| {
            TppCompilerError::new_parser(
                "WAR-SYN-NOT-GEN-SYNTAX-TREE",
                args.use_errors_key,
                file.to_string(),
                None,
                None,
            )
        })?;

    if !status.success() {
        return Err(anyhow!(TppCompilerError::new_parser(
            "WAR-SYN-NOT-GEN-SYNTAX-TREE",
            args.use_errors_key,
            file.to_string(),
            None,
            None,
        )));
    }

    debug!("[export_cst_graphviz::{file}] Imagem gerada em {png_path}");

    Ok(())
}

const INNER_STYLE: &str = "shape=box, style=filled, fillcolor=\"#E8F0FE\"";
const LEAF_STYLE: &str = "shape=ellipse, style=filled, fillcolor=\"#E6F4EA\"";

/// The name of a symbol, looked up in every symbol table.
fn get_symbol_name(master_vec: &[SymbolTable], id: SymbolId) -> Option<&str> {
    master_vec
        .iter()
        .find_map(|table| table.get(id.clone()))
        .map(|entry| entry.name())
}

impl Program {
    pub fn to_graphviz(&self, master_vec: &[SymbolTable], source: &str) -> String {
        let mut dot = DotWriter {
            out: String::from("digraph AST {\n"),
            next_id: 0,
            master_vec,
            source,
        };
        dot.out.push_str("    graph [ordering=out];\n");
        dot.out.push_str("    node [fontname=\"Helvetica\", fontsize=10];\n");
        dot.out.push_str("    edge [fontname=\"Helvetica\", fontsize=9];\n");

        let root = dot.inner(&["Program"]);
        for decl in &self.declarations {
            let child = dot.decl(decl);
            dot.edge(root, child, "");
        }

        dot.out.push_str("}\n");
        dot.out
    }
}

struct DotWriter<'a> {
    out: String,
    next_id: usize,
    master_vec: &'a [SymbolTable],
    source: &'a str,
}

impl DotWriter<'_> {
    fn node(&mut self, lines: &[&str], style: &str) -> usize {
        let id = self.next_id;
        self.next_id += 1;
        let label = lines
            .iter()
            .map(|line| escape_dot_label(line))
            .collect::<Vec<_>>()
            .join("\\n");
        let _ = writeln!(self.out, "    n{id} [label=\"{label}\", {style}];");
        id
    }

    /// A node that has children (drawn as a box).
    fn inner(&mut self, lines: &[&str]) -> usize {
        self.node(lines, INNER_STYLE)
    }

    /// A node without children (drawn as an ellipse).
    fn leaf(&mut self, lines: &[&str]) -> usize {
        self.node(lines, LEAF_STYLE)
    }

    fn edge(&mut self, from: usize, to: usize, role: &str) {
        if role.is_empty() {
            let _ = writeln!(self.out, "    n{from} -> n{to};");
        } else {
            let _ = writeln!(self.out, "    n{from} -> n{to} [label=\"{}\"];", escape_dot_label(role));
        }
    }

    /// The name of a symbol: taken from the symbol tables when it's registered there. Otherwise
    /// (i.e., an undeclared name that was already reported) it's read from the source code,
    /// from the identifier that begins at `span`.
    fn get_symbol(&self, id: &SymbolId, span: Option<&Span>) -> String {
        if let Some(name) = get_symbol_name(self.master_vec, id.clone()) {
            return name.to_owned();
        }

        match span
            .and_then(|span| source_from(self.source, span))
            .map(identifier_prefix)
        {
            Some(name) if !name.is_empty() => format!("{name} (não declarado)"),
            _ => format!("<?#{}>", id.get_inner()),
        }
    }

    fn exprs(&mut self, parent: usize, role: &str, exprs: &[Expr]) {
        for expr in exprs {
            let child = self.expr(expr);
            self.edge(parent, child, role);
        }
    }

    fn decl(&mut self, decl: &Decl) -> usize {
        match decl {
            Decl::Var { identifier, d_type, .. } => {
                self.leaf(&["Var", &format!("{identifier}: {}", type_name(d_type))])
            }
            Decl::VarInit {
                targets,
                targets_values,
                ..
            } => {
                let node = self.inner(&["VarInit"]);
                self.exprs(node, "alvo", targets);
                self.exprs(node, "valor", targets_values);
                node
            }
            Decl::Func {
                identifier,
                return_type,
                parameters,
                block,
                ..
            } => {
                let node = self.inner(&["Func", &format!("{identifier} -> {}", type_name(return_type))]);
                for param in parameters {
                    let name = self.get_symbol(param, None);
                    let child = self.leaf(&["Param", &name]);
                    self.edge(node, child, "param");
                }
                let body = self.block(block);
                self.edge(node, body, "corpo");
                node
            }
        }
    }

    fn block(&mut self, block: &Block) -> usize {
        let node = self.inner(&["Block", &format!("escopo #{}", block.symbol_table.into_index())]);
        for statement in &block.body {
            let child = self.statement(statement);
            self.edge(node, child, "");
        }
        node
    }

    fn statement(&mut self, statement: &Statement) -> usize {
        match statement {
            // an expression statement is drawn as the expression itself
            Statement::Expr(expr) => self.expr(expr),
            Statement::Decl(decls) => {
                let node = self.inner(&["LocalDecl"]);
                for decl in decls {
                    let child = self.decl(decl);
                    self.edge(node, child, "");
                }
                node
            }
            Statement::Attribution {
                targets,
                targets_values,
                ..
            } => {
                let node = self.inner(&["Attribution"]);
                self.exprs(node, "alvo", targets);
                self.exprs(node, "valor", targets_values);
                node
            }
            Statement::If {
                condition,
                block,
                else_stmt,
            } => {
                let node = self.inner(&["If"]);
                let cond = self.expr(condition);
                self.edge(node, cond, "cond");
                let then = self.block(block);
                self.edge(node, then, "então");
                if let Some(else_stmt) = else_stmt {
                    let else_node = self.inner(&["Else"]);
                    if let Some(condition) = &else_stmt.condition {
                        let cond = self.expr(condition);
                        self.edge(else_node, cond, "cond");
                    }
                    let body = self.block(&else_stmt.block);
                    self.edge(else_node, body, "corpo");
                    self.edge(node, else_node, "senão");
                }
                node
            }
            Statement::Loop { stop_cond, block } => {
                let node = self.inner(&["Loop"]);
                let body = self.block(block);
                self.edge(node, body, "corpo");
                let cond = self.expr(stop_cond);
                self.edge(node, cond, "até");
                node
            }
            Statement::Read(target) => {
                let node = self.inner(&["Read"]);
                let child = self.expr(target);
                self.edge(node, child, "");
                node
            }
            Statement::Write(value) => {
                let node = self.inner(&["Write"]);
                let child = self.expr(value);
                self.edge(node, child, "");
                node
            }
            Statement::Return(values, _) => {
                let node = self.inner(&["Return"]);
                self.exprs(node, "", values);
                node
            }
        }
    }

    fn expr(&mut self, expr: &Expr) -> usize {
        match expr {
            Expr::Unary { operand, operator, .. } => {
                let node = self.inner(&["Unary", &operator.to_string()]);
                let child = self.expr(operand);
                self.edge(node, child, "");
                node
            }
            Expr::Binary {
                operator,
                left_hand,
                right_hand,
                ..
            } => {
                let node = self.inner(&["Binary", &operator.to_string()]);
                let left = self.expr(left_hand);
                self.edge(node, left, "esq");
                let right = self.expr(right_hand);
                self.edge(node, right, "dir");
                node
            }
            // the AST doesn't keep the literal's value, so it's read back from the source code
            Expr::Literal(d_type, span) => {
                let value = source_from(self.source, span)
                    .map(number_prefix)
                    .filter(|value| !value.is_empty())
                    .map_or_else(|| format!("@{}:{}", span.get_line(), span.get_col()), str::to_owned);
                self.leaf(&["Literal", &format!("{value}: {}", type_name(d_type))])
            }
            Expr::Variable {
                s_id,
                indexes,
                access_span,
            } => {
                let name = self.get_symbol(s_id, Some(access_span));
                if indexes.is_empty() {
                    self.leaf(&["Variable", &name])
                } else {
                    let node = self.inner(&["Variable", &name]);
                    self.exprs(node, "índice", indexes);
                    node
                }
            }
            Expr::FuncCall { s_id, params, span } => {
                let name = self.get_symbol(s_id, Some(span));
                let node = self.inner(&["FuncCall", &name]);
                self.exprs(node, "arg", params);
                node
            }
            Expr::Tuple(elements, _) => {
                let node = self.inner(&["Tuple"]);
                self.exprs(node, "", elements);
                node
            }
            Expr::ArrayInit(elements, _) => {
                let node = self.inner(&["ArrayInit"]);
                self.exprs(node, "", elements);
                node
            }
        }
    }
}

/// The source code from where `span` begins until the end of the file.
///
/// Only the beginning of the span is used on purpose: `Span::merge` doesn't produce the real
/// length of a multi-token node, so slicing by length could cut (or overshoot) the text.
fn source_from<'s>(source: &'s str, span: &Span) -> Option<&'s str> {
    source.get(span.get_value_begin_byte_pos()..)
}

/// The identifier (`[A-Za-z0-9_]+`) at the beginning of `text`.
fn identifier_prefix(text: &str) -> &str {
    let end = text
        .char_indices()
        .find(|(_, c)| !(c.is_alphanumeric() || *c == '_'))
        .map_or(text.len(), |(index, _)| index);
    &text[..end]
}

/// The numeric literal (`10`, `1.5`, `1.5e-3`...) at the beginning of `text`.
fn number_prefix(text: &str) -> &str {
    let mut end = 0;
    let mut previous = ' ';
    for (index, c) in text.char_indices() {
        let part_of_number = c.is_ascii_digit()
            || c == '.'
            || c == 'e'
            || c == 'E'
            || ((c == '+' || c == '-') && matches!(previous, 'e' | 'E'));
        if !part_of_number {
            break;
        }
        end = index + c.len_utf8();
        previous = c;
    }
    &text[..end]
}

/// `inteiro`, `flutuante[10]`, `inteiro[2][3]`, `(inteiro, flutuante)`...
fn type_name(d_type: &DataType) -> String {
    match d_type {
        DataType::Integer => "inteiro".to_owned(),
        DataType::Float => "flutuante".to_owned(),
        DataType::Void => "vazio".to_owned(),
        DataType::Unresolved => "?".to_owned(),
        DataType::Tuple(types) => format!("({})", types.iter().map(type_name).collect::<Vec<_>>().join(", ")),
        DataType::ArrayOf(..) => {
            // `ArrayOf(ArrayOf(base, 3), 2)` is `base[2][3]`: the outermost array is the first dimension
            let mut dimensions = String::new();
            let mut current = d_type;
            while let DataType::ArrayOf(inner, length) = current {
                let _ = write!(dimensions, "[{}]", length.map(|n| n.to_string()).unwrap_or_default());
                current = inner.as_ref();
            }
            format!("{}{dimensions}", type_name(current))
        }
    }
}

pub fn export_ast_graphviz(
    args: &Args,
    file: &str,
    program: &Program,
    master_vec: &[SymbolTable],
    source: &str,
) -> anyhow::Result<()> {
    let dot_path = format!("{file}.ast.dot");
    let png_path = format!("{file}.ast.png");

    write(&dot_path, program.to_graphviz(master_vec, source))?;
    debug!("[export_ast_graphviz::{file}] Arquivo DOT gerado em {dot_path}");

    let make_error =
        || TppCompilerError::new_semantic("WAR-SEM-NOT-GEN-AST", args.use_errors_key, file.to_string(), None, None);

    let status = Command::new("dot")
        .args(["-Tpng", &dot_path, "-o", &png_path])
        .status()
        .map_err(|_err| make_error())?;

    if !status.success() {
        return Err(anyhow!(make_error()));
    }

    debug!("[export_ast_graphviz::{file}] Imagem gerada em {png_path}");

    Ok(())
}
