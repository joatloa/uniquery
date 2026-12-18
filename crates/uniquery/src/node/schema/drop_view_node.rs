//! Mirrors Kysely's `DropViewNode`.

use crate::node::SchemableIdentifierNode;
use crate::node::identifier::walk_schemable_identifier;

use crate::node::OperationNode;

use crate::node::visitor::{OperationNodeVisitor, VisitControl};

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

pub(crate) fn walk_drop_view<V: OperationNodeVisitor + ?Sized>(
    visitor: &mut V,
    node: &DropViewNode,
) -> VisitControl {
    match visitor.visit_drop_view(node) {
        VisitControl::Break => return VisitControl::Break,
        VisitControl::SkipChildren => return VisitControl::Continue,
        VisitControl::Continue => {}
    }
    if let VisitControl::Break = walk_schemable_identifier(visitor, &node.name) {
        return VisitControl::Break;
    }
    VisitControl::Continue
}
