//! Mirrors Kysely's `TableNode`.

use crate::node::{
    OperationNode, SchemableIdentifierNode,
    visitor::{OperationNodeVisitor, OperationNodeWalk, VisitControl},
};

#[derive(Debug, Clone, PartialEq)]
pub struct TableNode {
    pub table: SchemableIdentifierNode,
}

impl From<TableNode> for OperationNode {
    fn from(node: TableNode) -> Self {
        Self::TableNode(node)
    }
}

impl OperationNodeWalk for TableNode {
    fn walk<V: OperationNodeVisitor + ?Sized>(&self, visitor: &mut V) -> VisitControl {
        match visitor.visit_table(self) {
            VisitControl::Break => return VisitControl::Break,
            VisitControl::SkipChildren => return VisitControl::Continue,
            VisitControl::Continue => {}
        }
        if let VisitControl::Break = OperationNodeWalk::walk(&self.table, visitor) {
            return VisitControl::Break;
        }
        VisitControl::Continue
    }
}
