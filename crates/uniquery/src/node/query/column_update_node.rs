//! Mirrors Kysely's `ColumnUpdateNode`.

use crate::node::OperationNode;
use crate::node::visitor::walk_operation_node_at;
use crate::node::visitor::{OperationNodeVisitor, VisitControl};

#[derive(Debug, Clone, PartialEq)]
pub struct ColumnUpdateNode {
    pub column: Box<OperationNode>,
    pub value: Box<OperationNode>,
}

impl From<ColumnUpdateNode> for OperationNode {
    fn from(node: ColumnUpdateNode) -> Self {
        Self::ColumnUpdateNode(node)
    }
}

pub(crate) fn walk_column_update<V: OperationNodeVisitor + ?Sized>(
    visitor: &mut V,
    node: &ColumnUpdateNode,
) -> VisitControl {
    match visitor.visit_column_update(node) {
        VisitControl::Break => return VisitControl::Break,
        VisitControl::SkipChildren => return VisitControl::Continue,
        VisitControl::Continue => {}
    }
    if let VisitControl::Break = walk_operation_node_at(visitor, node.column.as_ref()) {
        return VisitControl::Break;
    }
    if let VisitControl::Break = walk_operation_node_at(visitor, node.value.as_ref()) {
        return VisitControl::Break;
    }
    VisitControl::Continue
}
