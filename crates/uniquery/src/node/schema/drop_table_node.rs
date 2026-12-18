//! Mirrors Kysely's `DropTableNode`.

use crate::node::TableNode;
use crate::node::reference::walk_table;

use crate::node::OperationNode;

use crate::node::visitor::{OperationNodeVisitor, VisitControl};

#[derive(Debug, Clone, PartialEq)]
pub struct DropTableNode {
    pub table: TableNode,
    pub if_exists: Option<bool>,
    pub cascade: Option<bool>,
    pub temporary: Option<bool>,
}

impl From<DropTableNode> for OperationNode {
    fn from(node: DropTableNode) -> Self {
        Self::DropTableNode(node)
    }
}

pub(crate) fn walk_drop_table<V: OperationNodeVisitor + ?Sized>(
    visitor: &mut V,
    node: &DropTableNode,
) -> VisitControl {
    match visitor.visit_drop_table(node) {
        VisitControl::Break => return VisitControl::Break,
        VisitControl::SkipChildren => return VisitControl::Continue,
        VisitControl::Continue => {}
    }
    if let VisitControl::Break = walk_table(visitor, &node.table) {
        return VisitControl::Break;
    }
    VisitControl::Continue
}
