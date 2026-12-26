//! Mirrors Kysely's `OrderByItemNode`.

use crate::node::{
    CollateNode, NullsOrder, OperationNode,
    visitor::{OperationNodeVisitor, OperationNodeWalk, VisitControl},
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

impl OperationNodeWalk for OrderByItemNode {
    fn walk<V: OperationNodeVisitor + ?Sized>(&self, visitor: &mut V) -> VisitControl {
        match visitor.visit_order_by_item(self) {
            VisitControl::Break => return VisitControl::Break,
            VisitControl::SkipChildren => return VisitControl::Continue,
            VisitControl::Continue => {}
        }
        if let VisitControl::Break = OperationNodeWalk::walk(self.order_by.as_ref(), visitor) {
            return VisitControl::Break;
        }
        if let Some(child) = &self.direction
            && let VisitControl::Break = OperationNodeWalk::walk(child.as_ref(), visitor)
        {
            return VisitControl::Break;
        }
        if let Some(child) = &self.collation
            && let VisitControl::Break = OperationNodeWalk::walk(child, visitor)
        {
            return VisitControl::Break;
        }
        VisitControl::Continue
    }
}
