//! Mirrors Kysely's `GeneratedNode`.

use crate::node::OperationNode;
use crate::node::visitor::walk_operation_node_at;
use crate::node::visitor::{OperationNodeVisitor, VisitControl};

#[derive(Debug, Clone, PartialEq)]
pub struct GeneratedNode {
    pub by_default: Option<bool>,
    pub always: Option<bool>,
    pub identity: Option<bool>,
    pub stored: Option<bool>,
    pub expression: Option<Box<OperationNode>>,
}

impl From<GeneratedNode> for OperationNode {
    fn from(node: GeneratedNode) -> Self {
        Self::GeneratedNode(node)
    }
}

pub(crate) fn walk_generated<V: OperationNodeVisitor + ?Sized>(
    visitor: &mut V,
    node: &GeneratedNode,
) -> VisitControl {
    match visitor.visit_generated(node) {
        VisitControl::Break => return VisitControl::Break,
        VisitControl::SkipChildren => return VisitControl::Continue,
        VisitControl::Continue => {}
    }
    if let Some(child) = &node.expression
        && let VisitControl::Break = walk_operation_node_at(visitor, child.as_ref())
    {
        return VisitControl::Break;
    }
    VisitControl::Continue
}
