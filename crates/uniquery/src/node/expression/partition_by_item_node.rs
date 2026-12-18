//! Mirrors Kysely's `PartitionByItemNode`.

use crate::node::SimpleReferenceExpressionNode;
use crate::node::reference::walk_simple_reference_expression;

use crate::node::OperationNode;

use crate::node::visitor::{OperationNodeVisitor, VisitControl};

#[derive(Debug, Clone, PartialEq)]
pub struct PartitionByItemNode {
    pub partition_by: SimpleReferenceExpressionNode,
}

impl From<PartitionByItemNode> for OperationNode {
    fn from(node: PartitionByItemNode) -> Self {
        Self::PartitionByItemNode(node)
    }
}

pub(crate) fn walk_partition_by_item<V: OperationNodeVisitor + ?Sized>(
    visitor: &mut V,
    node: &PartitionByItemNode,
) -> VisitControl {
    match visitor.visit_partition_by_item(node) {
        VisitControl::Break => return VisitControl::Break,
        VisitControl::SkipChildren => return VisitControl::Continue,
        VisitControl::Continue => {}
    }
    if let VisitControl::Break = walk_simple_reference_expression(visitor, &node.partition_by) {
        return VisitControl::Break;
    }
    VisitControl::Continue
}
