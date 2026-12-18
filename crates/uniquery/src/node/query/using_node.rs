//! Mirrors Kysely's `UsingNode`.

use crate::node::OperationNode;
use crate::node::visitor::walk_operation_node_at;
use crate::node::visitor::{OperationNodeVisitor, VisitControl};

#[derive(Debug, Clone, PartialEq)]
pub struct UsingNode {
    pub tables: Vec<OperationNode>,
}

impl From<UsingNode> for OperationNode {
    fn from(node: UsingNode) -> Self {
        Self::UsingNode(node)
    }
}

pub(crate) fn walk_using<V: OperationNodeVisitor + ?Sized>(
    visitor: &mut V,
    node: &UsingNode,
) -> VisitControl {
    match visitor.visit_using(node) {
        VisitControl::Break => return VisitControl::Break,
        VisitControl::SkipChildren => return VisitControl::Continue,
        VisitControl::Continue => {}
    }
    for child in &node.tables {
        if let VisitControl::Break = walk_operation_node_at(visitor, child) {
            return VisitControl::Break;
        }
    }
    VisitControl::Continue
}
