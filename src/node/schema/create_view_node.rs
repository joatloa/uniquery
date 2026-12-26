//! Mirrors Kysely's `CreateViewNode`.

use crate::node::{
    ColumnNode, CreateViewAsNode, OperationNode, SchemableIdentifierNode,
    visitor::{OperationNodeVisitor, OperationNodeWalk, VisitControl},
};

#[derive(Debug, Clone, PartialEq)]
pub struct CreateViewNode {
    pub name: SchemableIdentifierNode,
    pub temporary: Option<bool>,
    pub materialized: Option<bool>,
    pub or_replace: Option<bool>,
    pub if_not_exists: Option<bool>,
    pub columns: Option<Vec<ColumnNode>>,
    pub as_query: Option<CreateViewAsNode>,
}

impl From<CreateViewNode> for OperationNode {
    fn from(node: CreateViewNode) -> Self {
        Self::CreateViewNode(node)
    }
}

impl OperationNodeWalk for CreateViewNode {
    fn walk<V: OperationNodeVisitor + ?Sized>(&self, visitor: &mut V) -> VisitControl {
        match visitor.visit_create_view(self) {
            VisitControl::Break => return VisitControl::Break,
            VisitControl::SkipChildren => return VisitControl::Continue,
            VisitControl::Continue => {}
        }
        if let VisitControl::Break = OperationNodeWalk::walk(&self.name, visitor) {
            return VisitControl::Break;
        }
        if let Some(children) = &self.columns {
            for child in children {
                if let VisitControl::Break = OperationNodeWalk::walk(child, visitor) {
                    return VisitControl::Break;
                }
            }
        }
        if let Some(child) = &self.as_query
            && let VisitControl::Break = OperationNodeWalk::walk(child, visitor)
        {
            return VisitControl::Break;
        }
        VisitControl::Continue
    }
}
