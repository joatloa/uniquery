//! Mirrors Kysely's `ModifyColumnNode`.

use crate::node::{
    ColumnDefinitionNode, OperationNode,
    visitor::{OperationNodeVisitor, OperationNodeWalk, VisitControl},
};

#[derive(Debug, Clone, PartialEq)]
pub struct ModifyColumnNode {
    pub column: ColumnDefinitionNode,
}

impl From<ModifyColumnNode> for OperationNode {
    fn from(node: ModifyColumnNode) -> Self {
        Self::ModifyColumnNode(node)
    }
}

impl OperationNodeWalk for ModifyColumnNode {
    fn walk<V: OperationNodeVisitor + ?Sized>(&self, visitor: &mut V) -> VisitControl {
        match visitor.visit_modify_column(self) {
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
