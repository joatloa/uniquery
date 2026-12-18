//! Mirrors Kysely's `DeleteQueryNode`.

use crate::node::query::{
    walk_explain, walk_from, walk_join, walk_limit, walk_order_by, walk_output, walk_returning,
    walk_top, walk_using, walk_where, walk_with,
};
use crate::node::{
    ExplainNode, FromNode, JoinNode, LimitNode, OrderByNode, OutputNode, ReturningNode, TopNode,
    UsingNode, WhereNode, WithNode,
};

use crate::node::OperationNode;
use crate::node::visitor::walk_operation_node_at;
use crate::node::visitor::{OperationNodeVisitor, VisitControl};

#[derive(Debug, Clone, PartialEq)]
pub struct DeleteQueryNode {
    pub from: FromNode,
    pub using: Option<UsingNode>,
    pub joins: Option<Vec<JoinNode>>,
    pub filter: Option<WhereNode>,
    pub returning: Option<ReturningNode>,
    pub with: Option<WithNode>,
    pub order_by: Option<OrderByNode>,
    pub limit: Option<LimitNode>,
    pub explain: Option<ExplainNode>,
    pub end_modifiers: Option<Vec<OperationNode>>,
    pub top: Option<TopNode>,
    pub output: Option<OutputNode>,
}

impl From<DeleteQueryNode> for OperationNode {
    fn from(node: DeleteQueryNode) -> Self {
        Self::DeleteQueryNode(node)
    }
}

pub(crate) fn walk_delete_query<V: OperationNodeVisitor + ?Sized>(
    visitor: &mut V,
    node: &DeleteQueryNode,
) -> VisitControl {
    match visitor.visit_delete_query(node) {
        VisitControl::Break => return VisitControl::Break,
        VisitControl::SkipChildren => return VisitControl::Continue,
        VisitControl::Continue => {}
    }
    if let VisitControl::Break = walk_from(visitor, &node.from) {
        return VisitControl::Break;
    }
    if let Some(child) = &node.using
        && let VisitControl::Break = walk_using(visitor, child)
    {
        return VisitControl::Break;
    }
    if let Some(children) = &node.joins {
        for child in children {
            if let VisitControl::Break = walk_join(visitor, child) {
                return VisitControl::Break;
            }
        }
    }
    if let Some(child) = &node.filter
        && let VisitControl::Break = walk_where(visitor, child)
    {
        return VisitControl::Break;
    }
    if let Some(child) = &node.returning
        && let VisitControl::Break = walk_returning(visitor, child)
    {
        return VisitControl::Break;
    }
    if let Some(child) = &node.with
        && let VisitControl::Break = walk_with(visitor, child)
    {
        return VisitControl::Break;
    }
    if let Some(child) = &node.order_by
        && let VisitControl::Break = walk_order_by(visitor, child)
    {
        return VisitControl::Break;
    }
    if let Some(child) = &node.limit
        && let VisitControl::Break = walk_limit(visitor, child)
    {
        return VisitControl::Break;
    }
    if let Some(child) = &node.explain
        && let VisitControl::Break = walk_explain(visitor, child)
    {
        return VisitControl::Break;
    }
    if let Some(children) = &node.end_modifiers {
        for child in children {
            if let VisitControl::Break = walk_operation_node_at(visitor, child) {
                return VisitControl::Break;
            }
        }
    }
    if let Some(child) = &node.top
        && let VisitControl::Break = walk_top(visitor, child)
    {
        return VisitControl::Break;
    }
    if let Some(child) = &node.output
        && let VisitControl::Break = walk_output(visitor, child)
    {
        return VisitControl::Break;
    }
    VisitControl::Continue
}
