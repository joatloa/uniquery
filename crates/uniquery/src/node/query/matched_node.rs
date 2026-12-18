//! Mirrors Kysely's `MatchedNode`.

use crate::node::OperationNode;
use crate::node::visitor::{OperationNodeVisitor, VisitControl};

#[derive(Debug, Clone, PartialEq)]
pub struct MatchedNode {
    pub not: bool,
    pub by_source: bool,
}

impl From<MatchedNode> for OperationNode {
    fn from(node: MatchedNode) -> Self {
        Self::MatchedNode(node)
    }
}

pub(crate) fn walk_matched<V: OperationNodeVisitor + ?Sized>(
    visitor: &mut V,
    node: &MatchedNode,
) -> VisitControl {
    match visitor.visit_matched(node) {
        VisitControl::Break => return VisitControl::Break,
        VisitControl::SkipChildren => return VisitControl::Continue,
        VisitControl::Continue => {}
    }
    VisitControl::Continue
}
