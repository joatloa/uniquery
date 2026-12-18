//! Mirrors Kysely's `ValueListNode`.

use crate::node::OperationNode;
use crate::node::visitor::walk_operation_node_at;
use crate::node::visitor::{OperationNodeVisitor, VisitControl};

#[derive(Debug, Clone, PartialEq)]
pub struct ValueListNode {
    pub values: Vec<OperationNode>,
}

impl From<ValueListNode> for OperationNode {
    fn from(node: ValueListNode) -> Self {
        Self::ValueListNode(node)
    }
}

pub(crate) fn walk_value_list<V: OperationNodeVisitor + ?Sized>(
    visitor: &mut V,
    node: &ValueListNode,
) -> VisitControl {
    match visitor.visit_value_list(node) {
        VisitControl::Break => return VisitControl::Break,
        VisitControl::SkipChildren => return VisitControl::Continue,
        VisitControl::Continue => {}
    }
    for child in &node.values {
        if let VisitControl::Break = walk_operation_node_at(visitor, child) {
            return VisitControl::Break;
        }
    }
    VisitControl::Continue
}
