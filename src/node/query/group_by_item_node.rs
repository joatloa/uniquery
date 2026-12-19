//! Mirrors Kysely's `GroupByItemNode`.

use crate::node::{
    OperationNode, ReferenceNode,
    visitor::{OperationNodeVisitor, VisitControl, walk_node_at},
};

#[derive(Debug, Clone, PartialEq)]
pub struct GroupByItemNode {
    pub group_by: Box<OperationNode>,
}

impl From<GroupByItemNode> for OperationNode {
    fn from(node: GroupByItemNode) -> Self {
        Self::GroupByItemNode(node)
    }
}

pub(crate) fn walk_group_by_item<V: OperationNodeVisitor + ?Sized>(
    visitor: &mut V,
    node: &GroupByItemNode,
) -> VisitControl {
    match visitor.visit_group_by_item(node) {
        VisitControl::Break => return VisitControl::Break,
        VisitControl::SkipChildren => return VisitControl::Continue,
        VisitControl::Continue => {}
    }
    if let VisitControl::Break = walk_node_at(visitor, node.group_by.as_ref()) {
        return VisitControl::Break;
    }
    VisitControl::Continue
}

// -------------------- Ergonomic Conversions --------------------

impl From<OperationNode> for GroupByItemNode {
    fn from(value: OperationNode) -> Self {
        Self {
            group_by: Box::new(value),
        }
    }
}

impl From<ReferenceNode> for GroupByItemNode {
    fn from(value: ReferenceNode) -> Self {
        let expression: OperationNode = value.into();
        Self {
            group_by: Box::new(expression),
        }
    }
}

impl From<&str> for GroupByItemNode {
    fn from(value: &str) -> Self {
        Self::from(ReferenceNode::from(value))
    }
}
