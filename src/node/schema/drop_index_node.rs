//! Mirrors Kysely's `DropIndexNode`.

use crate::node::{
    OperationNode, SchemableIdentifierNode, TableNode,
    visitor::{OperationNodeVisitor, OperationNodeWalk, VisitControl},
};

#[derive(Debug, Clone, PartialEq)]
pub struct DropIndexNode {
    pub name: SchemableIdentifierNode,
    pub table: Option<TableNode>,
    pub if_exists: Option<bool>,
    pub cascade: Option<bool>,
}

impl From<DropIndexNode> for OperationNode {
    fn from(node: DropIndexNode) -> Self {
        Self::DropIndexNode(node)
    }
}

impl OperationNodeWalk for DropIndexNode {
    fn walk<V: OperationNodeVisitor + ?Sized>(&self, visitor: &mut V) -> VisitControl {
        match visitor.visit_drop_index(self) {
            VisitControl::Break => return VisitControl::Break,
            VisitControl::SkipChildren => return VisitControl::Continue,
            VisitControl::Continue => {}
        }
        if let VisitControl::Break = OperationNodeWalk::walk(&self.name, visitor) {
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
