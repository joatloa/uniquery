//! Mirrors Kysely's `SetOperationNode`.

use crate::node::SetOperator;

use crate::node::OperationNode;
use crate::node::visitor::walk_operation_node_at;
use crate::node::visitor::{OperationNodeVisitor, VisitControl};

#[derive(Debug, Clone, PartialEq)]
pub struct SetOperationNode {
    pub operator: SetOperator,
    pub expression: Box<OperationNode>,
    pub all: bool,
}

impl From<SetOperationNode> for OperationNode {
    fn from(node: SetOperationNode) -> Self {
        Self::SetOperationNode(node)
    }
}

pub(crate) fn walk_set_operation<V: OperationNodeVisitor + ?Sized>(
    visitor: &mut V,
    node: &SetOperationNode,
) -> VisitControl {
    match visitor.visit_set_operation(node) {
        VisitControl::Break => return VisitControl::Break,
        VisitControl::SkipChildren => return VisitControl::Continue,
        VisitControl::Continue => {}
    }
    if let VisitControl::Break = walk_operation_node_at(visitor, node.expression.as_ref()) {
        return VisitControl::Break;
    }
    VisitControl::Continue
}
