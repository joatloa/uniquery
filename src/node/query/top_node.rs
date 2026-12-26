//! Mirrors Kysely's `TopNode`.

use crate::node::{
    NumericLiteral, OperationNode, TopModifier,
    visitor::{OperationNodeVisitor, OperationNodeWalk, VisitControl},
};

#[derive(Debug, Clone, PartialEq)]
pub struct TopNode {
    pub expression: NumericLiteral,
    pub modifiers: Option<TopModifier>,
}

impl From<TopNode> for OperationNode {
    fn from(node: TopNode) -> Self {
        Self::TopNode(node)
    }
}

impl OperationNodeWalk for TopNode {
    fn walk<V: OperationNodeVisitor + ?Sized>(&self, visitor: &mut V) -> VisitControl {
        match visitor.visit_top(self) {
            VisitControl::Break => return VisitControl::Break,
            VisitControl::SkipChildren => return VisitControl::Continue,
            VisitControl::Continue => {}
        }
        VisitControl::Continue
    }
}
