//! Mirrors Kysely's `OffsetNode`.

use crate::node::{
    OperationNode,
    visitor::{OperationNodeVisitor, OperationNodeWalk, VisitControl},
};

#[derive(Debug, Clone, PartialEq)]
pub struct OffsetNode {
    pub offset: Box<OperationNode>,
}

impl From<OffsetNode> for OperationNode {
    fn from(node: OffsetNode) -> Self {
        Self::OffsetNode(node)
    }
}

impl OperationNodeWalk for OffsetNode {
    fn walk<V: OperationNodeVisitor + ?Sized>(&self, visitor: &mut V) -> VisitControl {
        match visitor.visit_offset(self) {
            VisitControl::Break => return VisitControl::Break,
            VisitControl::SkipChildren => return VisitControl::Continue,
            VisitControl::Continue => {}
        }
        if let VisitControl::Break = OperationNodeWalk::walk(self.offset.as_ref(), visitor) {
            return VisitControl::Break;
        }
        VisitControl::Continue
    }
}
