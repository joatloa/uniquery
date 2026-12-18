//! Mirrors Kysely's `CreateIndexNode`.

use crate::node::OperationNode;
use crate::node::common::walk_raw;
use crate::node::identifier::walk_identifier;
use crate::node::query::walk_where;
use crate::node::reference::walk_table;
use crate::node::{IdentifierNode, RawNode, TableNode, WhereNode};

use crate::node::visitor::walk_operation_node_at;
use crate::node::visitor::{OperationNodeVisitor, VisitControl};

#[derive(Debug, Clone, PartialEq)]
pub struct CreateIndexNode {
    pub name: IdentifierNode,
    pub table: Option<TableNode>,
    pub columns: Option<Vec<OperationNode>>,
    pub unique: Option<bool>,
    pub using: Option<RawNode>,
    pub if_not_exists: Option<bool>,
    pub where_clause: Option<WhereNode>,
    pub nulls_not_distinct: Option<bool>,
}

impl From<CreateIndexNode> for OperationNode {
    fn from(node: CreateIndexNode) -> Self {
        Self::CreateIndexNode(node)
    }
}

pub(crate) fn walk_create_index<V: OperationNodeVisitor + ?Sized>(
    visitor: &mut V,
    node: &CreateIndexNode,
) -> VisitControl {
    match visitor.visit_create_index(node) {
        VisitControl::Break => return VisitControl::Break,
        VisitControl::SkipChildren => return VisitControl::Continue,
        VisitControl::Continue => {}
    }
    if let VisitControl::Break = walk_identifier(visitor, &node.name) {
        return VisitControl::Break;
    }
    if let Some(child) = &node.table
        && let VisitControl::Break = walk_table(visitor, child)
    {
        return VisitControl::Break;
    }
    if let Some(children) = &node.columns {
        for child in children {
            if let VisitControl::Break = walk_operation_node_at(visitor, child) {
                return VisitControl::Break;
            }
        }
    }
    if let Some(child) = &node.using
        && let VisitControl::Break = walk_raw(visitor, child)
    {
        return VisitControl::Break;
    }
    if let Some(child) = &node.where_clause
        && let VisitControl::Break = walk_where(visitor, child)
    {
        return VisitControl::Break;
    }
    VisitControl::Continue
}
