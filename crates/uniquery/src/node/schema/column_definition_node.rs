//! Mirrors Kysely's `ColumnDefinitionNode`.

use crate::node::reference::walk_column;
use crate::node::schema::{walk_check_constraint, walk_generated, walk_references};
use crate::node::value::walk_default_value;
use crate::node::{
    CheckConstraintNode, ColumnNode, DefaultValueNode, GeneratedNode, ReferencesNode,
};

use crate::node::OperationNode;

use crate::node::visitor::walk_operation_node_at;
use crate::node::visitor::{OperationNodeVisitor, VisitControl};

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

pub(crate) fn walk_column_definition<V: OperationNodeVisitor + ?Sized>(
    visitor: &mut V,
    node: &ColumnDefinitionNode,
) -> VisitControl {
    match visitor.visit_column_definition(node) {
        VisitControl::Break => return VisitControl::Break,
        VisitControl::SkipChildren => return VisitControl::Continue,
        VisitControl::Continue => {}
    }
    if let VisitControl::Break = walk_column(visitor, &node.column) {
        return VisitControl::Break;
    }
    if let VisitControl::Break = walk_operation_node_at(visitor, node.data_type.as_ref()) {
        return VisitControl::Break;
    }
    if let Some(child) = &node.references
        && let VisitControl::Break = walk_references(visitor, child)
    {
        return VisitControl::Break;
    }
    if let Some(child) = &node.default_to
        && let VisitControl::Break = walk_default_value(visitor, child)
    {
        return VisitControl::Break;
    }
    if let Some(child) = &node.check
        && let VisitControl::Break = walk_check_constraint(visitor, child)
    {
        return VisitControl::Break;
    }
    if let Some(child) = &node.generated
        && let VisitControl::Break = walk_generated(visitor, child)
    {
        return VisitControl::Break;
    }
    if let Some(children) = &node.front_modifiers {
        for child in children {
            if let VisitControl::Break = walk_operation_node_at(visitor, child) {
                return VisitControl::Break;
            }
        }
    }
    if let Some(children) = &node.end_modifiers {
        for child in children {
            if let VisitControl::Break = walk_operation_node_at(visitor, child) {
                return VisitControl::Break;
            }
        }
    }
    VisitControl::Continue
}
