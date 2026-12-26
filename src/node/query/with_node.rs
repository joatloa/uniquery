//! Mirrors Kysely's `WithNode`.

use crate::node::{
    CommonTableExpressionNode, OperationNode,
    visitor::{OperationNodeVisitor, OperationNodeWalk, VisitControl},
};

#[derive(Debug, Clone, PartialEq)]
pub struct WithNode {
    pub expressions: Vec<CommonTableExpressionNode>,
    pub recursive: Option<bool>,
}

impl From<WithNode> for OperationNode {
    fn from(node: WithNode) -> Self {
        Self::WithNode(node)
    }
}

impl OperationNodeWalk for WithNode {
    fn walk<V: OperationNodeVisitor + ?Sized>(&self, visitor: &mut V) -> VisitControl {
        match visitor.visit_with(self) {
            VisitControl::Break => return VisitControl::Break,
            VisitControl::SkipChildren => return VisitControl::Continue,
            VisitControl::Continue => {}
        }
        for child in &self.expressions {
            if let VisitControl::Break = OperationNodeWalk::walk(child, visitor) {
                return VisitControl::Break;
            }
        }
        VisitControl::Continue
    }
}
