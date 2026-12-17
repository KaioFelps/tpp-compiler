use itertools::Itertools;

use crate::{
    errors::{TppCompilerError, TppCompilerErrorsBag},
    semantic::{
        ast::{BinaryOperator, DataType, Decl, Expr, Program, UnaryOperator},
        symbols::{SymbolEntry, SymbolId, SymbolTable},
    },
    span::Span,
};

mod arrays;
mod assignments;
mod dead_code;
mod expressions;
mod functions;
mod variables;

pub struct RuleContext<'a> {
    pub errors_bag: &'a mut TppCompilerErrorsBag,
    pub source_code: &'a str,
    pub source_code_file: &'a str,
    pub force_error_key: bool,
    pub symbol_tables: &'a [SymbolTable],
}

impl<'this> RuleContext<'this> {
    pub fn emit(&mut self, key: &str, span: Option<Span>, args: &[(&'static str, String)]) {
        let mut err =
            TppCompilerError::new_semantic(key, self.force_error_key, self.source_code_file.to_string(), span, None);

        for (k, v) in args {
            err.set_extra_arg(k, v);
        }

        self.errors_bag.append_error(err);
    }

    pub fn snippet(&self, span: &Span) -> &str {
        span.slice(self.source_code)
    }

    pub fn find_symbol(&self, id: &SymbolId) -> Option<&SymbolEntry> {
        self.symbol_tables.iter().find_map(|table| table.get(id.clone()))
    }

    pub fn find_func_decl<'p>(&self, program: &'p Program, id: &SymbolId) -> Option<&'p Decl> {
        program.declarations.iter().find(|d| match d {
            Decl::Func { s_id, .. } => s_id == id,
            _ => false,
        })
    }

    pub fn infer_type(&self, expr: &Expr) -> DataType {
        match expr {
            Expr::Literal(d_type, _) => d_type.clone(),
            Expr::Unary { operand, .. } => self.infer_type(operand),
            Expr::Binary {
                operator,
                left_hand,
                right_hand,
                ..
            } => {
                let left_hand_type = self.infer_type(left_hand);
                let right_hand_type = self.infer_type(right_hand);
                match operator {
                    BinaryOperator::And
                    | BinaryOperator::Or
                    | BinaryOperator::LessThan
                    | BinaryOperator::GreaterThan
                    | BinaryOperator::LessOrEq
                    | BinaryOperator::GreaterOrEq
                    | BinaryOperator::EqualTo
                    | BinaryOperator::NotEqualTo => DataType::Integer,
                    _ => match (left_hand_type, right_hand_type) {
                        (DataType::Float, _) | (_, DataType::Float) => DataType::Float,
                        (DataType::Integer, DataType::Integer) => DataType::Integer,
                        _ => DataType::Unresolved,
                    },
                }
            }
            Expr::Variable { s_id, indexes, .. } => {
                let Some(SymbolEntry::Variable { d_type, .. }) = self.find_symbol(s_id) else {
                    return DataType::Unresolved;
                };

                strip_array_dimensions(d_type, indexes.len())
            }
            Expr::FuncCall { s_id, .. } => {
                let Some(SymbolEntry::Function { return_type, .. }) = self.find_symbol(s_id) else {
                    return DataType::Unresolved;
                };
                return_type.clone()
            }
            Expr::Tuple(elems, _) => DataType::Tuple(elems.iter().map(|e| self.infer_type(e)).collect()),
            Expr::ArrayInit(_, _) => DataType::Unresolved,
        }
    }
}

/// Extracts the real type of a [`DataType::ArrayOf`] instance with multiple levels of nesting.
pub(crate) fn strip_array_dimensions(d_type: &DataType, n: usize) -> DataType {
    let mut current_type = d_type;
    for _ in 0..n {
        if let DataType::ArrayOf(inner, _) = current_type {
            current_type = inner;
            continue;
        }

        break;
    }

    current_type.clone()
}

/// Calculate the vector of dimensions of an array or matrix.
///
/// ## Examples
/// For a matrix `m[2][3]`, it would produce a `vec![Some(2), Some(3)]`.
///
/// For a matrix `m[5][]`, it would produce a `vec![Some(5), None]`.
///
/// For an array `a[]`, it would produce a `vec![None]`.
///
/// For a scalar `foo`, it would produce `vec![]`.
///
/// And so on.
pub(crate) fn array_dims(d_type: &DataType) -> Vec<Option<usize>> {
    let mut dimensions = Vec::new();
    let mut current = d_type;

    while let DataType::ArrayOf(inner, len) = current {
        dimensions.push(len.as_ref().copied());
        current = inner;
    }

    dimensions
}

/// Unwraps an [`DataType::ArrayOf`] to extract its base type.
pub(crate) fn base_scalar_type(d_type: &DataType) -> DataType {
    let mut current: &DataType = d_type;

    while let DataType::ArrayOf(inner, _) = current {
        current = inner;
    }

    current.clone()
}

/// Tenta avaliar uma expressão constante inteira em tempo de compilação (ex: `10`, `-1`, `2 + 3`).
/// Evaluates a constant expression at compile time.
///
/// ## Example
/// If an expression is `10`, it evaluates it to `10_i64`.
///
/// If an expression is something like `2 + 3`, it evaluates it to `5_i64`, and so on.
///
/// ## Note
/// It picks `i64` because TPP only has either integers (`i64`) or floats (`f64`).
pub(crate) fn eval_const_int(expr: &Expr, source: &str) -> Option<i64> {
    match expr {
        Expr::Literal(DataType::Integer, span) => span.slice(source).trim().parse::<i64>().ok(),
        Expr::Unary {
            // if it's `UnaryOperator::Not`, it'd have to be parsed as a bool and
            // this is out of the scope of this function.
            operator: UnaryOperator::Neg,
            operand,
            ..
        } => eval_const_int(operand, source).map(|v| -v),
        Expr::Binary {
            operator,
            left_hand,
            right_hand,
            ..
        } => {
            let left_hand = eval_const_int(left_hand, source)?;
            let right_hand = eval_const_int(right_hand, source)?;
            match operator {
                BinaryOperator::Sum => Some(left_hand + right_hand),
                BinaryOperator::Sub => Some(left_hand - right_hand),
                BinaryOperator::Mult => Some(left_hand * right_hand),
                BinaryOperator::Div if right_hand != 0 => Some(left_hand / right_hand),
                _ => None,
            }
        }
        _ => None,
    }
}

pub(crate) fn is_numeric_coercion(from: &DataType, to: &DataType) -> bool {
    matches!(
        (from, to),
        (DataType::Integer, DataType::Float) | (DataType::Float, DataType::Integer)
    )
}

pub type SemanticRuleFn = fn(&mut RuleContext, &Program);

pub struct SemanticRule {
    pub name: &'static str,
    pub check: SemanticRuleFn,
}

inventory::collect!(SemanticRule);

pub fn get_semantic_rules() -> Vec<(&'static str, SemanticRuleFn)> {
    inventory::iter::<SemanticRule>
        .into_iter()
        .map(|rule| (rule.name, rule.check))
        .collect_vec()
}

#[macro_export]
macro_rules! register_semantic_rule {
    ($func:path) => {
        inventory::submit! {
            $crate::semantic::rules::SemanticRule {
                name: stringify!($func),
                check: $func,
            }
        }
    };
}
