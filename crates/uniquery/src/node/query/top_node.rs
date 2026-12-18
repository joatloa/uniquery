//! Mirrors Kysely's `TopNode`.

use crate::node::{NumericLiteral, TopModifier};

use crate::node::OperationNode;

use crate::node::visitor::{OperationNodeVisitor, VisitControl};

#[derive(Debug, Clone, PartialEq)]
pub struct TopNode {
    pub expression: NumericLiteral,
    pub modifiers: Option<TopModifier>,
}

impl From<TopNode> for OperationNode {
    fn from(node: TopNode) -> Self {
        Self::TopNode(node)
    }
}

pub(crate) fn walk_top<V: OperationNodeVisitor + ?Sized>(
    visitor: &mut V,
    node: &TopNode,
) -> VisitControl {
    match visitor.visit_top(node) {
        VisitControl::Break => return VisitControl::Break,
        VisitControl::SkipChildren => return VisitControl::Continue,
        VisitControl::Continue => {}
    }
    VisitControl::Continue
}
