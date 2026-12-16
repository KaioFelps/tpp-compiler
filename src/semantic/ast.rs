use crate::cli::Args;
use crate::errors::TppResult;
use crate::parser::CstNode;
use crate::semantic::SemanticAnalyser;
use crate::semantic::symbols::{SymTableId, SymbolId};
use crate::span::Span;

#[derive(Default)]
pub enum DataType {
    Integer,
    Float,
    Tuple(Vec<DataType>),
    ArrayOf(Box<DataType>, Option<usize>),
    Void,
    #[default]
    Unresolved,
}

pub enum UnaryOperator {
    Not,
}

pub enum BinaryOperator {
    Mult,
    Div,
    Sum,
    Sub,
    And,
    Or,
    LessThan,
    GreaterThan,
    LessOrEq,
    GreaterOrEq,
    EqualTo,
}

pub struct Program {
    declarations: Vec<Decl>,
}

pub enum Decl {
    Var {
        s_id: SymbolId,
        identifier: String,
        d_type: DataType,
        d_type_cast: Option<DataType>,
        span: Span,
    },
    VarInit {
        /// The variables that are being initialized.
        ///
        /// ## Note
        /// Each target is an [`Expr::Variable`] rather than a [`SymbolId`], because it
        /// can be an indexed array initialization.
        targets: Vec<Expr>,
        targets_values: Vec<Expr>,
        span: Span,
    },
    Func {
        s_id: SymbolId,
        identifier: String,
        return_type: DataType,
        return_type_cast: Option<DataType>,
        /// The parameters of a function declaration are actually variables
        /// from the function's (scope) symbol table
        parameters: Vec<SymbolId>,
        span: Span,
        block: Block,
    },
}

pub enum Expr {
    Unary {
        operator: UnaryOperator,
        operand: Box<Expr>,
        /// The span from the source-code where this unary expression is at
        span: Span,
    },
    Binary {
        operator: BinaryOperator,
        left_hand: Box<Expr>,
        right_hand: Box<Expr>,
        /// The span from the source-code where this unary expression is at
        span: Span,
    },
    Literal(DataType, Span),
    Variable {
        s_id: SymbolId,
        /// The span from the source-code where the access to this variable occurs
        access_span: Span,
    },
    FuncCall {
        s_id: SymbolId,
        params: Vec<Expr>,
        /// The span from the source-code where this function call occurs
        span: Span,
    },
    Tuple(Vec<Expr>, Span),
    ArrayInit(Vec<Expr>, Span),
}

// "ação" in the TPP grammar
pub enum Statement {
    Expr(Expr),
    /// A local variable declaration (one entry per declared name).
    Decl(Vec<Decl>),
    Attribution {
        /// The variables that are being set.
        ///
        /// ## Note
        /// Each target is an [`Expr::Variable`] rather than a [`SymbolId`], because it
        /// can be an indexed array initialization.
        targets: Vec<Expr>,
        targets_values: Vec<Expr>,
    },
    If {
        condition: Box<Expr>,
        block: Block,
        else_stmt: Option<ElseStatement>,
    },
    Loop {
        stop_cond: Box<Expr>,
        block: Block,
    },
    // TODO: must check this symbol id belongs to a varialbe, not to a function
    // and emit an error if so
    Read(Expr),
    Write(Expr),
    Return(Vec<Expr>),
}

pub struct Block {
    symbol_table: SymTableId,
    body: Vec<Statement>,
}

pub struct ElseStatement {
    condition: Option<Box<Expr>>,
    block: Block,
}

/// Tree-shakes away intermediary [`CstNode`]s and parses the remaining tree
/// to the structured AST nodes.
///
/// # Errors
/// It emits errors unless it's irrecoverable such that it is impossible to continue parsing the AST.
pub fn tree_shake(args: &Args, analyser: &mut SemanticAnalyser, cst_root: CstNode<'_>) -> TppResult<Program> {
    if !cst_root.is_root() {
        todo!("key faltando");
        return Err(analyser.generate_error("key", None));
    }
    todo!()
}
