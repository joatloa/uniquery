//! Mirrors Kysely's `SelectAllNode`.

use crate::node::OperationNode;
use crate::node::visitor::{OperationNodeVisitor, VisitControl};

#[derive(Debug, Clone, PartialEq)]
pub struct SelectAllNode;

impl From<SelectAllNode> for OperationNode {
    fn from(node: SelectAllNode) -> Self {
        Self::SelectAllNode(node)
    }
}

pub(crate) fn walk_select_all<V: OperationNodeVisitor + ?Sized>(
    visitor: &mut V,
    node: &SelectAllNode,
) -> VisitControl {
    match visitor.visit_select_all(node) {
        VisitControl::Break => return VisitControl::Break,
        VisitControl::SkipChildren => return VisitControl::Continue,
        VisitControl::Continue => {}
    }
    VisitControl::Continue
}
