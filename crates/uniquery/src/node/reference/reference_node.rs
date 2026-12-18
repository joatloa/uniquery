//! Mirrors Kysely's `ReferenceNode`.

use crate::node::reference::{walk_reference_column, walk_table};
use crate::node::{ReferenceColumnNode, TableNode};

use crate::node::OperationNode;

use crate::node::visitor::{OperationNodeVisitor, VisitControl};

#[derive(Debug, Clone, PartialEq)]
pub struct ReferenceNode {
    pub column: ReferenceColumnNode,
    pub table: Option<TableNode>,
}

impl From<ReferenceNode> for OperationNode {
    fn from(node: ReferenceNode) -> Self {
        Self::ReferenceNode(node)
    }
}

pub(crate) fn walk_reference<V: OperationNodeVisitor + ?Sized>(
    visitor: &mut V,
    node: &ReferenceNode,
) -> VisitControl {
    match visitor.visit_reference(node) {
        VisitControl::Break => return VisitControl::Break,
        VisitControl::SkipChildren => return VisitControl::Continue,
        VisitControl::Continue => {}
    }
    if let VisitControl::Break = walk_reference_column(visitor, &node.column) {
        return VisitControl::Break;
    }
    if let Some(child) = &node.table
        && let VisitControl::Break = walk_table(visitor, child)
    {
        return VisitControl::Break;
    }
    VisitControl::Continue
}
