//! Mirrors Kysely's `AggregateFunctionNode`.

use crate::node::{
    OperationNode, OrderByNode, OverNode, WhereNode,
    expression::walk_over,
    query::{walk_order_by, walk_where},
    visitor::{OperationNodeVisitor, VisitControl, walk_operation_node_at},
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

pub(crate) fn walk_aggregate_function<V: OperationNodeVisitor + ?Sized>(
    visitor: &mut V,
    node: &AggregateFunctionNode,
) -> VisitControl {
    match visitor.visit_aggregate_function(node) {
        VisitControl::Break => return VisitControl::Break,
        VisitControl::SkipChildren => return VisitControl::Continue,
        VisitControl::Continue => {}
    }
    for child in &node.aggregated {
        if let VisitControl::Break = walk_operation_node_at(visitor, child) {
            return VisitControl::Break;
        }
    }
    if let Some(child) = &node.order_by
        && let VisitControl::Break = walk_order_by(visitor, child)
    {
        return VisitControl::Break;
    }
    if let Some(child) = &node.within_group
        && let VisitControl::Break = walk_order_by(visitor, child)
    {
        return VisitControl::Break;
    }
    if let Some(child) = &node.filter
        && let VisitControl::Break = walk_where(visitor, child)
    {
        return VisitControl::Break;
    }
    if let Some(child) = &node.over
        && let VisitControl::Break = walk_over(visitor, child)
    {
        return VisitControl::Break;
    }
    VisitControl::Continue
}
