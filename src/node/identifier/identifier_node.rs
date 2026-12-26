//! Mirrors Kysely's `IdentifierNode`.

use crate::node::{
    OperationNode,
    visitor::{OperationNodeVisitor, OperationNodeWalk, VisitControl},
};

#[derive(Debug, Clone, PartialEq)]
pub struct IdentifierNode {
    pub name: String,
}

impl From<IdentifierNode> for OperationNode {
    fn from(node: IdentifierNode) -> Self {
        Self::IdentifierNode(node)
    }
}

impl OperationNodeWalk for IdentifierNode {
    fn walk<V: OperationNodeVisitor + ?Sized>(&self, visitor: &mut V) -> VisitControl {
        match visitor.visit_identifier(self) {
            VisitControl::Break => return VisitControl::Break,
            VisitControl::SkipChildren => return VisitControl::Continue,
            VisitControl::Continue => {}
        }
        VisitControl::Continue
    }
}
