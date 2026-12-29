//! Mirrors Kysely's `CreateTableNode`.

use crate::node::{
    AddIndexNode, ColumnDefinitionNode, ConstraintNode, OnCommitAction, OperationNode, TableNode,
    visitor::{OperationNodeVisitor, OperationNodeWalk, VisitControl},
};

// -------------------- Create Table Node --------------------

#[derive(Debug, Clone, PartialEq)]
pub struct CreateTableNode {
    pub table: TableNode,
    pub columns: Vec<ColumnDefinitionNode>,
    pub constraints: Option<Vec<ConstraintNode>>,
    pub indexes: Option<Vec<AddIndexNode>>,
    pub temporary: Option<bool>,
    pub if_not_exists: Option<bool>,
    pub on_commit: Option<OnCommitAction>,
    pub front_modifiers: Option<Vec<OperationNode>>,
    pub end_modifiers: Option<Vec<OperationNode>>,
    pub select_query: Option<Box<OperationNode>>,
}

impl From<CreateTableNode> for OperationNode {
    fn from(node: CreateTableNode) -> Self {
        Self::CreateTableNode(node)
    }
}

// -------------------- Traversal --------------------

impl OperationNodeWalk for CreateTableNode {
    fn walk<V: OperationNodeVisitor + ?Sized>(&self, visitor: &mut V) -> VisitControl {
        match visitor.visit_create_table(self) {
            VisitControl::Break => return VisitControl::Break,
            VisitControl::SkipChildren => return VisitControl::Continue,
            VisitControl::Continue => {}
        }
        if let VisitControl::Break = OperationNodeWalk::walk(&self.table, visitor) {
            return VisitControl::Break;
        }
        for child in &self.columns {
            if let VisitControl::Break = OperationNodeWalk::walk(child, visitor) {
                return VisitControl::Break;
            }
        }
        if let Some(children) = &self.constraints {
            for child in children {
                if let VisitControl::Break = OperationNodeWalk::walk(child, visitor) {
                    return VisitControl::Break;
                }
            }
        }
        if let Some(children) = &self.indexes {
            for child in children {
                if let VisitControl::Break = OperationNodeWalk::walk(child, visitor) {
                    return VisitControl::Break;
                }
            }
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
        if let Some(child) = &self.select_query
            && let VisitControl::Break = OperationNodeWalk::walk(child.as_ref(), visitor)
        {
            return VisitControl::Break;
        }
        VisitControl::Continue
    }
}
