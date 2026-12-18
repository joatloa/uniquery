//! Mirrors Kysely's `TableNode`.

use crate::node::SchemableIdentifierNode;
use crate::node::identifier::walk_schemable_identifier;

use crate::node::OperationNode;

use crate::node::visitor::{OperationNodeVisitor, VisitControl};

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
