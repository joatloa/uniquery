//! Mirrors Kysely's `OverNode`.

use crate::node::{
    OperationNode, OrderByNode, PartitionByNode,
    visitor::{OperationNodeVisitor, OperationNodeWalk, VisitControl},
};

// -------------------- Window Frames --------------------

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

// -------------------- Over Node --------------------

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

impl OperationNodeWalk for OverNode {
    fn walk<V: OperationNodeVisitor + ?Sized>(&self, visitor: &mut V) -> VisitControl {
        match visitor.visit_over(self) {
            VisitControl::Break => return VisitControl::Break,
            VisitControl::SkipChildren => return VisitControl::Continue,
            VisitControl::Continue => {}
        }
        if let Some(child) = &self.order_by
            && let VisitControl::Break = OperationNodeWalk::walk(child, visitor)
        {
            return VisitControl::Break;
        }
        if let Some(child) = &self.partition_by
            && let VisitControl::Break = OperationNodeWalk::walk(child, visitor)
        {
            return VisitControl::Break;
        }
        VisitControl::Continue
    }
}
