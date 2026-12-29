//! Mirrors Kysely's `UpdateQueryNode`.

use crate::node::{
    ColumnUpdateNode, ExplainNode, FromNode, JoinNode, LimitNode, OperationNode, OrderByNode,
    OutputNode, ReturningNode, TopNode, WhereNode, WithNode,
    visitor::{OperationNodeVisitor, OperationNodeWalk, VisitControl},
};

// -------------------- Update Query Node --------------------

#[derive(Debug, Clone, PartialEq)]
pub struct UpdateQueryNode {
    pub table: Option<Box<OperationNode>>,
    pub from: Option<FromNode>,
    pub joins: Option<Vec<JoinNode>>,
    pub filter: Option<WhereNode>,
    pub updates: Option<Vec<ColumnUpdateNode>>,
    pub returning: Option<ReturningNode>,
    pub with: Option<WithNode>,
    pub explain: Option<ExplainNode>,
    pub end_modifiers: Option<Vec<OperationNode>>,
    pub limit: Option<LimitNode>,
    pub top: Option<TopNode>,
    pub output: Option<OutputNode>,
    pub order_by: Option<OrderByNode>,
}

impl From<UpdateQueryNode> for OperationNode {
    fn from(node: UpdateQueryNode) -> Self {
        Self::UpdateQueryNode(node)
    }
}

// -------------------- Traversal --------------------

impl OperationNodeWalk for UpdateQueryNode {
    fn walk<V: OperationNodeVisitor + ?Sized>(&self, visitor: &mut V) -> VisitControl {
        match visitor.visit_update_query(self) {
            VisitControl::Break => return VisitControl::Break,
            VisitControl::SkipChildren => return VisitControl::Continue,
            VisitControl::Continue => {}
        }
        if let Some(child) = &self.table
            && let VisitControl::Break = OperationNodeWalk::walk(child.as_ref(), visitor)
        {
            return VisitControl::Break;
        }
        if let Some(child) = &self.from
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
        if let Some(children) = &self.updates {
            for child in children {
                if let VisitControl::Break = OperationNodeWalk::walk(child, visitor) {
                    return VisitControl::Break;
                }
            }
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
        if let Some(child) = &self.limit
            && let VisitControl::Break = OperationNodeWalk::walk(child, visitor)
        {
            return VisitControl::Break;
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
        if let Some(child) = &self.order_by
            && let VisitControl::Break = OperationNodeWalk::walk(child, visitor)
        {
            return VisitControl::Break;
        }
        VisitControl::Continue
    }
}
