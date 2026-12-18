//! Mirrors Kysely's `OperatorNode`.

use crate::node::Operator;

use crate::node::OperationNode;

use crate::node::visitor::{OperationNodeVisitor, VisitControl};

#[derive(Debug, Clone, PartialEq)]
pub struct OperatorNode {
    pub operator: Operator,
}

impl From<OperatorNode> for OperationNode {
    fn from(node: OperatorNode) -> Self {
        Self::OperatorNode(node)
    }
}

pub(crate) fn walk_operator<V: OperationNodeVisitor + ?Sized>(
    visitor: &mut V,
    node: &OperatorNode,
) -> VisitControl {
    match visitor.visit_operator(node) {
        VisitControl::Break => return VisitControl::Break,
        VisitControl::SkipChildren => return VisitControl::Continue,
        VisitControl::Continue => {}
    }
    VisitControl::Continue
}
