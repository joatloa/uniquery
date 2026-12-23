//! Mirrors Kysely's `MergeQueryNode`.

use crate::node::{
    ExplainNode, JoinNode, MergeTargetNode, OperationNode, OutputNode, ReturningNode, TopNode,
    WhenNode, WithNode,
    expression::walk_when,
    query::{
        walk_explain, walk_join, walk_merge_target, walk_output, walk_returning, walk_top,
        walk_with,
    },
    visitor::{OperationNodeVisitor, VisitControl, walk_node_at},
};

#[derive(Debug, Clone, PartialEq)]
pub struct MergeQueryNode {
    pub into: MergeTargetNode,
    pub using: Option<JoinNode>,
    pub whens: Option<Vec<WhenNode>>,
    pub with: Option<WithNode>,
    pub top: Option<TopNode>,
    pub returning: Option<ReturningNode>,
    pub output: Option<OutputNode>,
    pub explain: Option<ExplainNode>,
    pub end_modifiers: Option<Vec<OperationNode>>,
}

impl From<MergeQueryNode> for OperationNode {
    fn from(node: MergeQueryNode) -> Self {
        Self::MergeQueryNode(node)
    }
}

pub(crate) fn walk_merge_query<V: OperationNodeVisitor + ?Sized>(
    visitor: &mut V,
    node: &MergeQueryNode,
) -> VisitControl {
    match visitor.visit_merge_query(node) {
        VisitControl::Break => return VisitControl::Break,
        VisitControl::SkipChildren => return VisitControl::Continue,
        VisitControl::Continue => {}
    }
    if let VisitControl::Break = walk_merge_target(visitor, &node.into) {
        return VisitControl::Break;
    }
    if let Some(child) = &node.using
        && let VisitControl::Break = walk_join(visitor, child)
    {
        return VisitControl::Break;
    }
    if let Some(children) = &node.whens {
        for child in children {
            if let VisitControl::Break = walk_when(visitor, child) {
                return VisitControl::Break;
            }
        }
    }
    if let Some(child) = &node.with
        && let VisitControl::Break = walk_with(visitor, child)
    {
        return VisitControl::Break;
    }
    if let Some(child) = &node.top
        && let VisitControl::Break = walk_top(visitor, child)
    {
        return VisitControl::Break;
    }
    if let Some(child) = &node.returning
        && let VisitControl::Break = walk_returning(visitor, child)
    {
        return VisitControl::Break;
    }
    if let Some(child) = &node.output
        && let VisitControl::Break = walk_output(visitor, child)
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
            if let VisitControl::Break = walk_node_at(visitor, child) {
                return VisitControl::Break;
            }
        }
    }
    VisitControl::Continue
}
