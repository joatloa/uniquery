//! Mirrors Kysely's `ReferencesNode`.

use crate::node::{
    ColumnNode, OnModifyForeignAction, OperationNode, TableNode,
    visitor::{OperationNodeVisitor, OperationNodeWalk, VisitControl},
};

#[derive(Debug, Clone, PartialEq)]
pub struct ReferencesNode {
    pub table: TableNode,
    pub columns: Vec<ColumnNode>,
    pub on_delete: Option<OnModifyForeignAction>,
    pub on_update: Option<OnModifyForeignAction>,
}

impl From<ReferencesNode> for OperationNode {
    fn from(node: ReferencesNode) -> Self {
        Self::ReferencesNode(node)
    }
}

impl OperationNodeWalk for ReferencesNode {
    fn walk<V: OperationNodeVisitor + ?Sized>(&self, visitor: &mut V) -> VisitControl {
        match visitor.visit_references(self) {
            VisitControl::Break => return VisitControl::Break,
            VisitControl::SkipChildren => return VisitControl::Continue,
            VisitControl::Continue => {}
        }
        if let VisitControl::Break = OperationNodeWalk::walk(&self.table, visitor) {
            return VisitControl::Break;
        }
        for child in &self.columns {
            if let VisitControl::Break = OperationNodeWalk::walk(child, visitor) {
                return VisitControl::Break;
            }
        }
        VisitControl::Continue
    }
}
