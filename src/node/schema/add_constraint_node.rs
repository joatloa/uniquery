//! Mirrors Kysely's `AddConstraintNode`.

use crate::node::{
    ConstraintNode, OperationNode,
    visitor::{OperationNodeVisitor, OperationNodeWalk, VisitControl},
};

#[derive(Debug, Clone, PartialEq)]
pub struct AddConstraintNode {
    pub constraint: ConstraintNode,
}

impl From<AddConstraintNode> for OperationNode {
    fn from(node: AddConstraintNode) -> Self {
        Self::AddConstraintNode(node)
    }
}

impl OperationNodeWalk for AddConstraintNode {
    fn walk<V: OperationNodeVisitor + ?Sized>(&self, visitor: &mut V) -> VisitControl {
        match visitor.visit_add_constraint(self) {
            VisitControl::Break => return VisitControl::Break,
            VisitControl::SkipChildren => return VisitControl::Continue,
            VisitControl::Continue => {}
        }
        if let VisitControl::Break = OperationNodeWalk::walk(&self.constraint, visitor) {
            return VisitControl::Break;
        }
        VisitControl::Continue
    }
}
