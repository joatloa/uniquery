//! Mirrors Kysely's `FetchNode`.

use crate::node::{
    FetchModifier, OperationNode, ValueNode,
    visitor::{OperationNodeVisitor, OperationNodeWalk, VisitControl},
};

#[derive(Debug, Clone, PartialEq)]
pub struct FetchNode {
    pub row_count: ValueNode,
    pub modifier: FetchModifier,
}

impl From<FetchNode> for OperationNode {
    fn from(node: FetchNode) -> Self {
        Self::FetchNode(node)
    }
}

impl OperationNodeWalk for FetchNode {
    fn walk<V: OperationNodeVisitor + ?Sized>(&self, visitor: &mut V) -> VisitControl {
        match visitor.visit_fetch(self) {
            VisitControl::Break => return VisitControl::Break,
            VisitControl::SkipChildren => return VisitControl::Continue,
            VisitControl::Continue => {}
        }
        if let VisitControl::Break = OperationNodeWalk::walk(&self.row_count, visitor) {
            return VisitControl::Break;
        }
        VisitControl::Continue
    }
}
