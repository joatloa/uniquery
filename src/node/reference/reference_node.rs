//! Mirrors Kysely's `ReferenceNode`.

use crate::node::{
    OperationNode, ReferenceColumnNode, TableNode,
    visitor::{OperationNodeVisitor, OperationNodeWalk, VisitControl},
};

#[derive(Debug, Clone, PartialEq)]
pub struct ReferenceNode {
    pub column: ReferenceColumnNode,
    pub table: Option<TableNode>,
}

impl From<ReferenceNode> for OperationNode {
    fn from(node: ReferenceNode) -> Self {
        Self::ReferenceNode(node)
    }
}

impl OperationNodeWalk for ReferenceNode {
    fn walk<V: OperationNodeVisitor + ?Sized>(&self, visitor: &mut V) -> VisitControl {
        match visitor.visit_reference(self) {
            VisitControl::Break => return VisitControl::Break,
            VisitControl::SkipChildren => return VisitControl::Continue,
            VisitControl::Continue => {}
        }
        if let VisitControl::Break = OperationNodeWalk::walk(&self.column, visitor) {
            return VisitControl::Break;
        }
        if let Some(child) = &self.table
            && let VisitControl::Break = OperationNodeWalk::walk(child, visitor)
        {
            return VisitControl::Break;
        }
        VisitControl::Continue
    }
}
