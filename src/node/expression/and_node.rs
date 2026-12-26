//! Mirrors Kysely's `AndNode`.

use crate::node::{
    OperationNode,
    visitor::{OperationNodeVisitor, OperationNodeWalk, VisitControl},
};

#[derive(Debug, Clone, PartialEq)]
pub struct AndNode {
    pub left: Box<OperationNode>,
    pub right: Box<OperationNode>,
}

impl From<AndNode> for OperationNode {
    fn from(node: AndNode) -> Self {
        Self::AndNode(node)
    }
}

impl OperationNodeWalk for AndNode {
    fn walk<V: OperationNodeVisitor + ?Sized>(&self, visitor: &mut V) -> VisitControl {
        match visitor.visit_and(self) {
            VisitControl::Break => return VisitControl::Break,
            VisitControl::SkipChildren => return VisitControl::Continue,
            VisitControl::Continue => {}
        }
        if let VisitControl::Break = OperationNodeWalk::walk(self.left.as_ref(), visitor) {
            return VisitControl::Break;
        }
        if let VisitControl::Break = OperationNodeWalk::walk(self.right.as_ref(), visitor) {
            return VisitControl::Break;
        }
        VisitControl::Continue
    }
}
