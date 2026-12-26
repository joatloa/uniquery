//! Mirrors Kysely's `OrActionNode`.

use crate::node::{
    OperationNode,
    visitor::{OperationNodeVisitor, OperationNodeWalk, VisitControl},
};

#[derive(Debug, Clone, PartialEq)]
pub struct OrActionNode {
    pub action: String,
}

impl From<OrActionNode> for OperationNode {
    fn from(node: OrActionNode) -> Self {
        Self::OrActionNode(node)
    }
}

impl OperationNodeWalk for OrActionNode {
    fn walk<V: OperationNodeVisitor + ?Sized>(&self, visitor: &mut V) -> VisitControl {
        match visitor.visit_or_action(self) {
            VisitControl::Break => return VisitControl::Break,
            VisitControl::SkipChildren => return VisitControl::Continue,
            VisitControl::Continue => {}
        }
        VisitControl::Continue
    }
}
