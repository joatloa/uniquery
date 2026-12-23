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

// `SqlValue` is the canonical, backend-neutral value representation.
impl From<SqlValue> for ValueNode {
    fn from(value: SqlValue) -> Self {
        Self {
            value,
            immediate: None,
        }
    }
}
