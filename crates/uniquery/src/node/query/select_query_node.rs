//! Mirrors Kysely's `SelectQueryNode`.

use crate::node::query::{
    walk_explain, walk_fetch, walk_from, walk_group_by, walk_having, walk_join, walk_limit,
    walk_offset, walk_order_by, walk_select_modifier, walk_selection, walk_set_operation, walk_top,
    walk_where, walk_with,
};
use crate::node::{
    ExplainNode, FetchNode, FromNode, GroupByNode, HavingNode, JoinNode, LimitNode, OffsetNode,
    OrderByNode, SelectModifierNode, SelectionNode, SetOperationNode, TopNode, WhereNode, WithNode,
};

use crate::node::OperationNode;
use crate::node::visitor::walk_operation_node_at;
use crate::node::visitor::{OperationNodeVisitor, VisitControl};

#[derive(Debug, Clone, PartialEq)]
pub struct SelectQueryNode {
    pub from: Option<FromNode>,
    pub selections: Option<Vec<SelectionNode>>,
    pub distinct_on: Option<Vec<OperationNode>>,
    pub joins: Option<Vec<JoinNode>>,
    pub group_by: Option<GroupByNode>,
    pub order_by: Option<OrderByNode>,
    pub filter: Option<WhereNode>,
    pub front_modifiers: Option<Vec<SelectModifierNode>>,
    pub end_modifiers: Option<Vec<SelectModifierNode>>,
    pub limit: Option<LimitNode>,
    pub offset: Option<OffsetNode>,
    pub with: Option<WithNode>,
    pub having: Option<HavingNode>,
    pub explain: Option<ExplainNode>,
    pub set_operations: Option<Vec<SetOperationNode>>,
    pub fetch: Option<FetchNode>,
    pub top: Option<TopNode>,
}

impl From<SelectQueryNode> for OperationNode {
    fn from(node: SelectQueryNode) -> Self {
        Self::SelectQueryNode(node)
    }
}

pub(crate) fn walk_select_query<V: OperationNodeVisitor + ?Sized>(
    visitor: &mut V,
    node: &SelectQueryNode,
) -> VisitControl {
    match visitor.visit_select_query(node) {
        VisitControl::Break => return VisitControl::Break,
        VisitControl::SkipChildren => return VisitControl::Continue,
        VisitControl::Continue => {}
    }
    if let Some(child) = &node.from
        && let VisitControl::Break = walk_from(visitor, child)
    {
        return VisitControl::Break;
    }
    if let Some(children) = &node.selections {
        for child in children {
            if let VisitControl::Break = walk_selection(visitor, child) {
                return VisitControl::Break;
            }
        }
    }
    if let Some(children) = &node.distinct_on {
        for child in children {
            if let VisitControl::Break = walk_operation_node_at(visitor, child) {
                return VisitControl::Break;
            }
        }
    }
    if let Some(children) = &node.joins {
        for child in children {
            if let VisitControl::Break = walk_join(visitor, child) {
                return VisitControl::Break;
            }
        }
    }
    if let Some(child) = &node.group_by
        && let VisitControl::Break = walk_group_by(visitor, child)
    {
        return VisitControl::Break;
    }
    if let Some(child) = &node.order_by
        && let VisitControl::Break = walk_order_by(visitor, child)
    {
        return VisitControl::Break;
    }
    if let Some(child) = &node.filter
        && let VisitControl::Break = walk_where(visitor, child)
    {
        return VisitControl::Break;
    }
    if let Some(children) = &node.front_modifiers {
        for child in children {
            if let VisitControl::Break = walk_select_modifier(visitor, child) {
                return VisitControl::Break;
            }
        }
    }
    if let Some(children) = &node.end_modifiers {
        for child in children {
            if let VisitControl::Break = walk_select_modifier(visitor, child) {
                return VisitControl::Break;
            }
        }
    }
    if let Some(child) = &node.limit
        && let VisitControl::Break = walk_limit(visitor, child)
    {
        return VisitControl::Break;
    }
    if let Some(child) = &node.offset
        && let VisitControl::Break = walk_offset(visitor, child)
    {
        return VisitControl::Break;
    }
    if let Some(child) = &node.with
        && let VisitControl::Break = walk_with(visitor, child)
    {
        return VisitControl::Break;
    }
    if let Some(child) = &node.having
        && let VisitControl::Break = walk_having(visitor, child)
    {
        return VisitControl::Break;
    }
    if let Some(child) = &node.explain
        && let VisitControl::Break = walk_explain(visitor, child)
    {
        return VisitControl::Break;
    }
    if let Some(children) = &node.set_operations {
        for child in children {
            if let VisitControl::Break = walk_set_operation(visitor, child) {
                return VisitControl::Break;
            }
        }
    }
    if let Some(child) = &node.fetch
        && let VisitControl::Break = walk_fetch(visitor, child)
    {
        return VisitControl::Break;
    }
    if let Some(child) = &node.top
        && let VisitControl::Break = walk_top(visitor, child)
    {
        return VisitControl::Break;
    }
    VisitControl::Continue
}
