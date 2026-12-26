//! Mirrors Kysely's `OperatorNode`.

use crate::node::{
    OperationNode, Operator,
    visitor::{OperationNodeVisitor, OperationNodeWalk, VisitControl},
};

#[derive(Debug, Clone, PartialEq)]
pub struct OperatorNode {
    pub operator: Operator,
}

impl From<OperatorNode> for OperationNode {
    fn from(node: OperatorNode) -> Self {
        Self::OperatorNode(node)
    }
}

impl OperationNodeWalk for OperatorNode {
    fn walk<V: OperationNodeVisitor + ?Sized>(&self, visitor: &mut V) -> VisitControl {
        match visitor.visit_operator(self) {
            VisitControl::Break => return VisitControl::Break,
            VisitControl::SkipChildren => return VisitControl::Continue,
            VisitControl::Continue => {}
        }
        VisitControl::Continue
    }
}
