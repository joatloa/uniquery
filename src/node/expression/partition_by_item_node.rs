//! Mirrors Kysely's `PartitionByItemNode`.

use crate::node::{
    OperationNode, SimpleReferenceExpressionNode,
    visitor::{OperationNodeVisitor, OperationNodeWalk, VisitControl},
};

#[derive(Debug, Clone, PartialEq)]
pub struct PartitionByItemNode {
    pub partition_by: SimpleReferenceExpressionNode,
}

impl From<PartitionByItemNode> for OperationNode {
    fn from(node: PartitionByItemNode) -> Self {
        Self::PartitionByItemNode(node)
    }
}

impl OperationNodeWalk for PartitionByItemNode {
    fn walk<V: OperationNodeVisitor + ?Sized>(&self, visitor: &mut V) -> VisitControl {
        match visitor.visit_partition_by_item(self) {
            VisitControl::Break => return VisitControl::Break,
            VisitControl::SkipChildren => return VisitControl::Continue,
            VisitControl::Continue => {}
        }
        if let VisitControl::Break = OperationNodeWalk::walk(&self.partition_by, visitor) {
            return VisitControl::Break;
        }
        VisitControl::Continue
    }
}
