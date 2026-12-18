//! Numeric literals accepted by top nodes.

/// A numeric literal accepted by [`crate::node::TopNode`].
///
/// TypeScript's `number | bigint` is represented as `f64 | i128`.
#[derive(Debug, Clone, PartialEq)]
pub enum NumericLiteral {
    Number(f64),
    BigInt(i128),
}
