//! SQL values carried by value nodes.

/// A value stored in a [`crate::node::ValueNode`] or
/// [`crate::node::PrimitiveValueListNode`].
///
/// Kysely types these fields as `unknown`. Rust needs a concrete owned type,
/// so this enum covers the primitive and structured values that can appear in
/// SQL parameters. `i128` represents JavaScript `bigint` values without losing
/// the full signed 128-bit range.
#[derive(Debug, Clone, PartialEq)]
pub enum SqlValue {
    Null,
    Bool(bool),
    Int(i64),
    Float(f64),
    BigInt(i128),
    String(String),
    Bytes(Vec<u8>),
    Array(Vec<SqlValue>),
}
