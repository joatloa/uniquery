//! Mirrors Kysely's `RenameConstraintNode`.

use crate::node::{
    IdentifierNode, OperationNode,
    visitor::{OperationNodeVisitor, OperationNodeWalk, VisitControl},
};

#[derive(Debug, Clone, PartialEq)]
pub struct RenameConstraintNode {
    pub old_name: IdentifierNode,
    pub new_name: IdentifierNode,
}

impl From<RenameConstraintNode> for OperationNode {
    fn from(node: RenameConstraintNode) -> Self {
        Self::RenameConstraintNode(node)
    }
}

impl OperationNodeWalk for RenameConstraintNode {
    fn walk<V: OperationNodeVisitor + ?Sized>(&self, visitor: &mut V) -> VisitControl {
        match visitor.visit_rename_constraint(self) {
            VisitControl::Break => return VisitControl::Break,
            VisitControl::SkipChildren => return VisitControl::Continue,
            VisitControl::Continue => {}
        }
        if let VisitControl::Break = OperationNodeWalk::walk(&self.old_name, visitor) {
            return VisitControl::Break;
        }
        if let VisitControl::Break = OperationNodeWalk::walk(&self.new_name, visitor) {
            return VisitControl::Break;
        }
        VisitControl::Continue
    }
}
