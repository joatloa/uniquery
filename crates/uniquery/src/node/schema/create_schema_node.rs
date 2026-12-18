//! Mirrors Kysely's `CreateSchemaNode`.

use crate::node::IdentifierNode;
use crate::node::identifier::walk_identifier;

use crate::node::OperationNode;

use crate::node::visitor::{OperationNodeVisitor, VisitControl};

#[derive(Debug, Clone, PartialEq)]
pub struct CreateSchemaNode {
    pub schema: IdentifierNode,
    pub if_not_exists: Option<bool>,
}

impl From<CreateSchemaNode> for OperationNode {
    fn from(node: CreateSchemaNode) -> Self {
        Self::CreateSchemaNode(node)
    }
}

pub(crate) fn walk_create_schema<V: OperationNodeVisitor + ?Sized>(
    visitor: &mut V,
    node: &CreateSchemaNode,
) -> VisitControl {
    match visitor.visit_create_schema(node) {
        VisitControl::Break => return VisitControl::Break,
        VisitControl::SkipChildren => return VisitControl::Continue,
        VisitControl::Continue => {}
    }
    if let VisitControl::Break = walk_identifier(visitor, &node.schema) {
        return VisitControl::Break;
    }
    VisitControl::Continue
}
