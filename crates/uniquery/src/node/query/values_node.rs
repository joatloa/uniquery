//! Mirrors Kysely's `ValuesNode`.

use crate::node::ValuesItemNode;
use crate::node::query::walk_values_item;

use crate::node::OperationNode;

use crate::node::visitor::{OperationNodeVisitor, VisitControl};

#[derive(Debug, Clone, PartialEq)]
pub struct ValuesNode {
    pub values: Vec<ValuesItemNode>,
}

impl From<ValuesNode> for OperationNode {
    fn from(node: ValuesNode) -> Self {
        Self::ValuesNode(node)
    }
}

pub(crate) fn walk_values<V: OperationNodeVisitor + ?Sized>(
    visitor: &mut V,
    node: &ValuesNode,
) -> VisitControl {
    match visitor.visit_values(node) {
        VisitControl::Break => return VisitControl::Break,
        VisitControl::SkipChildren => return VisitControl::Continue,
        VisitControl::Continue => {}
    }
    for child in &node.values {
        if let VisitControl::Break = walk_values_item(visitor, child) {
            return VisitControl::Break;
        }
    }
    VisitControl::Continue
}
