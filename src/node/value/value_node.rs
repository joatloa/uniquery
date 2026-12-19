//! Mirrors Kysely's `ValueNode`.

use crate::node::{
    OperationNode, SqlValue,
    visitor::{OperationNodeVisitor, VisitControl},
};

#[derive(Debug, Clone, PartialEq)]
pub struct ValueNode {
    pub value: SqlValue,
    pub immediate: Option<bool>,
}

impl From<ValueNode> for OperationNode {
    fn from(node: ValueNode) -> Self {
        Self::ValueNode(node)
    }
}

pub(crate) fn walk_value<V: OperationNodeVisitor + ?Sized>(
    visitor: &mut V,
    node: &ValueNode,
) -> VisitControl {
    match visitor.visit_value(node) {
        VisitControl::Break => return VisitControl::Break,
        VisitControl::SkipChildren => return VisitControl::Continue,
        VisitControl::Continue => {}
    }
    VisitControl::Continue
}

// -------------------- Ergonomic Conversions --------------------

impl From<SqlValue> for ValueNode {
    fn from(value: SqlValue) -> Self {
        Self {
            value,
            immediate: None,
        }
    }
}

impl From<&str> for ValueNode {
    fn from(value: &str) -> Self {
        Self::from(SqlValue::String(value.to_owned()))
    }
}

impl From<String> for ValueNode {
    fn from(value: String) -> Self {
        Self::from(SqlValue::String(value))
    }
}

impl From<bool> for ValueNode {
    fn from(value: bool) -> Self {
        Self::from(SqlValue::Bool(value))
    }
}

macro_rules! signed_value_conversions {
    ($($ty:ty),* $(,)?) => { $(
        impl From<$ty> for ValueNode {
            fn from(value: $ty) -> Self { Self::from(SqlValue::Int(value as i64)) }
        }
    )* };
}
signed_value_conversions!(i8, i16, i32, i64, u8, u16, u32);

impl From<usize> for ValueNode {
    fn from(value: usize) -> Self {
        Self::from(SqlValue::BigInt(value as i128))
    }
}

impl From<i128> for ValueNode {
    fn from(value: i128) -> Self {
        Self::from(SqlValue::BigInt(value))
    }
}

impl From<f32> for ValueNode {
    fn from(value: f32) -> Self {
        Self::from(SqlValue::Float(value as f64))
    }
}

impl From<f64> for ValueNode {
    fn from(value: f64) -> Self {
        Self::from(SqlValue::Float(value))
    }
}

impl From<Vec<u8>> for ValueNode {
    fn from(value: Vec<u8>) -> Self {
        Self::from(SqlValue::Bytes(value))
    }
}
impl<T> From<Option<T>> for ValueNode
where
    T: Into<ValueNode>,
{
    fn from(value: Option<T>) -> Self {
        value
            .map(Into::into)
            .unwrap_or_else(|| Self::from(SqlValue::Null))
    }
}

impl From<u64> for ValueNode {
    fn from(value: u64) -> Self {
        Self::from(SqlValue::BigInt(value as i128))
    }
}

impl From<()> for ValueNode {
    fn from(_: ()) -> Self {
        Self::from(SqlValue::Null)
    }
}

impl From<Vec<SqlValue>> for ValueNode {
    fn from(value: Vec<SqlValue>) -> Self {
        Self::from(SqlValue::Array(value))
    }
}

impl From<&[u8]> for ValueNode {
    fn from(value: &[u8]) -> Self {
        Self::from(SqlValue::Bytes(value.to_vec()))
    }
}

/// Construct a parameterized SQL value.
pub fn val(value: impl Into<ValueNode>) -> ValueNode {
    value.into()
}
