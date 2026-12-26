//! Mirrors Kysely's `CheckConstraintNode`.

use crate::node::{
    IdentifierNode, OperationNode,
    visitor::{OperationNodeVisitor, OperationNodeWalk, VisitControl},
};

#[derive(Debug, Clone, PartialEq)]
pub struct CheckConstraintNode {
    pub expression: Box<OperationNode>,
    pub name: Option<IdentifierNode>,
}

impl From<CheckConstraintNode> for OperationNode {
    fn from(node: CheckConstraintNode) -> Self {
        Self::CheckConstraintNode(node)
    }
}

impl OperationNodeWalk for CheckConstraintNode {
    fn walk<V: OperationNodeVisitor + ?Sized>(&self, visitor: &mut V) -> VisitControl {
        match visitor.visit_check_constraint(self) {
            VisitControl::Break => return VisitControl::Break,
            VisitControl::SkipChildren => return VisitControl::Continue,
            VisitControl::Continue => {}
        }
        if let VisitControl::Break = OperationNodeWalk::walk(self.expression.as_ref(), visitor) {
            return VisitControl::Break;
        }
        if let Some(child) = &self.name
            && let VisitControl::Break = OperationNodeWalk::walk(child, visitor)
        {
            return VisitControl::Break;
        }
        VisitControl::Continue
    }
}
