//! Mirrors Kysely's `IdentifierNode`.

use crate::node::OperationNode;
use crate::node::visitor::{OperationNodeVisitor, VisitControl};

#[derive(Debug, Clone, PartialEq)]
pub struct IdentifierNode {
    pub name: String,
}

impl From<IdentifierNode> for OperationNode {
    fn from(node: IdentifierNode) -> Self {
        Self::IdentifierNode(node)
    }
}

pub(crate) fn walk_identifier<V: OperationNodeVisitor + ?Sized>(
    visitor: &mut V,
    node: &IdentifierNode,
) -> VisitControl {
    match visitor.visit_identifier(node) {
        VisitControl::Break => return VisitControl::Break,
        VisitControl::SkipChildren => return VisitControl::Continue,
        VisitControl::Continue => {}
    }
    VisitControl::Continue
}
