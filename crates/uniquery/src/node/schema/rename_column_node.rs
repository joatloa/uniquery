//! Mirrors Kysely's `RenameColumnNode`.

use crate::node::ColumnNode;
use crate::node::reference::walk_column;

use crate::node::OperationNode;

use crate::node::visitor::{OperationNodeVisitor, VisitControl};

#[derive(Debug, Clone, PartialEq)]
pub struct RenameColumnNode {
    pub column: ColumnNode,
    pub rename_to: ColumnNode,
}

impl From<RenameColumnNode> for OperationNode {
    fn from(node: RenameColumnNode) -> Self {
        Self::RenameColumnNode(node)
    }
}

pub(crate) fn walk_rename_column<V: OperationNodeVisitor + ?Sized>(
    visitor: &mut V,
    node: &RenameColumnNode,
) -> VisitControl {
    match visitor.visit_rename_column(node) {
        VisitControl::Break => return VisitControl::Break,
        VisitControl::SkipChildren => return VisitControl::Continue,
        VisitControl::Continue => {}
    }
    if let VisitControl::Break = walk_column(visitor, &node.column) {
        return VisitControl::Break;
    }
    if let VisitControl::Break = walk_column(visitor, &node.rename_to) {
        return VisitControl::Break;
    }
    VisitControl::Continue
}
