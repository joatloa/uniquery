//! Mirrors Kysely's `DropColumnNode`.

use crate::node::ColumnNode;
use crate::node::reference::walk_column;

use crate::node::OperationNode;

use crate::node::visitor::{OperationNodeVisitor, VisitControl};

#[derive(Debug, Clone, PartialEq)]
pub struct DropColumnNode {
    pub column: ColumnNode,
    pub if_exists: Option<bool>,
}

impl From<DropColumnNode> for OperationNode {
    fn from(node: DropColumnNode) -> Self {
        Self::DropColumnNode(node)
    }
}

pub(crate) fn walk_drop_column<V: OperationNodeVisitor + ?Sized>(
    visitor: &mut V,
    node: &DropColumnNode,
) -> VisitControl {
    match visitor.visit_drop_column(node) {
        VisitControl::Break => return VisitControl::Break,
        VisitControl::SkipChildren => return VisitControl::Continue,
        VisitControl::Continue => {}
    }
    if let VisitControl::Break = walk_column(visitor, &node.column) {
        return VisitControl::Break;
    }
    VisitControl::Continue
}
