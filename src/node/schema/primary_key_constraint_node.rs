//! Mirrors Kysely's `PrimaryKeyConstraintNode`.

use crate::node::{
    ColumnNode, IdentifierNode, OperationNode,
    visitor::{OperationNodeVisitor, OperationNodeWalk, VisitControl},
};

#[derive(Debug, Clone, PartialEq)]
pub struct PrimaryKeyConstraintNode {
    pub columns: Vec<ColumnNode>,
    pub name: Option<IdentifierNode>,
    pub deferrable: Option<bool>,
    pub initially_deferred: Option<bool>,
}

impl From<PrimaryKeyConstraintNode> for OperationNode {
    fn from(node: PrimaryKeyConstraintNode) -> Self {
        Self::PrimaryKeyConstraintNode(node)
    }
}

impl OperationNodeWalk for PrimaryKeyConstraintNode {
    fn walk<V: OperationNodeVisitor + ?Sized>(&self, visitor: &mut V) -> VisitControl {
        match visitor.visit_primary_key_constraint(self) {
            VisitControl::Break => return VisitControl::Break,
            VisitControl::SkipChildren => return VisitControl::Continue,
            VisitControl::Continue => {}
        }
        for child in &self.columns {
            if let VisitControl::Break = OperationNodeWalk::walk(child, visitor) {
                return VisitControl::Break;
            }
        }
        if let Some(child) = &self.name
            && let VisitControl::Break = OperationNodeWalk::walk(child, visitor)
        {
            return VisitControl::Break;
        }
        VisitControl::Continue
    }
}
