//! Mirrors Kysely's `ReferencesNode`.

use crate::node::reference::{walk_column, walk_table};
use crate::node::{ColumnNode, OnModifyForeignAction, TableNode};

use crate::node::OperationNode;

use crate::node::visitor::{OperationNodeVisitor, VisitControl};

#[derive(Debug, Clone, PartialEq)]
pub struct ReferencesNode {
    pub table: TableNode,
    pub columns: Vec<ColumnNode>,
    pub on_delete: Option<OnModifyForeignAction>,
    pub on_update: Option<OnModifyForeignAction>,
}

impl From<ReferencesNode> for OperationNode {
    fn from(node: ReferencesNode) -> Self {
        Self::ReferencesNode(node)
    }
}

pub(crate) fn walk_references<V: OperationNodeVisitor + ?Sized>(
    visitor: &mut V,
    node: &ReferencesNode,
) -> VisitControl {
    match visitor.visit_references(node) {
        VisitControl::Break => return VisitControl::Break,
        VisitControl::SkipChildren => return VisitControl::Continue,
        VisitControl::Continue => {}
    }
    if let VisitControl::Break = walk_table(visitor, &node.table) {
        return VisitControl::Break;
    }
    for child in &node.columns {
        if let VisitControl::Break = walk_column(visitor, child) {
            return VisitControl::Break;
        }
    }
    VisitControl::Continue
}
