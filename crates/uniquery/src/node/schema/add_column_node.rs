//! Mirrors Kysely's `AddColumnNode`.

use crate::node::ColumnDefinitionNode;
use crate::node::schema::walk_column_definition;

use crate::node::OperationNode;

use crate::node::visitor::{OperationNodeVisitor, VisitControl};

#[derive(Debug, Clone, PartialEq)]
pub struct AddColumnNode {
    pub column: ColumnDefinitionNode,
}

impl From<AddColumnNode> for OperationNode {
    fn from(node: AddColumnNode) -> Self {
        Self::AddColumnNode(node)
    }
}

pub(crate) fn walk_add_column<V: OperationNodeVisitor + ?Sized>(
    visitor: &mut V,
    node: &AddColumnNode,
) -> VisitControl {
    match visitor.visit_add_column(node) {
        VisitControl::Break => return VisitControl::Break,
        VisitControl::SkipChildren => return VisitControl::Continue,
        VisitControl::Continue => {}
    }
    if let VisitControl::Break = walk_column_definition(visitor, &node.column) {
        return VisitControl::Break;
    }
    VisitControl::Continue
}
