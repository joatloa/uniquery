//! Mirrors Kysely's `FromNode`.

use crate::node::OperationNode;
use crate::node::visitor::walk_operation_node_at;
use crate::node::visitor::{OperationNodeVisitor, VisitControl};

#[derive(Debug, Clone, PartialEq)]
pub struct FromNode {
    pub froms: Vec<OperationNode>,
}

impl From<FromNode> for OperationNode {
    fn from(node: FromNode) -> Self {
        Self::FromNode(node)
    }
}

pub(crate) fn walk_from<V: OperationNodeVisitor + ?Sized>(
    visitor: &mut V,
    node: &FromNode,
) -> VisitControl {
    match visitor.visit_from(node) {
        VisitControl::Break => return VisitControl::Break,
        VisitControl::SkipChildren => return VisitControl::Continue,
        VisitControl::Continue => {}
    }
    for child in &node.froms {
        if let VisitControl::Break = walk_operation_node_at(visitor, child) {
            return VisitControl::Break;
        }
    }
    VisitControl::Continue
}
