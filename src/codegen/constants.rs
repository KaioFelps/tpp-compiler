use std::collections::HashMap;

use inkwell::{types::BasicTypeEnum, values::BasicValueEnum};

use crate::semantic::{
    ast::{BinaryOperator, DataType, Expr, UnaryOperator},
    symbols::SymbolId,
};

use super::Generator;

pub(super) fn expr_has_float(expr: &Expr) -> bool {
    match expr {
        Expr::Literal(DataType::Float, _) => true,
        Expr::Unary { operand, .. } => expr_has_float(operand),
        Expr::Binary {
            left_hand, right_hand, ..
        } => expr_has_float(left_hand) || expr_has_float(right_hand),
        _ => false,
    }
}

pub(super) fn eval_const_int(expr: &Expr, source: &str, const_ints: &HashMap<SymbolId, i64>) -> Option<i64> {
    match expr {
        Expr::Literal(DataType::Integer, span) => span.slice(source).trim().parse::<i64>().ok(),
        Expr::Variable { s_id, indexes, .. } if indexes.is_empty() => const_ints.get(s_id).copied(),
        Expr::Unary { operator, operand, .. } => {
            let val = eval_const_int(operand, source, const_ints)?;
            match operator {
                UnaryOperator::Neg => val.checked_neg(),
                UnaryOperator::Not => Some(i64::from(val == 0)),
            }
        }
        Expr::Binary {
            operator,
            left_hand,
            right_hand,
            ..
        } => {
            let lhs = eval_const_int(left_hand, source, const_ints)?;
            let rhs = eval_const_int(right_hand, source, const_ints)?;
            match operator {
                BinaryOperator::Sum => lhs.checked_add(rhs),
                BinaryOperator::Sub => lhs.checked_sub(rhs),
                BinaryOperator::Mult => lhs.checked_mul(rhs),
                BinaryOperator::Div => lhs.checked_div(rhs),
                BinaryOperator::LessThan => Some(i64::from(lhs < rhs)),
                BinaryOperator::GreaterThan => Some(i64::from(lhs > rhs)),
                BinaryOperator::LessOrEq => Some(i64::from(lhs <= rhs)),
                BinaryOperator::GreaterOrEq => Some(i64::from(lhs >= rhs)),
                BinaryOperator::EqualTo => Some(i64::from(lhs == rhs)),
                BinaryOperator::NotEqualTo => Some(i64::from(lhs != rhs)),
                BinaryOperator::And => Some(i64::from(lhs != 0 && rhs != 0)),
                BinaryOperator::Or => Some(i64::from(lhs != 0 || rhs != 0)),
            }
        }
        _ => None,
    }
}

pub(super) fn eval_const_float(expr: &Expr, source: &str, const_ints: &HashMap<SymbolId, i64>) -> Option<f64> {
    match expr {
        Expr::Literal(DataType::Float, span) => span.slice(source).trim().parse::<f64>().ok(),
        Expr::Literal(DataType::Integer, span) => span.slice(source).trim().parse::<i64>().ok().map(|v| v as f64),
        Expr::Variable { s_id, indexes, .. } if indexes.is_empty() => const_ints.get(s_id).map(|&v| v as f64),
        Expr::Unary { operator, operand, .. } => {
            let val = eval_const_float(operand, source, const_ints)?;
            match operator {
                UnaryOperator::Neg => Some(-val),
                UnaryOperator::Not => Some(if val == 0.0 { 1.0 } else { 0.0 }),
            }
        }
        Expr::Binary {
            operator,
            left_hand,
            right_hand,
            ..
        } => {
            let lhs = eval_const_float(left_hand, source, const_ints)?;
            let rhs = eval_const_float(right_hand, source, const_ints)?;
            match operator {
                BinaryOperator::Sum => Some(lhs + rhs),
                BinaryOperator::Sub => Some(lhs - rhs),
                BinaryOperator::Mult => Some(lhs * rhs),
                BinaryOperator::Div => (rhs != 0.0).then(|| lhs / rhs),
                BinaryOperator::LessThan => Some(if lhs < rhs { 1.0 } else { 0.0 }),
                BinaryOperator::GreaterThan => Some(if lhs > rhs { 1.0 } else { 0.0 }),
                BinaryOperator::LessOrEq => Some(if lhs <= rhs { 1.0 } else { 0.0 }),
                BinaryOperator::GreaterOrEq => Some(if lhs >= rhs { 1.0 } else { 0.0 }),
                BinaryOperator::EqualTo => Some(if lhs == rhs { 1.0 } else { 0.0 }),
                BinaryOperator::NotEqualTo => Some(if lhs != rhs { 1.0 } else { 0.0 }),
                BinaryOperator::And => Some(if lhs != 0.0 && rhs != 0.0 { 1.0 } else { 0.0 }),
                BinaryOperator::Or => Some(if lhs != 0.0 || rhs != 0.0 { 1.0 } else { 0.0 }),
            }
        }
        _ => None,
    }
}

impl<'ctx, 'src> Generator<'ctx, 'src> {
    pub(super) fn const_expr(&self, expr: &Expr) -> Option<BasicValueEnum<'ctx>> {
        if expr_has_float(expr) {
            let value = eval_const_float(expr, self.source, &self.const_int_values)?;
            Some(self.context.f32_type().const_float(value).into())
        } else if let Some(value) = eval_const_int(expr, self.source, &self.const_int_values) {
            Some(self.context.i32_type().const_int(value as u64, true).into())
        } else {
            let value = eval_const_float(expr, self.source, &self.const_int_values)?;
            Some(self.context.f32_type().const_float(value).into())
        }
    }

    pub(super) fn const_expr_as(&self, expr: &Expr, target: BasicTypeEnum<'ctx>) -> Option<BasicValueEnum<'ctx>> {
        match target {
            BasicTypeEnum::IntType(int_ty) => {
                let value = eval_const_int(expr, self.source, &self.const_int_values)
                    .or_else(|| eval_const_float(expr, self.source, &self.const_int_values).map(|v| v as i64))?;
                Some(int_ty.const_int(value as u64, true).into())
            }
            BasicTypeEnum::FloatType(float_ty) => {
                let value = eval_const_float(expr, self.source, &self.const_int_values)?;
                Some(float_ty.const_float(value).into())
            }
            _ => self.const_expr(expr),
        }
    }
}
