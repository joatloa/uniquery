//! Mirrors Kysely's `OrderByItemNode`.

use crate::node::{
    CollateNode, NullsOrder, OperationNode, ReferenceNode,
    expression::walk_collate,
    visitor::{OperationNodeVisitor, VisitControl, walk_node_at},
};

#[derive(Debug, Clone, PartialEq)]
pub struct OrderByItemNode {
    pub order_by: Box<OperationNode>,
    pub direction: Option<Box<OperationNode>>,
    pub nulls: Option<NullsOrder>,
    pub collation: Option<CollateNode>,
}

impl From<OrderByItemNode> for OperationNode {
    fn from(node: OrderByItemNode) -> Self {
        Self::OrderByItemNode(node)
    }
}

pub(crate) fn walk_order_by_item<V: OperationNodeVisitor + ?Sized>(
    visitor: &mut V,
    node: &OrderByItemNode,
) -> VisitControl {
    match visitor.visit_order_by_item(node) {
        VisitControl::Break => return VisitControl::Break,
        VisitControl::SkipChildren => return VisitControl::Continue,
        VisitControl::Continue => {}
    }
    if let VisitControl::Break = walk_node_at(visitor, node.order_by.as_ref()) {
        return VisitControl::Break;
    }
    if let Some(child) = &node.direction
        && let VisitControl::Break = walk_node_at(visitor, child.as_ref())
    {
        return VisitControl::Break;
    }
    if let Some(child) = &node.collation
        && let VisitControl::Break = walk_collate(visitor, child)
    {
        return VisitControl::Break;
    }
    VisitControl::Continue
}

// -------------------- Ergonomic Conversions --------------------

impl From<ReferenceNode> for OrderByItemNode {
    fn from(value: ReferenceNode) -> Self {
        Self {
            order_by: Box::new(value.into()),
            direction: None,
            nulls: None,
            collation: None,
        }
    }
}

impl From<&str> for OrderByItemNode {
    fn from(value: &str) -> Self {
        Self::from(ReferenceNode::from(value))
    }
}

impl From<String> for OrderByItemNode {
    fn from(value: String) -> Self {
        Self::from(ReferenceNode::from(value))
    }
}

impl From<&String> for OrderByItemNode {
    fn from(value: &String) -> Self {
        Self::from(value.as_str())
    }
}
