//! Mirrors Kysely's `RawNode`.

use crate::node::OperationNode;
use crate::node::visitor::walk_operation_node_at;
use crate::node::visitor::{OperationNodeVisitor, VisitControl};

#[derive(Debug, Clone, PartialEq)]
pub struct RawNode {
    pub sql_fragments: Vec<String>,
    pub parameters: Vec<OperationNode>,
}

impl From<RawNode> for OperationNode {
    fn from(node: RawNode) -> Self {
        Self::RawNode(node)
    }
}

pub(crate) fn walk_raw<V: OperationNodeVisitor + ?Sized>(
    visitor: &mut V,
    node: &RawNode,
) -> VisitControl {
    match visitor.visit_raw(node) {
        VisitControl::Break => return VisitControl::Break,
        VisitControl::SkipChildren => return VisitControl::Continue,
        VisitControl::Continue => {}
    }
    for child in &node.parameters {
        if let VisitControl::Break = walk_operation_node_at(visitor, child) {
            return VisitControl::Break;
        }
    }
    VisitControl::Continue
}
