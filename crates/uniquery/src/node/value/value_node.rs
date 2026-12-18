//! Mirrors Kysely's `ValueNode`.

use crate::node::SqlValue;

use crate::node::OperationNode;

use crate::node::visitor::{OperationNodeVisitor, VisitControl};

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
