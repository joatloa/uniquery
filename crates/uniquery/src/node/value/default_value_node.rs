//! Mirrors Kysely's `DefaultValueNode`.

use crate::node::OperationNode;
use crate::node::visitor::walk_operation_node_at;
use crate::node::visitor::{OperationNodeVisitor, VisitControl};

#[derive(Debug, Clone, PartialEq)]
pub struct DefaultValueNode {
    pub default_value: Box<OperationNode>,
}

impl From<DefaultValueNode> for OperationNode {
    fn from(node: DefaultValueNode) -> Self {
        Self::DefaultValueNode(node)
    }
}

pub(crate) fn walk_default_value<V: OperationNodeVisitor + ?Sized>(
    visitor: &mut V,
    node: &DefaultValueNode,
) -> VisitControl {
    match visitor.visit_default_value(node) {
        VisitControl::Break => return VisitControl::Break,
        VisitControl::SkipChildren => return VisitControl::Continue,
        VisitControl::Continue => {}
    }
    if let VisitControl::Break = walk_operation_node_at(visitor, node.default_value.as_ref()) {
        return VisitControl::Break;
    }
    VisitControl::Continue
}
