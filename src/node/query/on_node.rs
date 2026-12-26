//! Mirrors Kysely's `OnNode`.

use crate::node::{
    OperationNode,
    visitor::{OperationNodeVisitor, OperationNodeWalk, VisitControl},
};

#[derive(Debug, Clone, PartialEq)]
pub struct OnNode {
    pub on: Box<OperationNode>,
}

impl From<OnNode> for OperationNode {
    fn from(node: OnNode) -> Self {
        Self::OnNode(node)
    }
}

impl OperationNodeWalk for OnNode {
    fn walk<V: OperationNodeVisitor + ?Sized>(&self, visitor: &mut V) -> VisitControl {
        match visitor.visit_on(self) {
            VisitControl::Break => return VisitControl::Break,
            VisitControl::SkipChildren => return VisitControl::Continue,
            VisitControl::Continue => {}
        }
        if let VisitControl::Break = OperationNodeWalk::walk(self.on.as_ref(), visitor) {
            return VisitControl::Break;
        }
        VisitControl::Continue
    }
}
