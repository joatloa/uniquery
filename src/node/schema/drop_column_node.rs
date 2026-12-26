//! Mirrors Kysely's `DropColumnNode`.

use crate::node::{
    ColumnNode, OperationNode,
    visitor::{OperationNodeVisitor, OperationNodeWalk, VisitControl},
};

#[derive(Debug, Clone, PartialEq)]
pub struct DropColumnNode {
    pub column: ColumnNode,
    pub if_exists: Option<bool>,
}

impl From<DropColumnNode> for OperationNode {
    fn from(node: DropColumnNode) -> Self {
        Self::DropColumnNode(node)
    }
}

impl OperationNodeWalk for DropColumnNode {
    fn walk<V: OperationNodeVisitor + ?Sized>(&self, visitor: &mut V) -> VisitControl {
        match visitor.visit_drop_column(self) {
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
