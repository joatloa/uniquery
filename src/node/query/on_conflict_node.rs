//! Mirrors Kysely's `OnConflictNode`.

use crate::node::{
    ColumnNode, ColumnUpdateNode, IdentifierNode, OperationNode, WhereNode,
    visitor::{OperationNodeVisitor, OperationNodeWalk, VisitControl},
};

#[derive(Debug, Clone, PartialEq)]
pub struct OnConflictNode {
    pub columns: Option<Vec<ColumnNode>>,
    pub constraint: Option<IdentifierNode>,
    pub index_expression: Option<Box<OperationNode>>,
    pub index_where: Option<WhereNode>,
    pub updates: Option<Vec<ColumnUpdateNode>>,
    pub update_where: Option<WhereNode>,
    pub do_nothing: Option<bool>,
}

impl From<OnConflictNode> for OperationNode {
    fn from(node: OnConflictNode) -> Self {
        Self::OnConflictNode(node)
    }
}

impl OperationNodeWalk for OnConflictNode {
    fn walk<V: OperationNodeVisitor + ?Sized>(&self, visitor: &mut V) -> VisitControl {
        match visitor.visit_on_conflict(self) {
            VisitControl::Break => return VisitControl::Break,
            VisitControl::SkipChildren => return VisitControl::Continue,
            VisitControl::Continue => {}
        }
        if let Some(children) = &self.columns {
            for child in children {
                if let VisitControl::Break = OperationNodeWalk::walk(child, visitor) {
                    return VisitControl::Break;
                }
            }
        }
        if let Some(child) = &self.constraint
            && let VisitControl::Break = OperationNodeWalk::walk(child, visitor)
        {
            return VisitControl::Break;
        }
        if let Some(child) = &self.index_expression
            && let VisitControl::Break = OperationNodeWalk::walk(child.as_ref(), visitor)
        {
            return VisitControl::Break;
        }
        if let Some(child) = &self.index_where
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
        if let Some(child) = &self.update_where
            && let VisitControl::Break = OperationNodeWalk::walk(child, visitor)
        {
            return VisitControl::Break;
        }
        VisitControl::Continue
    }
}
