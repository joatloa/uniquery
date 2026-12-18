//! Mirrors Kysely's `CreateViewNode`.

use crate::node::identifier::walk_schemable_identifier;
use crate::node::reference::walk_column;
use crate::node::schema::walk_create_view_as;
use crate::node::{ColumnNode, CreateViewAsNode, SchemableIdentifierNode};

use crate::node::OperationNode;

use crate::node::visitor::{OperationNodeVisitor, VisitControl};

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

pub(crate) fn walk_create_view<V: OperationNodeVisitor + ?Sized>(
    visitor: &mut V,
    node: &CreateViewNode,
) -> VisitControl {
    match visitor.visit_create_view(node) {
        VisitControl::Break => return VisitControl::Break,
        VisitControl::SkipChildren => return VisitControl::Continue,
        VisitControl::Continue => {}
    }
    if let VisitControl::Break = walk_schemable_identifier(visitor, &node.name) {
        return VisitControl::Break;
    }
    if let Some(children) = &node.columns {
        for child in children {
            if let VisitControl::Break = walk_column(visitor, child) {
                return VisitControl::Break;
            }
        }
    }
    if let Some(child) = &node.as_query
        && let VisitControl::Break = walk_create_view_as(visitor, child)
    {
        return VisitControl::Break;
    }
    VisitControl::Continue
}
