//! Mirrors Kysely's `OrActionNode`.

use crate::node::OperationNode;
use crate::node::visitor::{OperationNodeVisitor, VisitControl};

#[derive(Debug, Clone, PartialEq)]
pub struct OrActionNode {
    pub action: String,
}

impl From<OrActionNode> for OperationNode {
    fn from(node: OrActionNode) -> Self {
        Self::OrActionNode(node)
    }
}

pub(crate) fn walk_or_action<V: OperationNodeVisitor + ?Sized>(
    visitor: &mut V,
    node: &OrActionNode,
) -> VisitControl {
    match visitor.visit_or_action(node) {
        VisitControl::Break => return VisitControl::Break,
        VisitControl::SkipChildren => return VisitControl::Continue,
        VisitControl::Continue => {}
    }
    VisitControl::Continue
}
