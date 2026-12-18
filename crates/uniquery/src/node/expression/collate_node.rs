//! Mirrors Kysely's `CollateNode`.

use crate::node::IdentifierNode;
use crate::node::identifier::walk_identifier;

use crate::node::OperationNode;

use crate::node::visitor::{OperationNodeVisitor, VisitControl};

#[derive(Debug, Clone, PartialEq)]
pub struct CollateNode {
    pub collation: IdentifierNode,
}

impl From<CollateNode> for OperationNode {
    fn from(node: CollateNode) -> Self {
        Self::CollateNode(node)
    }
}

pub(crate) fn walk_collate<V: OperationNodeVisitor + ?Sized>(
    visitor: &mut V,
    node: &CollateNode,
) -> VisitControl {
    match visitor.visit_collate(node) {
        VisitControl::Break => return VisitControl::Break,
        VisitControl::SkipChildren => return VisitControl::Continue,
        VisitControl::Continue => {}
    }
    if let VisitControl::Break = walk_identifier(visitor, &node.collation) {
        return VisitControl::Break;
    }
    VisitControl::Continue
}
