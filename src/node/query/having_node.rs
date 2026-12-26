//! Mirrors Kysely's `HavingNode`.

use crate::node::{
    OperationNode,
    visitor::{OperationNodeVisitor, OperationNodeWalk, VisitControl},
};

#[derive(Debug, Clone, PartialEq)]
pub struct HavingNode {
    pub having: Box<OperationNode>,
}

impl From<HavingNode> for OperationNode {
    fn from(node: HavingNode) -> Self {
        Self::HavingNode(node)
    }
}

impl OperationNodeWalk for HavingNode {
    fn walk<V: OperationNodeVisitor + ?Sized>(&self, visitor: &mut V) -> VisitControl {
        match visitor.visit_having(self) {
            VisitControl::Break => return VisitControl::Break,
            VisitControl::SkipChildren => return VisitControl::Continue,
            VisitControl::Continue => {}
        }
        if let VisitControl::Break = OperationNodeWalk::walk(self.having.as_ref(), visitor) {
            return VisitControl::Break;
        }
        VisitControl::Continue
    }
}
