//! Mirrors Kysely's `PartitionByNode`.

use crate::node::PartitionByItemNode;
use crate::node::expression::walk_partition_by_item;

use crate::node::OperationNode;

use crate::node::visitor::{OperationNodeVisitor, VisitControl};

#[derive(Debug, Clone, PartialEq)]
pub struct PartitionByNode {
    pub items: Vec<PartitionByItemNode>,
}

impl From<PartitionByNode> for OperationNode {
    fn from(node: PartitionByNode) -> Self {
        Self::PartitionByNode(node)
    }
}

pub(crate) fn walk_partition_by<V: OperationNodeVisitor + ?Sized>(
    visitor: &mut V,
    node: &PartitionByNode,
) -> VisitControl {
    match visitor.visit_partition_by(node) {
        VisitControl::Break => return VisitControl::Break,
        VisitControl::SkipChildren => return VisitControl::Continue,
        VisitControl::Continue => {}
    }
    for child in &node.items {
        if let VisitControl::Break = walk_partition_by_item(visitor, child) {
            return VisitControl::Break;
        }
    }
    VisitControl::Continue
}
