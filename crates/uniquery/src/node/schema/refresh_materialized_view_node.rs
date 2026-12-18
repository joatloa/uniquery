//! Mirrors Kysely's `RefreshMaterializedViewNode`.

use crate::node::SchemableIdentifierNode;
use crate::node::identifier::walk_schemable_identifier;

use crate::node::OperationNode;

use crate::node::visitor::{OperationNodeVisitor, VisitControl};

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

pub(crate) fn walk_refresh_materialized_view<V: OperationNodeVisitor + ?Sized>(
    visitor: &mut V,
    node: &RefreshMaterializedViewNode,
) -> VisitControl {
    match visitor.visit_refresh_materialized_view(node) {
        VisitControl::Break => return VisitControl::Break,
        VisitControl::SkipChildren => return VisitControl::Continue,
        VisitControl::Continue => {}
    }
    if let VisitControl::Break = walk_schemable_identifier(visitor, &node.name) {
        return VisitControl::Break;
    }
    VisitControl::Continue
}
