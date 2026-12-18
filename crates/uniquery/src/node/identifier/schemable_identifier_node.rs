//! Mirrors Kysely's `SchemableIdentifierNode`.

use crate::node::IdentifierNode;
use crate::node::identifier::walk_identifier;

use crate::node::OperationNode;

use crate::node::visitor::{OperationNodeVisitor, VisitControl};

#[derive(Debug, Clone, PartialEq)]
pub struct SchemableIdentifierNode {
    pub schema: Option<IdentifierNode>,
    pub identifier: IdentifierNode,
}

impl From<SchemableIdentifierNode> for OperationNode {
    fn from(node: SchemableIdentifierNode) -> Self {
        Self::SchemableIdentifierNode(node)
    }
}

pub(crate) fn walk_schemable_identifier<V: OperationNodeVisitor + ?Sized>(
    visitor: &mut V,
    node: &SchemableIdentifierNode,
) -> VisitControl {
    match visitor.visit_schemable_identifier(node) {
        VisitControl::Break => return VisitControl::Break,
        VisitControl::SkipChildren => return VisitControl::Continue,
        VisitControl::Continue => {}
    }
    if let Some(child) = &node.schema
        && let VisitControl::Break = walk_identifier(visitor, child)
    {
        return VisitControl::Break;
    }
    if let VisitControl::Break = walk_identifier(visitor, &node.identifier) {
        return VisitControl::Break;
    }
    VisitControl::Continue
}
