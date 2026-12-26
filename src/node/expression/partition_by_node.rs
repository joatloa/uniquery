//! Mirrors Kysely's `PartitionByNode`.

use crate::node::{
    OperationNode, PartitionByItemNode,
    visitor::{OperationNodeVisitor, OperationNodeWalk, VisitControl},
};

#[derive(Debug, Clone, PartialEq)]
pub struct PartitionByNode {
    pub items: Vec<PartitionByItemNode>,
}

impl From<PartitionByNode> for OperationNode {
    fn from(node: PartitionByNode) -> Self {
        Self::PartitionByNode(node)
    }
}

impl OperationNodeWalk for PartitionByNode {
    fn walk<V: OperationNodeVisitor + ?Sized>(&self, visitor: &mut V) -> VisitControl {
        match visitor.visit_partition_by(self) {
            VisitControl::Break => return VisitControl::Break,
            VisitControl::SkipChildren => return VisitControl::Continue,
            VisitControl::Continue => {}
        }
        for child in &self.items {
            if let VisitControl::Break = OperationNodeWalk::walk(child, visitor) {
                return VisitControl::Break;
            }
        }
        VisitControl::Continue
    }
}
