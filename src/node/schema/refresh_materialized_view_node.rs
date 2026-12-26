//! Mirrors Kysely's `RefreshMaterializedViewNode`.

use crate::node::{
    OperationNode, SchemableIdentifierNode,
    visitor::{OperationNodeVisitor, OperationNodeWalk, VisitControl},
};

#[derive(Debug, Clone, PartialEq)]
pub struct RefreshMaterializedViewNode {
    pub name: SchemableIdentifierNode,
    pub concurrently: Option<bool>,
    pub with_no_data: Option<bool>,
}

impl From<RefreshMaterializedViewNode> for OperationNode {
    fn from(node: RefreshMaterializedViewNode) -> Self {
        Self::RefreshMaterializedViewNode(node)
    }
}

impl OperationNodeWalk for RefreshMaterializedViewNode {
    fn walk<V: OperationNodeVisitor + ?Sized>(&self, visitor: &mut V) -> VisitControl {
        match visitor.visit_refresh_materialized_view(self) {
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
