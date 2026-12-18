//! Mirrors Kysely's `InsertQueryNode`.

use crate::node::query::{
    walk_explain, walk_on_conflict, walk_on_duplicate_key, walk_or_action, walk_output,
    walk_returning, walk_top, walk_with,
};
use crate::node::reference::{walk_column, walk_table};
use crate::node::{
    ColumnNode, ExplainNode, OnConflictNode, OnDuplicateKeyNode, OrActionNode, OutputNode,
    ReturningNode, TableNode, TopNode, WithNode,
};

use crate::node::OperationNode;

use crate::node::visitor::walk_operation_node_at;
use crate::node::visitor::{OperationNodeVisitor, VisitControl};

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

pub(crate) fn walk_insert_query<V: OperationNodeVisitor + ?Sized>(
    visitor: &mut V,
    node: &InsertQueryNode,
) -> VisitControl {
    match visitor.visit_insert_query(node) {
        VisitControl::Break => return VisitControl::Break,
        VisitControl::SkipChildren => return VisitControl::Continue,
        VisitControl::Continue => {}
    }
    if let Some(child) = &node.into
        && let VisitControl::Break = walk_table(visitor, child)
    {
        return VisitControl::Break;
    }
    if let Some(children) = &node.columns {
        for child in children {
            if let VisitControl::Break = walk_column(visitor, child) {
                return VisitControl::Break;
            }
        }
    }
    if let Some(child) = &node.values
        && let VisitControl::Break = walk_operation_node_at(visitor, child.as_ref())
    {
        return VisitControl::Break;
    }
    if let Some(child) = &node.returning
        && let VisitControl::Break = walk_returning(visitor, child)
    {
        return VisitControl::Break;
    }
    if let Some(child) = &node.on_conflict
        && let VisitControl::Break = walk_on_conflict(visitor, child)
    {
        return VisitControl::Break;
    }
    if let Some(child) = &node.on_duplicate_key
        && let VisitControl::Break = walk_on_duplicate_key(visitor, child)
    {
        return VisitControl::Break;
    }
    if let Some(child) = &node.with
        && let VisitControl::Break = walk_with(visitor, child)
    {
        return VisitControl::Break;
    }
    if let Some(child) = &node.or_action
        && let VisitControl::Break = walk_or_action(visitor, child)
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
            if let VisitControl::Break = walk_operation_node_at(visitor, child) {
                return VisitControl::Break;
            }
        }
    }
    if let Some(child) = &node.top
        && let VisitControl::Break = walk_top(visitor, child)
    {
        return VisitControl::Break;
    }
    if let Some(child) = &node.output
        && let VisitControl::Break = walk_output(visitor, child)
    {
        return VisitControl::Break;
    }
    VisitControl::Continue
}
