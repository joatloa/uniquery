//! Mirrors Kysely's `DropViewNode`.

use crate::node::{
    OperationNode, SchemableIdentifierNode,
    visitor::{OperationNodeVisitor, OperationNodeWalk, VisitControl},
};

#[derive(Debug, Clone, PartialEq)]
pub struct DropViewNode {
    pub name: SchemableIdentifierNode,
    pub if_exists: Option<bool>,
    pub materialized: Option<bool>,
    pub cascade: Option<bool>,
}

impl From<DropViewNode> for OperationNode {
    fn from(node: DropViewNode) -> Self {
        Self::DropViewNode(node)
    }
}

impl OperationNodeWalk for DropViewNode {
    fn walk<V: OperationNodeVisitor + ?Sized>(&self, visitor: &mut V) -> VisitControl {
        match visitor.visit_drop_view(self) {
            VisitControl::Break => return VisitControl::Break,
            VisitControl::SkipChildren => return VisitControl::Continue,
            VisitControl::Continue => {}
        }
        if let VisitControl::Break = OperationNodeWalk::walk(&self.name, visitor) {
            return VisitControl::Break;
        }
        VisitControl::Continue
    }
}
