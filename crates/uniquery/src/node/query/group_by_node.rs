//! Mirrors Kysely's `GroupByNode`.

use crate::node::GroupByItemNode;
use crate::node::query::walk_group_by_item;

use crate::node::OperationNode;

use crate::node::visitor::{OperationNodeVisitor, VisitControl};

#[derive(Debug, Clone, PartialEq)]
pub struct GroupByNode {
    pub items: Vec<GroupByItemNode>,
}

impl From<GroupByNode> for OperationNode {
    fn from(node: GroupByNode) -> Self {
        Self::GroupByNode(node)
    }
}

pub(crate) fn walk_group_by<V: OperationNodeVisitor + ?Sized>(
    visitor: &mut V,
    node: &GroupByNode,
) -> VisitControl {
    match visitor.visit_group_by(node) {
        VisitControl::Break => return VisitControl::Break,
        VisitControl::SkipChildren => return VisitControl::Continue,
        VisitControl::Continue => {}
    }
    for child in &node.items {
        if let VisitControl::Break = walk_group_by_item(visitor, child) {
            return VisitControl::Break;
        }
    }
    VisitControl::Continue
}
