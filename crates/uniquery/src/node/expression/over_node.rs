//! Mirrors Kysely's `OverNode`.

use crate::node::expression::walk_partition_by;
use crate::node::query::walk_order_by;
use crate::node::{OrderByNode, PartitionByNode};

use crate::node::OperationNode;

use crate::node::visitor::{OperationNodeVisitor, VisitControl};

#[derive(Debug, Clone, PartialEq)]
pub struct OverNode {
    pub order_by: Option<OrderByNode>,
    pub partition_by: Option<PartitionByNode>,
}

impl From<OverNode> for OperationNode {
    fn from(node: OverNode) -> Self {
        Self::OverNode(node)
    }
}

pub(crate) fn walk_over<V: OperationNodeVisitor + ?Sized>(
    visitor: &mut V,
    node: &OverNode,
) -> VisitControl {
    match visitor.visit_over(node) {
        VisitControl::Break => return VisitControl::Break,
        VisitControl::SkipChildren => return VisitControl::Continue,
        VisitControl::Continue => {}
    }
    if let Some(child) = &node.order_by
        && let VisitControl::Break = walk_order_by(visitor, child)
    {
        return VisitControl::Break;
    }
    if let Some(child) = &node.partition_by
        && let VisitControl::Break = walk_partition_by(visitor, child)
    {
        return VisitControl::Break;
    }
    VisitControl::Continue
}
