//! Mirrors Kysely's `AddColumnNode`.

use crate::node::{
    ColumnDefinitionNode, OperationNode,
    visitor::{OperationNodeVisitor, OperationNodeWalk, VisitControl},
};

#[derive(Debug, Clone, PartialEq)]
pub struct AddColumnNode {
    pub column: ColumnDefinitionNode,
}

impl From<AddColumnNode> for OperationNode {
    fn from(node: AddColumnNode) -> Self {
        Self::AddColumnNode(node)
    }
}

impl OperationNodeWalk for AddColumnNode {
    fn walk<V: OperationNodeVisitor + ?Sized>(&self, visitor: &mut V) -> VisitControl {
        match visitor.visit_add_column(self) {
            VisitControl::Break => return VisitControl::Break,
            VisitControl::SkipChildren => return VisitControl::Continue,
            VisitControl::Continue => {}
        }
        if let VisitControl::Break = OperationNodeWalk::walk(&self.column, visitor) {
            return VisitControl::Break;
        }
        VisitControl::Continue
    }
}
