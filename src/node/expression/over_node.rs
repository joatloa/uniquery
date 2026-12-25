//! Mirrors Kysely's `OverNode`.

use crate::node::{
    OperationNode, OrderByNode, PartitionByNode,
    expression::walk_partition_by,
    query::walk_order_by,
    visitor::{OperationNodeVisitor, VisitControl},
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FrameUnits {
    Rows,
    Range,
    Groups,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FrameBound {
    UnboundedPreceding,
    Preceding(u32),
    CurrentRow,
    Following(u32),
    UnboundedFollowing,
}

/// `ROWS | RANGE | GROUPS BETWEEN start AND end`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct WindowFrame {
    pub units: FrameUnits,
    pub start: FrameBound,
    pub end: FrameBound,
}

#[derive(Debug, Clone, PartialEq)]
pub struct OverNode {
    pub frame: Option<WindowFrame>,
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
