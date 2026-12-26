//! Mirrors Kysely's `OrderByNode`.

use crate::node::{
    OperationNode, OrderByItemNode,
    visitor::{OperationNodeVisitor, OperationNodeWalk, VisitControl},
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

impl OperationNodeWalk for OrderByNode {
    fn walk<V: OperationNodeVisitor + ?Sized>(&self, visitor: &mut V) -> VisitControl {
        match visitor.visit_order_by(self) {
            VisitControl::Break => return VisitControl::Break,
            VisitControl::SkipChildren => return VisitControl::Continue,
            VisitControl::Continue => {}
        }
        for child in &self.items {
            if let VisitControl::Break = OperationNodeWalk::walk(child, visitor) {
                return VisitControl::Break;
            }
        }
        VisitControl::Continue
    }
}
