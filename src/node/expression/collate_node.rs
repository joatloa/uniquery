//! Mirrors Kysely's `CollateNode`.

use crate::node::{
    IdentifierNode, OperationNode,
    visitor::{OperationNodeVisitor, OperationNodeWalk, VisitControl},
};

#[derive(Debug, Clone, PartialEq)]
pub struct CollateNode {
    pub collation: IdentifierNode,
}

impl From<CollateNode> for OperationNode {
    fn from(node: CollateNode) -> Self {
        Self::CollateNode(node)
    }
}

impl OperationNodeWalk for CollateNode {
    fn walk<V: OperationNodeVisitor + ?Sized>(&self, visitor: &mut V) -> VisitControl {
        match visitor.visit_collate(self) {
            VisitControl::Break => return VisitControl::Break,
            VisitControl::SkipChildren => return VisitControl::Continue,
            VisitControl::Continue => {}
        }
        if let VisitControl::Break = OperationNodeWalk::walk(&self.collation, visitor) {
            return VisitControl::Break;
        }
        VisitControl::Continue
    }
}
