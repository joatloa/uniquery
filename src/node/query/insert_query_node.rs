//! Mirrors Kysely's `InsertQueryNode`.

use crate::node::{
    ColumnNode, ExplainNode, OnConflictNode, OnDuplicateKeyNode, OperationNode, OrActionNode,
    OutputNode, ReturningNode, TableNode, TopNode, WithNode,
    visitor::{OperationNodeVisitor, OperationNodeWalk, VisitControl},
};

// -------------------- Insert Query Node --------------------

#[derive(Debug, Clone, PartialEq)]
pub struct InsertQueryNode {
    pub into: Option<TableNode>,
    pub columns: Option<Vec<ColumnNode>>,
    pub values: Option<Box<OperationNode>>,
    pub returning: Option<ReturningNode>,
    pub on_conflict: Option<OnConflictNode>,
    pub on_duplicate_key: Option<OnDuplicateKeyNode>,
    pub with: Option<WithNode>,
    pub or_action: Option<OrActionNode>,
    pub replace: Option<bool>,
    pub explain: Option<ExplainNode>,
    pub default_values: Option<bool>,
    pub end_modifiers: Option<Vec<OperationNode>>,
    pub top: Option<TopNode>,
    pub output: Option<OutputNode>,
}

impl From<InsertQueryNode> for OperationNode {
    fn from(node: InsertQueryNode) -> Self {
        Self::InsertQueryNode(node)
    }
}

// -------------------- Traversal --------------------

impl OperationNodeWalk for InsertQueryNode {
    fn walk<V: OperationNodeVisitor + ?Sized>(&self, visitor: &mut V) -> VisitControl {
        match visitor.visit_insert_query(self) {
            VisitControl::Break => return VisitControl::Break,
            VisitControl::SkipChildren => return VisitControl::Continue,
            VisitControl::Continue => {}
        }
        if let Some(child) = &self.into
            && let VisitControl::Break = OperationNodeWalk::walk(child, visitor)
        {
            return VisitControl::Break;
        }
        if let Some(children) = &self.columns {
            for child in children {
                if let VisitControl::Break = OperationNodeWalk::walk(child, visitor) {
                    return VisitControl::Break;
                }
            }
        }
        if let Some(child) = &self.values
            && let VisitControl::Break = OperationNodeWalk::walk(child.as_ref(), visitor)
        {
            return VisitControl::Break;
        }
        if let Some(child) = &self.returning
            && let VisitControl::Break = OperationNodeWalk::walk(child, visitor)
        {
            return VisitControl::Break;
        }
        if let Some(child) = &self.on_conflict
            && let VisitControl::Break = OperationNodeWalk::walk(child, visitor)
        {
            return VisitControl::Break;
        }
        if let Some(child) = &self.on_duplicate_key
            && let VisitControl::Break = OperationNodeWalk::walk(child, visitor)
        {
            return VisitControl::Break;
        }
        if let Some(child) = &self.with
            && let VisitControl::Break = OperationNodeWalk::walk(child, visitor)
        {
            return VisitControl::Break;
        }
        if let Some(child) = &self.or_action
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
