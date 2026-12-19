//! Mirrors Kysely's `ColumnUpdateNode`.

use crate::node::{
    OperationNode, ReferenceNode, ValueNode,
    visitor::{OperationNodeVisitor, VisitControl, walk_node_at},
};

#[derive(Debug, Clone, PartialEq)]
pub struct ColumnUpdateNode {
    pub column: Box<OperationNode>,
    pub value: Box<OperationNode>,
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
    if let VisitControl::Break = walk_node_at(visitor, node.column.as_ref()) {
        return VisitControl::Break;
    }
    if let VisitControl::Break = walk_node_at(visitor, node.value.as_ref()) {
        return VisitControl::Break;
    }
    VisitControl::Continue
}

// -------------------- Ergonomic Conversions --------------------

impl<C, V> From<(C, V)> for ColumnUpdateNode
where
    C: Into<ReferenceNode>,
    V: Into<ValueNode>,
{
    fn from((column, value): (C, V)) -> Self {
        Self {
            column: Box::new(column.into().into()),
            value: Box::new(value.into().into()),
        }
    }
}

impl From<ColumnUpdateNode> for OperationNode {
    fn from(node: ColumnUpdateNode) -> Self {
        Self::ColumnUpdateNode(node)
    }
}
