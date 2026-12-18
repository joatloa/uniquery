//! Mirrors Kysely's `OrderByItemNode`.

use crate::node::expression::walk_collate;
use crate::node::{CollateNode, NullsOrder};

use crate::node::OperationNode;

use crate::node::visitor::walk_operation_node_at;
use crate::node::visitor::{OperationNodeVisitor, VisitControl};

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
    if let VisitControl::Break = walk_operation_node_at(visitor, node.order_by.as_ref()) {
        return VisitControl::Break;
    }
    if let Some(child) = &node.direction
        && let VisitControl::Break = walk_operation_node_at(visitor, child.as_ref())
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
