//! Mirrors Kysely's `ForeignKeyConstraintNode`.

use crate::node::{
    ColumnNode, IdentifierNode, OnModifyForeignAction, OperationNode, ReferencesNode,
    visitor::{OperationNodeVisitor, OperationNodeWalk, VisitControl},
};

#[derive(Debug, Clone, PartialEq)]
pub struct ForeignKeyConstraintNode {
    pub columns: Vec<ColumnNode>,
    pub references: ReferencesNode,
    pub on_delete: Option<OnModifyForeignAction>,
    pub on_update: Option<OnModifyForeignAction>,
    pub name: Option<IdentifierNode>,
    pub deferrable: Option<bool>,
    pub initially_deferred: Option<bool>,
}

impl From<ForeignKeyConstraintNode> for OperationNode {
    fn from(node: ForeignKeyConstraintNode) -> Self {
        Self::ForeignKeyConstraintNode(node)
    }
}

impl OperationNodeWalk for ForeignKeyConstraintNode {
    fn walk<V: OperationNodeVisitor + ?Sized>(&self, visitor: &mut V) -> VisitControl {
        match visitor.visit_foreign_key_constraint(self) {
            VisitControl::Break => return VisitControl::Break,
            VisitControl::SkipChildren => return VisitControl::Continue,
            VisitControl::Continue => {}
        }
        for child in &self.columns {
            if let VisitControl::Break = OperationNodeWalk::walk(child, visitor) {
                return VisitControl::Break;
            }
        }
        if let VisitControl::Break = OperationNodeWalk::walk(&self.references, visitor) {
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
