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
    // TODO(Partner): one `match op { ... }` using the table in LANGUAGE.md.
    //   Add | Sub | Mul | Div -> both numeric; Float if either is Float
    //   Mod                   -> both Int
    //   Lt | Gt | LtEq | GtEq -> both numeric, or both Char -> Bool
    //   Eq | NotEq            -> same type, or both numeric -> Bool
    //   And | Or              -> both Bool -> Bool
    Err(format!(
        "TODO: operator '{}' on '{}' and '{}' not checked yet",
        op.symbol(),
        left,
        right
    ))
}

/// Type of `op operand`, or an error message.
pub fn unary_result(op: UnaryOp, operand: Type) -> Result<Type, String> {
    // TODO(Partner): Neg -> numeric, same type.  Not -> Bool only.
    Err(format!(
        "TODO: operator '{}' on '{}' not checked yet",
        op.symbol(),
        operand
    ))
}

/// Can a value of type `value` be stored in a variable of type `target`?
/// (Also used for passing arguments and for return values.)
pub fn can_assign(target: Type, value: Type) -> bool {
    // TODO(Partner): same type, or Int -> Float.
    let _ = (target, value);
    false
}

/// Is `(to) expr` allowed when expr has type `from`?
pub fn can_cast(from: Type, to: Type) -> bool {
    // TODO(Partner): any of int/float/char to any of int/float/char.
    // bool can only be "cast" to bool.
    let _ = (from, to);
    false
}

#[cfg(test)]
mod tests {
    use super::*;
    use BinaryOp::*;
    use Type::*;

    #[test]
    #[ignore = "remove once types.rs is implemented"]
    fn arithmetic() {
        assert_eq!(binary_result(Add, Int, Int), Ok(Int));
        assert_eq!(binary_result(Add, Int, Float), Ok(Float));
        assert_eq!(binary_result(Mod, Int, Int), Ok(Int));
        assert!(binary_result(Mod, Int, Float).is_err());
        assert!(binary_result(Add, Int, Bool).is_err());
        assert!(binary_result(Mul, Char, Int).is_err());
    }

    #[test]
    #[ignore = "remove once types.rs is implemented"]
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
    #[ignore = "remove once types.rs is implemented"]
    fn assign_and_cast() {
        assert!(can_assign(Float, Int));
        assert!(!can_assign(Int, Float));
        assert!(!can_assign(Char, Int));
        assert!(can_cast(Float, Int));
        assert!(can_cast(Char, Int));
        assert!(!can_cast(Bool, Int));
    }
}
