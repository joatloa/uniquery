//! Mirrors Kysely's `DropSchemaNode`.

use crate::node::IdentifierNode;
use crate::node::identifier::walk_identifier;

use crate::node::OperationNode;

use crate::node::visitor::{OperationNodeVisitor, VisitControl};

#[derive(Debug, Clone, PartialEq)]
pub struct DropSchemaNode {
    pub schema: IdentifierNode,
    pub if_exists: Option<bool>,
    pub cascade: Option<bool>,
}

impl From<DropSchemaNode> for OperationNode {
    fn from(node: DropSchemaNode) -> Self {
        Self::DropSchemaNode(node)
    }
}

pub(crate) fn walk_drop_schema<V: OperationNodeVisitor + ?Sized>(
    visitor: &mut V,
    node: &DropSchemaNode,
) -> VisitControl {
    match visitor.visit_drop_schema(node) {
        VisitControl::Break => return VisitControl::Break,
        VisitControl::SkipChildren => return VisitControl::Continue,
        VisitControl::Continue => {}
    }
    if let VisitControl::Break = walk_identifier(visitor, &node.schema) {
        return VisitControl::Break;
    }
    VisitControl::Continue
}
