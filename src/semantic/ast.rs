use std::fmt::Display;

use crate::semantic::symbols::{SymTableId, SymbolId};
use crate::span::Span;

mod declarations;
mod expressions;
mod helpers;
mod statements;
mod tree_shake;

pub(super) use tree_shake::*;

#[derive(Default, Clone, Debug)]
pub enum DataType {
    Integer,
    Float,
    Tuple(Vec<DataType>),
    /// The representation of a multidimentional type.
    ///
    /// ## Example
    /// For `integer foo[10]`, `foo`'s type would be represented as `DataType::ArrayOf(Box::new(DataType::Integer), Some(10))`.
    ///
    /// For `integer foo[]`, `foo`'s type would be represented as `DataType::ArrayOf(Box::new(DataType::Integer), None)`.
    ///
    /// For `integer foo[][]`, `foo`'s type would be represented as `DataType::ArrayOf(Box::new(DataType::ArrayOf(Box::new(DataType::Integer), None)), None)`.
    ///
    /// And so on.
    ArrayOf(Box<DataType>, Option<usize>),
    Void,
    /// An unresolved type represents a type that hasn't been explicitly defined nor inferred so far.
    ///
    /// ## Note
    /// It currently isn't supported per TPP specification, but it is means to adding type infering to the language.
    #[default]
    Unresolved,
}

#[derive(Debug, Clone)]
pub enum UnaryOperator {
    Not,
    /// Unary minus (`-x`).
    ///
    /// ## Note
    /// Unary plus is dropped during tree-shaking.
    Neg,
}

#[derive(Clone, Debug)]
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
    NotEqualTo,
}

#[derive(Debug)]
pub struct Program {
    pub(crate) declarations: Vec<Decl>,
}

#[derive(Debug)]
pub enum Decl {
    Var {
        s_id: SymbolId,
        identifier: String,
        /// The type as written in the source
        ///
        /// ## Note
        /// Arrays are represented as [`DataType::ArrayOf`]
        ///
        /// ## Example
        /// The `integer array[10]` declaration would be represented as
        /// `DataType::ArrayOf(DataType::Integer, Some(10))`.
        d_type: DataType,
        d_type_cast: Option<DataType>,
        span: Span,
        /// Expressions of length of each dimension of this variable (if it's an array) as declared
        dimensions: Vec<Expr>,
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

#[derive(Clone, Debug)]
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
        /// A vector of expressions that expands to indexes. Each expression resolves to the
        /// index of one dimension of the matrix.
        ///
        /// The `i` dimension of this variable is located at `indexes[i]` (with `i` being 1-based.)
        ///
        /// ## Example
        /// For a scalar, `indexes = vec![]`, since it has only one dimension.
        ///
        /// For the snippet `array[i][j+1]` (in TPP), this variable would be (something like)
        /// `indexes = vec![Variable(i), Binary(+, i, 1)]`.
        indexes: Vec<Expr>,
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

impl Expr {
    pub fn span(&self) -> Span {
        match self {
            Expr::Unary { span, .. }
            | Expr::Binary { span, .. }
            | Expr::Literal(_, span)
            | Expr::FuncCall { span, .. }
            | Expr::Tuple(_, span)
            | Expr::ArrayInit(_, span) => span.clone(),
            Expr::Variable { access_span, .. } => access_span.clone(),
        }
    }
}

// "ação" in the TPP grammar
#[derive(Debug)]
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
        /// The span of the snippet (from the source-code) of this attribution
        span: Span,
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
    Return(Vec<Expr>, Span),
}

#[derive(Debug)]
pub struct Block {
    pub(crate) symbol_table: SymTableId,
    pub(crate) body: Vec<Statement>,
}

#[derive(Debug)]
pub struct ElseStatement {
    pub(crate) condition: Option<Box<Expr>>,
    pub(crate) block: Block,
}

impl Display for UnaryOperator {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "{}",
            match &self {
                UnaryOperator::Not => "não",
                UnaryOperator::Neg => "-",
            }
        )
    }
}

impl Display for BinaryOperator {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "{}",
            match &self {
                BinaryOperator::Mult => "*",
                BinaryOperator::Div => "/",
                BinaryOperator::Sum => "+",
                BinaryOperator::Sub => "-",
                BinaryOperator::And => "e",
                BinaryOperator::Or => "ou",
                BinaryOperator::LessThan => "<",
                BinaryOperator::GreaterThan => ">",
                BinaryOperator::LessOrEq => "<=",
                BinaryOperator::GreaterOrEq => ">=",
                BinaryOperator::EqualTo => "=",
                BinaryOperator::NotEqualTo => "<>",
            }
        )
    }
}

impl Display for DataType {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        // we use this just to handle the output of format! or to_string, since they're
        // strings and write! requires &str... if we simply do &format, for instance,
        // it'd trigger an error since we would be dropping the value and the reference
        // would become invalid
        // hence we set it here, use a reference to it and this will be dropped as this
        // function ends
        let buffer;
        write!(
            f,
            "{}",
            match self {
                DataType::Integer => "inteiro",
                DataType::Float => "flutuante",
                DataType::Void => "vazio",
                DataType::Unresolved => "indefinido",
                DataType::ArrayOf(inner, _) => {
                    buffer = inner.to_string();
                    &buffer
                }
                DataType::Tuple(types) => {
                    let parts: Vec<String> = types.iter().map(|t| t.to_string()).collect();
                    buffer = format!("({})", parts.join(", "));
                    &buffer
                }
            }
        )
    }
}
