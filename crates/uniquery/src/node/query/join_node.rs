//! Mirrors Kysely's `JoinNode`.

use crate::node::query::walk_on;
use crate::node::{JoinType, OnNode};

use crate::node::OperationNode;
use crate::node::visitor::walk_operation_node_at;
use crate::node::visitor::{OperationNodeVisitor, VisitControl};

#[derive(Debug, Clone, PartialEq)]
pub struct JoinNode {
    pub join_type: JoinType,
    pub table: Box<OperationNode>,
    pub on: Option<OnNode>,
}

impl From<JoinNode> for OperationNode {
    fn from(node: JoinNode) -> Self {
        Self::JoinNode(node)
    }
}

pub(crate) fn walk_join<V: OperationNodeVisitor + ?Sized>(
    visitor: &mut V,
    node: &JoinNode,
) -> VisitControl {
    match visitor.visit_join(node) {
        VisitControl::Break => return VisitControl::Break,
        VisitControl::SkipChildren => return VisitControl::Continue,
        VisitControl::Continue => {}
    }
    if let VisitControl::Break = walk_operation_node_at(visitor, node.table.as_ref()) {
        return VisitControl::Break;
    }
    if let Some(child) = &node.on
        && let VisitControl::Break = walk_on(visitor, child)
    {
        return VisitControl::Break;
    }
    VisitControl::Continue
}
