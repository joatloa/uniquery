//! Mirrors Kysely's `OrderByNode`.

use crate::node::{
    OperationNode, OrderByItemNode,
    query::walk_order_by_item,
    visitor::{OperationNodeVisitor, VisitControl},
};

#[derive(Debug, Clone, PartialEq)]
pub struct OrderByNode {
    pub items: Vec<OrderByItemNode>,
}

impl From<OrderByNode> for OperationNode {
    fn from(node: OrderByNode) -> Self {
        Self::OrderByNode(node)
    }
}

pub(crate) fn walk_order_by<V: OperationNodeVisitor + ?Sized>(
    visitor: &mut V,
    node: &OrderByNode,
) -> VisitControl {
    match visitor.visit_order_by(node) {
        VisitControl::Break => return VisitControl::Break,
        VisitControl::SkipChildren => return VisitControl::Continue,
        VisitControl::Continue => {}
    }
    for child in &node.items {
        if let VisitControl::Break = walk_order_by_item(visitor, child) {
            return VisitControl::Break;
        }
    }
    VisitControl::Continue
}
