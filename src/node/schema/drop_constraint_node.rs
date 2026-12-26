//! Mirrors Kysely's `DropConstraintNode`.

use crate::node::{
    DropConstraintModifier, IdentifierNode, OperationNode,
    visitor::{OperationNodeVisitor, OperationNodeWalk, VisitControl},
};

#[derive(Debug, Clone, PartialEq)]
pub struct DropConstraintNode {
    pub constraint_name: IdentifierNode,
    pub if_exists: Option<bool>,
    pub modifier: Option<DropConstraintModifier>,
}

impl From<DropConstraintNode> for OperationNode {
    fn from(node: DropConstraintNode) -> Self {
        Self::DropConstraintNode(node)
    }
}

impl OperationNodeWalk for DropConstraintNode {
    fn walk<V: OperationNodeVisitor + ?Sized>(&self, visitor: &mut V) -> VisitControl {
        match visitor.visit_drop_constraint(self) {
            VisitControl::Break => return VisitControl::Break,
            VisitControl::SkipChildren => return VisitControl::Continue,
            VisitControl::Continue => {}
        }
        if let VisitControl::Break = OperationNodeWalk::walk(&self.constraint_name, visitor) {
            return VisitControl::Break;
        }
        VisitControl::Continue
    }
}
