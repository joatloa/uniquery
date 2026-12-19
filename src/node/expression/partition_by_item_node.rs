//! Mirrors Kysely's `PartitionByItemNode`.

use crate::node::{
    ColumnNode, OperationNode, ReferenceNode, SimpleReferenceExpressionNode,
    reference::walk_simple_reference_expression,
    visitor::{OperationNodeVisitor, VisitControl},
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

// -------------------- Ergonomic Conversions --------------------

impl From<ReferenceNode> for PartitionByItemNode {
    fn from(value: ReferenceNode) -> Self {
        Self {
            partition_by: SimpleReferenceExpressionNode::Reference(value),
        }
    }
}

impl From<ColumnNode> for PartitionByItemNode {
    fn from(value: ColumnNode) -> Self {
        Self {
            partition_by: SimpleReferenceExpressionNode::Column(value),
        }
    }
}

impl From<&str> for PartitionByItemNode {
    fn from(value: &str) -> Self {
        Self::from(ReferenceNode::from(value))
    }
}

impl From<String> for PartitionByItemNode {
    fn from(value: String) -> Self {
        Self::from(ReferenceNode::from(value))
    }
}
