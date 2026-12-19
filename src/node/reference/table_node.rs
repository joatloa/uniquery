//! Mirrors Kysely's `TableNode`.

use crate::node::{
    IdentifierNode, OperationNode, SchemableIdentifierNode,
    identifier::walk_schemable_identifier,
    visitor::{OperationNodeVisitor, VisitControl},
};

#[derive(Debug, Clone, PartialEq)]
pub struct TableNode {
    pub table: SchemableIdentifierNode,
}

impl From<TableNode> for OperationNode {
    fn from(node: TableNode) -> Self {
        Self::TableNode(node)
    }
}

pub(crate) fn walk_table<V: OperationNodeVisitor + ?Sized>(
    visitor: &mut V,
    node: &TableNode,
) -> VisitControl {
    match visitor.visit_table(node) {
        VisitControl::Break => return VisitControl::Break,
        VisitControl::SkipChildren => return VisitControl::Continue,
        VisitControl::Continue => {}
    }
    if let VisitControl::Break = walk_schemable_identifier(visitor, &node.table) {
        return VisitControl::Break;
    }
    VisitControl::Continue
}

// -------------------- Ergonomic Conversions --------------------

impl From<&str> for TableNode {
    fn from(value: &str) -> Self {
        let mut parts = value.split('.').collect::<Vec<_>>();
        let table = parts.pop().unwrap_or_default();
        Self {
            table: SchemableIdentifierNode {
                schema: parts.first().map(|part| identifier(*part)),
                identifier: identifier(table),
            },
        }
    }
}

impl From<String> for TableNode {
    fn from(value: String) -> Self {
        Self::from(value.as_str())
    }
}

impl From<&String> for TableNode {
    fn from(value: &String) -> Self {
        Self::from(value.as_str())
    }
}

fn identifier(name: impl Into<String>) -> IdentifierNode {
    IdentifierNode { name: name.into() }
}

/// Construct a table reference.
pub fn table(name: impl Into<TableNode>) -> TableNode {
    name.into()
}
