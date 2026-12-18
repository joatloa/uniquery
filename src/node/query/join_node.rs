//! Mirrors Kysely's `JoinNode`.

use crate::node::{
    JoinType, OnNode, OperationNode,
    query::walk_on,
    visitor::{OperationNodeVisitor, VisitControl, walk_operation_node_at},
};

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
