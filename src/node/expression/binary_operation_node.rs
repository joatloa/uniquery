//! Mirrors Kysely's `BinaryOperationNode`.

use crate::node::{
    OperationNode,
    visitor::{OperationNodeVisitor, OperationNodeWalk, VisitControl},
};

#[derive(Debug, Clone, PartialEq)]
pub struct BinaryOperationNode {
    pub left_operand: Box<OperationNode>,
    pub operator: Box<OperationNode>,
    pub right_operand: Box<OperationNode>,
}

impl From<BinaryOperationNode> for OperationNode {
    fn from(node: BinaryOperationNode) -> Self {
        Self::BinaryOperationNode(node)
    }
}

impl OperationNodeWalk for BinaryOperationNode {
    fn walk<V: OperationNodeVisitor + ?Sized>(&self, visitor: &mut V) -> VisitControl {
        match visitor.visit_binary_operation(self) {
            VisitControl::Break => return VisitControl::Break,
            VisitControl::SkipChildren => return VisitControl::Continue,
            VisitControl::Continue => {}
        }
        if let VisitControl::Break = OperationNodeWalk::walk(self.left_operand.as_ref(), visitor) {
            return VisitControl::Break;
        }
        if let VisitControl::Break = OperationNodeWalk::walk(self.operator.as_ref(), visitor) {
            return VisitControl::Break;
        }
        if let VisitControl::Break = OperationNodeWalk::walk(self.right_operand.as_ref(), visitor) {
            return VisitControl::Break;
        }
        VisitControl::Continue
    }
}
