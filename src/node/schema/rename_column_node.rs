//! Mirrors Kysely's `RenameColumnNode`.

use crate::node::{
    ColumnNode, OperationNode,
    visitor::{OperationNodeVisitor, OperationNodeWalk, VisitControl},
};

#[derive(Debug, Clone, PartialEq)]
pub struct RenameColumnNode {
    pub column: ColumnNode,
    pub rename_to: ColumnNode,
}

impl From<RenameColumnNode> for OperationNode {
    fn from(node: RenameColumnNode) -> Self {
        Self::RenameColumnNode(node)
    }
}

impl OperationNodeWalk for RenameColumnNode {
    fn walk<V: OperationNodeVisitor + ?Sized>(&self, visitor: &mut V) -> VisitControl {
        match visitor.visit_rename_column(self) {
            VisitControl::Break => return VisitControl::Break,
            VisitControl::SkipChildren => return VisitControl::Continue,
            VisitControl::Continue => {}
        }
        if let VisitControl::Break = OperationNodeWalk::walk(&self.column, visitor) {
            return VisitControl::Break;
        }
        if let VisitControl::Break = OperationNodeWalk::walk(&self.rename_to, visitor) {
            return VisitControl::Break;
        }
        VisitControl::Continue
    }
}
