//! Mirrors Kysely's `TupleNode`.

use crate::node::OperationNode;
use crate::node::visitor::walk_operation_node_at;
use crate::node::visitor::{OperationNodeVisitor, VisitControl};

#[derive(Debug, Clone, PartialEq)]
pub struct TupleNode {
    pub values: Vec<OperationNode>,
}

impl From<TupleNode> for OperationNode {
    fn from(node: TupleNode) -> Self {
        Self::TupleNode(node)
    }
}

pub(crate) fn walk_tuple<V: OperationNodeVisitor + ?Sized>(
    visitor: &mut V,
    node: &TupleNode,
) -> VisitControl {
    match visitor.visit_tuple(node) {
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
