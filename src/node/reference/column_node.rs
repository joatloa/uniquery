//! Mirrors Kysely's `ColumnNode`.

use crate::node::{
    IdentifierNode, OperationNode,
    identifier::walk_identifier,
    visitor::{OperationNodeVisitor, VisitControl},
};

#[derive(Debug, Clone, PartialEq)]
pub struct ColumnNode {
    pub column: IdentifierNode,
}

impl From<ColumnNode> for OperationNode {
    fn from(node: ColumnNode) -> Self {
        Self::ColumnNode(node)
    }
}

pub(crate) fn walk_column<V: OperationNodeVisitor + ?Sized>(
    visitor: &mut V,
    node: &ColumnNode,
) -> VisitControl {
    match visitor.visit_column(node) {
        VisitControl::Break => return VisitControl::Break,
        VisitControl::SkipChildren => return VisitControl::Continue,
        VisitControl::Continue => {}
    }
    if let VisitControl::Break = walk_identifier(visitor, &node.column) {
        return VisitControl::Break;
    }
    VisitControl::Continue
}

// -------------------- Ergonomic Conversions --------------------

impl From<&str> for ColumnNode {
    fn from(value: &str) -> Self {
        Self {
            column: identifier(value),
        }
    }
}

impl From<String> for ColumnNode {
    fn from(value: String) -> Self {
        Self {
            column: identifier(value),
        }
    }
}

impl From<&String> for ColumnNode {
    fn from(value: &String) -> Self {
        Self::from(value.as_str())
    }
}

fn identifier(name: impl Into<String>) -> IdentifierNode {
    IdentifierNode { name: name.into() }
}
