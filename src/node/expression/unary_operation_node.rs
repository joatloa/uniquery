//! Mirrors Kysely's `UnaryOperationNode`.

use crate::node::{
    OperationNode,
    visitor::{OperationNodeVisitor, OperationNodeWalk, VisitControl},
};

#[derive(Debug, Clone, PartialEq)]
pub struct UnaryOperationNode {
    pub operator: Box<OperationNode>,
    pub operand: Box<OperationNode>,
}

impl From<UnaryOperationNode> for OperationNode {
    fn from(node: UnaryOperationNode) -> Self {
        Self::UnaryOperationNode(node)
    }
}

impl OperationNodeWalk for UnaryOperationNode {
    fn walk<V: OperationNodeVisitor + ?Sized>(&self, visitor: &mut V) -> VisitControl {
        match visitor.visit_unary_operation(self) {
            VisitControl::Break => return VisitControl::Break,
            VisitControl::SkipChildren => return VisitControl::Continue,
            VisitControl::Continue => {}
        }
        if let VisitControl::Break = OperationNodeWalk::walk(self.operator.as_ref(), visitor) {
            return VisitControl::Break;
        }
        if let VisitControl::Break = OperationNodeWalk::walk(self.operand.as_ref(), visitor) {
            return VisitControl::Break;
        }
        VisitControl::Continue
    }
}
