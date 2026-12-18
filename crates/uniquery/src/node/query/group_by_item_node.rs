//! Mirrors Kysely's `GroupByItemNode`.

use crate::node::OperationNode;
use crate::node::visitor::walk_operation_node_at;
use crate::node::visitor::{OperationNodeVisitor, VisitControl};

#[derive(Debug, Clone, PartialEq)]
pub struct GroupByItemNode {
    pub group_by: Box<OperationNode>,
}

impl From<GroupByItemNode> for OperationNode {
    fn from(node: GroupByItemNode) -> Self {
        Self::GroupByItemNode(node)
    }
}

pub(crate) fn walk_group_by_item<V: OperationNodeVisitor + ?Sized>(
    visitor: &mut V,
    node: &GroupByItemNode,
) -> VisitControl {
    match visitor.visit_group_by_item(node) {
        VisitControl::Break => return VisitControl::Break,
        VisitControl::SkipChildren => return VisitControl::Continue,
        VisitControl::Continue => {}
    }
    if let VisitControl::Break = walk_operation_node_at(visitor, node.group_by.as_ref()) {
        return VisitControl::Break;
    }
    VisitControl::Continue
}
