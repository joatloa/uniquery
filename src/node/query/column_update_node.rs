//! Mirrors Kysely's `ColumnUpdateNode`.

use crate::node::{
    OperationNode,
    visitor::{OperationNodeVisitor, OperationNodeWalk, VisitControl},
};

#[derive(Debug, Clone, PartialEq)]
pub struct ColumnUpdateNode {
    pub column: Box<OperationNode>,
    pub value: Box<OperationNode>,
}

impl OperationNodeWalk for ColumnUpdateNode {
    fn walk<V: OperationNodeVisitor + ?Sized>(&self, visitor: &mut V) -> VisitControl {
        match visitor.visit_column_update(self) {
            VisitControl::Break => return VisitControl::Break,
            VisitControl::SkipChildren => return VisitControl::Continue,
            VisitControl::Continue => {}
        }
        if let VisitControl::Break = OperationNodeWalk::walk(self.column.as_ref(), visitor) {
            return VisitControl::Break;
        }
        if let VisitControl::Break = OperationNodeWalk::walk(self.value.as_ref(), visitor) {
            return VisitControl::Break;
        }
        VisitControl::Continue
    }
}

impl From<ColumnUpdateNode> for OperationNode {
    fn from(node: ColumnUpdateNode) -> Self {
        Self::ColumnUpdateNode(node)
    }
}
