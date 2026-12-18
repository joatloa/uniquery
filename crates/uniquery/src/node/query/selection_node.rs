//! Mirrors Kysely's `SelectionNode`.

use crate::node::SelectionExpressionNode;
use crate::node::query::walk_selection_expression;

use crate::node::OperationNode;

use crate::node::visitor::{OperationNodeVisitor, VisitControl};

#[derive(Debug, Clone, PartialEq)]
pub struct SelectionNode {
    pub selection: SelectionExpressionNode,
}

impl From<SelectionNode> for OperationNode {
    fn from(node: SelectionNode) -> Self {
        Self::SelectionNode(node)
    }
}

pub(crate) fn walk_selection<V: OperationNodeVisitor + ?Sized>(
    visitor: &mut V,
    node: &SelectionNode,
) -> VisitControl {
    match visitor.visit_selection(node) {
        VisitControl::Break => return VisitControl::Break,
        VisitControl::SkipChildren => return VisitControl::Continue,
        VisitControl::Continue => {}
    }
    if let VisitControl::Break = walk_selection_expression(visitor, &node.selection) {
        return VisitControl::Break;
    }
    VisitControl::Continue
}
