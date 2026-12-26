//! Mirrors Kysely's `AggregateFunctionNode`.

use crate::node::{
    OperationNode, OrderByNode, OverNode, WhereNode,
    visitor::{OperationNodeVisitor, OperationNodeWalk, VisitControl},
};

#[derive(Debug, Clone, PartialEq)]
pub struct AggregateFunctionNode {
    pub func: String,
    pub aggregated: Vec<OperationNode>,
    pub distinct: Option<bool>,
    pub order_by: Option<OrderByNode>,
    pub within_group: Option<OrderByNode>,
    pub filter: Option<WhereNode>,
    pub over: Option<OverNode>,
}

impl From<AggregateFunctionNode> for OperationNode {
    fn from(node: AggregateFunctionNode) -> Self {
        Self::AggregateFunctionNode(node)
    }
}

impl OperationNodeWalk for AggregateFunctionNode {
    fn walk<V: OperationNodeVisitor + ?Sized>(&self, visitor: &mut V) -> VisitControl {
        match visitor.visit_aggregate_function(self) {
            VisitControl::Break => return VisitControl::Break,
            VisitControl::SkipChildren => return VisitControl::Continue,
            VisitControl::Continue => {}
        }
        for child in &self.aggregated {
            if let VisitControl::Break = OperationNodeWalk::walk(child, visitor) {
                return VisitControl::Break;
            }
        }
        if let Some(child) = &self.order_by
            && let VisitControl::Break = OperationNodeWalk::walk(child, visitor)
        {
            return VisitControl::Break;
        }
        if let Some(child) = &self.within_group
            && let VisitControl::Break = OperationNodeWalk::walk(child, visitor)
        {
            return VisitControl::Break;
        }
        if let Some(child) = &self.filter
            && let VisitControl::Break = OperationNodeWalk::walk(child, visitor)
        {
            return VisitControl::Break;
        }
        if let Some(child) = &self.over
            && let VisitControl::Break = OperationNodeWalk::walk(child, visitor)
        {
            return VisitControl::Break;
        }
        VisitControl::Continue
    }
}
