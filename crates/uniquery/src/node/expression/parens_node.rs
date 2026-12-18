//! Mirrors Kysely's `ParensNode`.

use crate::node::OperationNode;
use crate::node::visitor::walk_operation_node_at;
use crate::node::visitor::{OperationNodeVisitor, VisitControl};

#[derive(Debug, Clone, PartialEq)]
pub struct ParensNode {
    pub node: Box<OperationNode>,
}

impl From<ParensNode> for OperationNode {
    fn from(node: ParensNode) -> Self {
        Self::ParensNode(node)
    }
}

pub(crate) fn walk_parens<V: OperationNodeVisitor + ?Sized>(
    visitor: &mut V,
    node: &ParensNode,
) -> VisitControl {
    match visitor.visit_parens(node) {
        VisitControl::Break => return VisitControl::Break,
        VisitControl::SkipChildren => return VisitControl::Continue,
        VisitControl::Continue => {}
    }
    if let VisitControl::Break = walk_operation_node_at(visitor, node.node.as_ref()) {
        return VisitControl::Break;
    }
    VisitControl::Continue
}
