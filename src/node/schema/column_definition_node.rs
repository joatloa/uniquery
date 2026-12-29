//! Mirrors Kysely's `ColumnDefinitionNode`.

use crate::node::{
    CheckConstraintNode, ColumnNode, DefaultValueNode, GeneratedNode, OperationNode,
    ReferencesNode,
    visitor::{OperationNodeVisitor, OperationNodeWalk, VisitControl},
};

// -------------------- Column Definition Node --------------------

#[derive(Debug, Clone, PartialEq)]
pub struct ColumnDefinitionNode {
    pub column: ColumnNode,
    pub data_type: Box<OperationNode>,
    pub references: Option<ReferencesNode>,
    pub primary_key: Option<bool>,
    pub auto_increment: Option<bool>,
    pub unique: Option<bool>,
    pub not_null: Option<bool>,
    pub default_to: Option<DefaultValueNode>,
    pub check: Option<CheckConstraintNode>,
    pub generated: Option<GeneratedNode>,
    pub unsigned: Option<bool>,
    pub front_modifiers: Option<Vec<OperationNode>>,
    pub end_modifiers: Option<Vec<OperationNode>>,
    pub nulls_not_distinct: Option<bool>,
    pub identity: Option<bool>,
    pub if_not_exists: Option<bool>,
}

impl From<ColumnDefinitionNode> for OperationNode {
    fn from(node: ColumnDefinitionNode) -> Self {
        Self::ColumnDefinitionNode(node)
    }
}

// -------------------- Traversal --------------------

impl OperationNodeWalk for ColumnDefinitionNode {
    fn walk<V: OperationNodeVisitor + ?Sized>(&self, visitor: &mut V) -> VisitControl {
        match visitor.visit_column_definition(self) {
            VisitControl::Break => return VisitControl::Break,
            VisitControl::SkipChildren => return VisitControl::Continue,
            VisitControl::Continue => {}
        }
        if let VisitControl::Break = OperationNodeWalk::walk(&self.column, visitor) {
            return VisitControl::Break;
        }
        if let VisitControl::Break = OperationNodeWalk::walk(self.data_type.as_ref(), visitor) {
            return VisitControl::Break;
        }
        if let Some(child) = &self.references
            && let VisitControl::Break = OperationNodeWalk::walk(child, visitor)
        {
            return VisitControl::Break;
        }
        if let Some(child) = &self.default_to
            && let VisitControl::Break = OperationNodeWalk::walk(child, visitor)
        {
            return VisitControl::Break;
        }
        if let Some(child) = &self.check
            && let VisitControl::Break = OperationNodeWalk::walk(child, visitor)
        {
            return VisitControl::Break;
        }
        if let Some(child) = &self.generated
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
        VisitControl::Continue
    }
}
