//! OWNER: Partner
//!
//! The type rules from LANGUAGE.md section 4, as small pure functions.
//! No symbol table, no tree walking, no borrowing headaches: types in,
//! answer out. The semantic analyzer calls these.
//!
//! Error messages should read like:
//!   "operator '+' cannot be applied to 'int' and 'bool'"

use crate::ast::{BinaryOp, Type, UnaryOp};

pub fn is_numeric(t: Type) -> bool {
    matches!(t, Type::Int | Type::Float)
}

/// Type of `left op right`, or an error message.
pub fn binary_result(op: BinaryOp, left: Type, right: Type) -> Result<Type, String> {
    use BinaryOp::*;
    let both_numeric = is_numeric(left) && is_numeric(right);
    let both = |t: Type| left == t && right == t;

    let result = match op {
        Add | Sub | Mul | Div if both(Type::Int) => Some(Type::Int),
        Add | Sub | Mul | Div if both_numeric => Some(Type::Float),
        Mod if both(Type::Int) => Some(Type::Int),
        Lt | Gt | LtEq | GtEq if both_numeric || both(Type::Char) => Some(Type::Bool),
        Eq | NotEq if both_numeric || left == right => Some(Type::Bool),
        And | Or if both(Type::Bool) => Some(Type::Bool),
        _ => None,
    };
    result.ok_or_else(|| {
        format!(
            "operator '{}' cannot be applied to '{left}' and '{right}'",
            op.symbol()
        )
    })
}

/// Type of `op operand`, or an error message.
pub fn unary_result(op: UnaryOp, operand: Type) -> Result<Type, String> {
    let ok = match op {
        UnaryOp::Neg => is_numeric(operand),
        UnaryOp::Not => operand == Type::Bool,
    };
    if ok {
        Ok(operand)
    } else {
        Err(format!(
            "operator '{}' cannot be applied to '{operand}'",
            op.symbol()
        ))
    }
}

/// Can a value of type `value` be stored in a variable of type `target`?
/// (Also used for passing arguments and for return values.)
pub fn can_assign(target: Type, value: Type) -> bool {
    target == value || (target == Type::Float && value == Type::Int)
}

/// Is `(to) expr` allowed when expr has type `from`?
pub fn can_cast(from: Type, to: Type) -> bool {
    // int, float and char convert freely; bool only to itself.
    (from == Type::Bool) == (to == Type::Bool)
}

#[cfg(test)]
mod tests {
    use super::*;
    use BinaryOp::*;
    use Type::*;

    #[test]
    fn arithmetic() {
        assert_eq!(binary_result(Add, Int, Int), Ok(Int));
        assert_eq!(binary_result(Add, Int, Float), Ok(Float));
        assert_eq!(binary_result(Mod, Int, Int), Ok(Int));
        assert!(binary_result(Mod, Int, Float).is_err());
        assert!(binary_result(Add, Int, Bool).is_err());
        assert!(binary_result(Mul, Char, Int).is_err());
    }

    #[test]
    fn comparisons_and_logic() {
        assert_eq!(binary_result(Lt, Int, Float), Ok(Bool));
        assert_eq!(binary_result(Lt, Char, Char), Ok(Bool));
        assert_eq!(binary_result(Eq, Bool, Bool), Ok(Bool));
        assert!(binary_result(Eq, Bool, Int).is_err());
        assert_eq!(binary_result(And, Bool, Bool), Ok(Bool));
        assert!(binary_result(And, Int, Bool).is_err());
        assert_eq!(unary_result(UnaryOp::Not, Bool), Ok(Bool));
        assert!(unary_result(UnaryOp::Neg, Bool).is_err());
    }

    #[test]
    fn assign_and_cast() {
        assert!(can_assign(Float, Int));
        assert!(!can_assign(Int, Float));
        assert!(!can_assign(Char, Int));
        assert!(can_cast(Float, Int));
        assert!(can_cast(Char, Int));
        assert!(!can_cast(Bool, Int));
    }
}
