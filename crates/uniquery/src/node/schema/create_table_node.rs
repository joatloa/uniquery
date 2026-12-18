//! Mirrors Kysely's `CreateTableNode`.

use crate::node::reference::walk_table;
use crate::node::schema::{walk_add_index, walk_column_definition, walk_constraint};
use crate::node::{AddIndexNode, ColumnDefinitionNode, ConstraintNode, OnCommitAction, TableNode};

use crate::node::OperationNode;

use crate::node::visitor::walk_operation_node_at;
use crate::node::visitor::{OperationNodeVisitor, VisitControl};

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

pub(crate) fn walk_create_table<V: OperationNodeVisitor + ?Sized>(
    visitor: &mut V,
    node: &CreateTableNode,
) -> VisitControl {
    match visitor.visit_create_table(node) {
        VisitControl::Break => return VisitControl::Break,
        VisitControl::SkipChildren => return VisitControl::Continue,
        VisitControl::Continue => {}
    }
    if let VisitControl::Break = walk_table(visitor, &node.table) {
        return VisitControl::Break;
    }
    for child in &node.columns {
        if let VisitControl::Break = walk_column_definition(visitor, child) {
            return VisitControl::Break;
        }
    }
    if let Some(children) = &node.constraints {
        for child in children {
            if let VisitControl::Break = walk_constraint(visitor, child) {
                return VisitControl::Break;
            }
        }
    }
    if let Some(children) = &node.indexes {
        for child in children {
            if let VisitControl::Break = walk_add_index(visitor, child) {
                return VisitControl::Break;
            }
        }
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
    if let Some(child) = &node.select_query
        && let VisitControl::Break = walk_operation_node_at(visitor, child.as_ref())
    {
        return VisitControl::Break;
    }
    VisitControl::Continue
}
