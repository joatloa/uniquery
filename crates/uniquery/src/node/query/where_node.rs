//! Mirrors Kysely's `WhereNode`.

use crate::node::OperationNode;
use crate::node::visitor::walk_operation_node_at;
use crate::node::visitor::{OperationNodeVisitor, VisitControl};

#[derive(Debug, Clone, PartialEq)]
pub struct WhereNode {
    pub filter: Box<OperationNode>,
}

impl From<WhereNode> for OperationNode {
    fn from(node: WhereNode) -> Self {
        Self::WhereNode(node)
    }
}

pub(crate) fn walk_where<V: OperationNodeVisitor + ?Sized>(
    visitor: &mut V,
    node: &WhereNode,
) -> VisitControl {
    match visitor.visit_where(node) {
        VisitControl::Break => return VisitControl::Break,
        VisitControl::SkipChildren => return VisitControl::Continue,
        VisitControl::Continue => {}
    }
    if let VisitControl::Break = walk_operation_node_at(visitor, node.filter.as_ref()) {
        return VisitControl::Break;
    }
    VisitControl::Continue
}
