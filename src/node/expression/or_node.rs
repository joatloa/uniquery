//! Mirrors Kysely's `OrNode`.

use crate::node::{
    OperationNode,
    visitor::{OperationNodeVisitor, OperationNodeWalk, VisitControl},
};

#[derive(Debug, Clone, PartialEq)]
pub struct OrNode {
    pub left: Box<OperationNode>,
    pub right: Box<OperationNode>,
}

impl From<OrNode> for OperationNode {
    fn from(node: OrNode) -> Self {
        Self::OrNode(node)
    }
}

impl OperationNodeWalk for OrNode {
    fn walk<V: OperationNodeVisitor + ?Sized>(&self, visitor: &mut V) -> VisitControl {
        match visitor.visit_or(self) {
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
