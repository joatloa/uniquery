//! Mirrors Kysely's `MatchedNode`.

use crate::node::{
    OperationNode,
    visitor::{OperationNodeVisitor, OperationNodeWalk, VisitControl},
};

#[derive(Debug, Clone, PartialEq)]
pub struct MatchedNode {
    pub not: bool,
    pub by_source: bool,
}

impl From<MatchedNode> for OperationNode {
    fn from(node: MatchedNode) -> Self {
        Self::MatchedNode(node)
    }
}

impl OperationNodeWalk for MatchedNode {
    fn walk<V: OperationNodeVisitor + ?Sized>(&self, visitor: &mut V) -> VisitControl {
        match visitor.visit_matched(self) {
            VisitControl::Break => return VisitControl::Break,
            VisitControl::SkipChildren => return VisitControl::Continue,
            VisitControl::Continue => {}
        }
        VisitControl::Continue
    }
}
