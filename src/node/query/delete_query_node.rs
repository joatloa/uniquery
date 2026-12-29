//! Mirrors Kysely's `DeleteQueryNode`.

use crate::node::{
    ExplainNode, FromNode, JoinNode, LimitNode, OperationNode, OrderByNode, OutputNode,
    ReturningNode, TopNode, UsingNode, WhereNode, WithNode,
    visitor::{OperationNodeVisitor, OperationNodeWalk, VisitControl},
};

// -------------------- Delete Query Node --------------------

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

// -------------------- Traversal --------------------

impl OperationNodeWalk for DeleteQueryNode {
    fn walk<V: OperationNodeVisitor + ?Sized>(&self, visitor: &mut V) -> VisitControl {
        match visitor.visit_delete_query(self) {
            VisitControl::Break => return VisitControl::Break,
            VisitControl::SkipChildren => return VisitControl::Continue,
            VisitControl::Continue => {}
        }
        if let VisitControl::Break = OperationNodeWalk::walk(&self.from, visitor) {
            return VisitControl::Break;
        }
        if let Some(child) = &self.using
            && let VisitControl::Break = OperationNodeWalk::walk(child, visitor)
        {
            return VisitControl::Break;
        }
        if let Some(children) = &self.joins {
            for child in children {
                if let VisitControl::Break = OperationNodeWalk::walk(child, visitor) {
                    return VisitControl::Break;
                }
            }
        }
        if let Some(child) = &self.filter
            && let VisitControl::Break = OperationNodeWalk::walk(child, visitor)
        {
            return VisitControl::Break;
        }
        if let Some(child) = &self.returning
            && let VisitControl::Break = OperationNodeWalk::walk(child, visitor)
        {
            return VisitControl::Break;
        }
        if let Some(child) = &self.with
            && let VisitControl::Break = OperationNodeWalk::walk(child, visitor)
        {
            return VisitControl::Break;
        }
        if let Some(child) = &self.order_by
            && let VisitControl::Break = OperationNodeWalk::walk(child, visitor)
        {
            return VisitControl::Break;
        }
        if let Some(child) = &self.limit
            && let VisitControl::Break = OperationNodeWalk::walk(child, visitor)
        {
            return VisitControl::Break;
        }
        if let Some(child) = &self.explain
            && let VisitControl::Break = OperationNodeWalk::walk(child, visitor)
        {
            return VisitControl::Break;
        }
        if let Some(children) = &self.end_modifiers {
            for child in children {
                if let VisitControl::Break = OperationNodeWalk::walk(child, visitor) {
                    return VisitControl::Break;
                }
            }
        }
        if let Some(child) = &self.top
            && let VisitControl::Break = OperationNodeWalk::walk(child, visitor)
        {
            return VisitControl::Break;
        }
        if let Some(child) = &self.output
            && let VisitControl::Break = OperationNodeWalk::walk(child, visitor)
        {
            return VisitControl::Break;
        }
        VisitControl::Continue
    }
}
