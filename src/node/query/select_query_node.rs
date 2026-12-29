//! Mirrors Kysely's `SelectQueryNode`.

use crate::node::{
    ExplainNode, FetchNode, FromNode, GroupByNode, HavingNode, JoinNode, LimitNode, OffsetNode,
    OperationNode, OrderByNode, SelectModifierNode, SelectionNode, SetOperationNode, TopNode,
    WhereNode, WithNode,
    visitor::{OperationNodeVisitor, OperationNodeWalk, VisitControl},
};

// -------------------- Select Query Node --------------------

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

// -------------------- Traversal --------------------

impl OperationNodeWalk for SelectQueryNode {
    fn walk<V: OperationNodeVisitor + ?Sized>(&self, visitor: &mut V) -> VisitControl {
        match visitor.visit_select_query(self) {
            VisitControl::Break => return VisitControl::Break,
            VisitControl::SkipChildren => return VisitControl::Continue,
            VisitControl::Continue => {}
        }
        if let Some(child) = &self.from
            && let VisitControl::Break = OperationNodeWalk::walk(child, visitor)
        {
            return VisitControl::Break;
        }
        if let Some(children) = &self.selections {
            for child in children {
                if let VisitControl::Break = OperationNodeWalk::walk(child, visitor) {
                    return VisitControl::Break;
                }
            }
        }
        if let Some(children) = &self.distinct_on {
            for child in children {
                if let VisitControl::Break = OperationNodeWalk::walk(child, visitor) {
                    return VisitControl::Break;
                }
            }
        }
        if let Some(children) = &self.joins {
            for child in children {
                if let VisitControl::Break = OperationNodeWalk::walk(child, visitor) {
                    return VisitControl::Break;
                }
            }
        }
        if let Some(child) = &self.group_by
            && let VisitControl::Break = OperationNodeWalk::walk(child, visitor)
        {
            return VisitControl::Break;
        }
        if let Some(child) = &self.order_by
            && let VisitControl::Break = OperationNodeWalk::walk(child, visitor)
        {
            return VisitControl::Break;
        }
        if let Some(child) = &self.filter
            && let VisitControl::Break = OperationNodeWalk::walk(child, visitor)
        {
            return VisitControl::Break;
        }
        if let Some(children) = &self.front_modifiers {
            for child in children {
                if let VisitControl::Break = OperationNodeWalk::walk(child, visitor) {
                    return VisitControl::Break;
                }
            }
        }
        if let Some(children) = &self.end_modifiers {
            for child in children {
                if let VisitControl::Break = OperationNodeWalk::walk(child, visitor) {
                    return VisitControl::Break;
                }
            }
        }
        if let Some(child) = &self.limit
            && let VisitControl::Break = OperationNodeWalk::walk(child, visitor)
        {
            return VisitControl::Break;
        }
        if let Some(child) = &self.offset
            && let VisitControl::Break = OperationNodeWalk::walk(child, visitor)
        {
            return VisitControl::Break;
        }
        if let Some(child) = &self.with
            && let VisitControl::Break = OperationNodeWalk::walk(child, visitor)
        {
            return VisitControl::Break;
        }
        if let Some(child) = &self.having
            && let VisitControl::Break = OperationNodeWalk::walk(child, visitor)
        {
            return VisitControl::Break;
        }
        if let Some(child) = &self.explain
            && let VisitControl::Break = OperationNodeWalk::walk(child, visitor)
        {
            return VisitControl::Break;
        }
        if let Some(children) = &self.set_operations {
            for child in children {
                if let VisitControl::Break = OperationNodeWalk::walk(child, visitor) {
                    return VisitControl::Break;
                }
            }
        }
        if let Some(child) = &self.fetch
            && let VisitControl::Break = OperationNodeWalk::walk(child, visitor)
        {
            return VisitControl::Break;
        }
        if let Some(child) = &self.top
            && let VisitControl::Break = OperationNodeWalk::walk(child, visitor)
        {
            return VisitControl::Break;
        }
        VisitControl::Continue
    }
}
