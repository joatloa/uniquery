//! Mirrors Kysely's `AlterColumnNode`.

use crate::node::OperationNode;
use crate::node::common::walk_raw;
use crate::node::reference::walk_column;
use crate::node::{ColumnNode, RawNode};

use crate::node::visitor::walk_operation_node_at;
use crate::node::visitor::{OperationNodeVisitor, VisitControl};

#[derive(Debug, Clone, PartialEq)]
pub struct AlterColumnNode {
    pub column: ColumnNode,
    pub data_type: Option<Box<OperationNode>>,
    pub data_type_expression: Option<RawNode>,
    pub set_default: Option<Box<OperationNode>>,
    pub drop_default: bool,
    pub set_not_null: bool,
    pub drop_not_null: bool,
}

impl From<AlterColumnNode> for OperationNode {
    fn from(node: AlterColumnNode) -> Self {
        Self::AlterColumnNode(node)
    }
}

pub(crate) fn walk_alter_column<V: OperationNodeVisitor + ?Sized>(
    visitor: &mut V,
    node: &AlterColumnNode,
) -> VisitControl {
    match visitor.visit_alter_column(node) {
        VisitControl::Break => return VisitControl::Break,
        VisitControl::SkipChildren => return VisitControl::Continue,
        VisitControl::Continue => {}
    }
    if let VisitControl::Break = walk_column(visitor, &node.column) {
        return VisitControl::Break;
    }
    if let Some(child) = &node.data_type
        && let VisitControl::Break = walk_operation_node_at(visitor, child.as_ref())
    {
        return VisitControl::Break;
    }
    if let Some(child) = &node.data_type_expression
        && let VisitControl::Break = walk_raw(visitor, child)
    {
        return VisitControl::Break;
    }
    if let Some(child) = &node.set_default
        && let VisitControl::Break = walk_operation_node_at(visitor, child.as_ref())
    {
        return VisitControl::Break;
    }
    VisitControl::Continue
}
