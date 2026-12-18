//! Mirrors Kysely's `OnConflictNode`.

use crate::node::identifier::walk_identifier;
use crate::node::query::{walk_column_update, walk_where};
use crate::node::reference::walk_column;
use crate::node::{ColumnNode, ColumnUpdateNode, IdentifierNode, WhereNode};

use crate::node::OperationNode;

use crate::node::visitor::walk_operation_node_at;
use crate::node::visitor::{OperationNodeVisitor, VisitControl};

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

pub(crate) fn walk_on_conflict<V: OperationNodeVisitor + ?Sized>(
    visitor: &mut V,
    node: &OnConflictNode,
) -> VisitControl {
    match visitor.visit_on_conflict(node) {
        VisitControl::Break => return VisitControl::Break,
        VisitControl::SkipChildren => return VisitControl::Continue,
        VisitControl::Continue => {}
    }
    if let Some(children) = &node.columns {
        for child in children {
            if let VisitControl::Break = walk_column(visitor, child) {
                return VisitControl::Break;
            }
        }
    }
    if let Some(child) = &node.constraint
        && let VisitControl::Break = walk_identifier(visitor, child)
    {
        return VisitControl::Break;
    }
    if let Some(child) = &node.index_expression
        && let VisitControl::Break = walk_operation_node_at(visitor, child.as_ref())
    {
        return VisitControl::Break;
    }
    if let Some(child) = &node.index_where
        && let VisitControl::Break = walk_where(visitor, child)
    {
        return VisitControl::Break;
    }
    if let Some(children) = &node.updates {
        for child in children {
            if let VisitControl::Break = walk_column_update(visitor, child) {
                return VisitControl::Break;
            }
        }
    }
    if let Some(child) = &node.update_where
        && let VisitControl::Break = walk_where(visitor, child)
    {
        return VisitControl::Break;
    }
    VisitControl::Continue
}
