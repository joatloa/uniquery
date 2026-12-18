//! Mirrors Kysely's `OnDuplicateKeyNode`.

use crate::node::ColumnUpdateNode;
use crate::node::query::walk_column_update;

use crate::node::OperationNode;

use crate::node::visitor::{OperationNodeVisitor, VisitControl};

#[derive(Debug, Clone, PartialEq)]
pub struct OnDuplicateKeyNode {
    pub updates: Vec<ColumnUpdateNode>,
}

impl From<OnDuplicateKeyNode> for OperationNode {
    fn from(node: OnDuplicateKeyNode) -> Self {
        Self::OnDuplicateKeyNode(node)
    }
}

pub(crate) fn walk_on_duplicate_key<V: OperationNodeVisitor + ?Sized>(
    visitor: &mut V,
    node: &OnDuplicateKeyNode,
) -> VisitControl {
    match visitor.visit_on_duplicate_key(node) {
        VisitControl::Break => return VisitControl::Break,
        VisitControl::SkipChildren => return VisitControl::Continue,
        VisitControl::Continue => {}
    }
    for child in &node.updates {
        if let VisitControl::Break = walk_column_update(visitor, child) {
            return VisitControl::Break;
        }
    }
    VisitControl::Continue
}
