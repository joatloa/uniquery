//! Mirrors Kysely's `ColumnNode`.

use crate::node::{
    IdentifierNode, OperationNode,
    visitor::{OperationNodeVisitor, OperationNodeWalk, VisitControl},
};

#[derive(Debug, Clone, PartialEq)]
pub struct ColumnNode {
    pub column: IdentifierNode,
}

impl From<ColumnNode> for OperationNode {
    fn from(node: ColumnNode) -> Self {
        Self::ColumnNode(node)
    }
}

impl OperationNodeWalk for ColumnNode {
    fn walk<V: OperationNodeVisitor + ?Sized>(&self, visitor: &mut V) -> VisitControl {
        match visitor.visit_column(self) {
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
