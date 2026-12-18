//! Mirrors Kysely's `ReturningNode`.

use crate::node::{
    OperationNode, SelectionNode,
    query::walk_selection,
    visitor::{OperationNodeVisitor, VisitControl},
};

#[derive(Debug, Clone, PartialEq)]
pub struct ReturningNode {
    pub selections: Vec<SelectionNode>,
}

impl From<ReturningNode> for OperationNode {
    fn from(node: ReturningNode) -> Self {
        Self::ReturningNode(node)
    }
}

pub(crate) fn walk_returning<V: OperationNodeVisitor + ?Sized>(
    visitor: &mut V,
    node: &ReturningNode,
) -> VisitControl {
    match visitor.visit_returning(node) {
        VisitControl::Break => return VisitControl::Break,
        VisitControl::SkipChildren => return VisitControl::Continue,
        VisitControl::Continue => {}
    }
    for child in &node.selections {
        if let VisitControl::Break = walk_selection(visitor, child) {
            return VisitControl::Break;
        }
    }
    VisitControl::Continue
}
