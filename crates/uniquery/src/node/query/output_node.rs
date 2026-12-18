//! Mirrors Kysely's `OutputNode`.

use crate::node::{
    OperationNode,
    visitor::{OperationNodeVisitor, VisitControl, walk_operation_node_at},
};

#[derive(Debug, Clone, PartialEq)]
pub struct OutputNode {
    pub selections: Vec<OperationNode>,
}

impl From<OutputNode> for OperationNode {
    fn from(node: OutputNode) -> Self {
        Self::OutputNode(node)
    }
}

pub(crate) fn walk_output<V: OperationNodeVisitor + ?Sized>(
    visitor: &mut V,
    node: &OutputNode,
) -> VisitControl {
    match visitor.visit_output(node) {
        VisitControl::Break => return VisitControl::Break,
        VisitControl::SkipChildren => return VisitControl::Continue,
        VisitControl::Continue => {}
    }
    for child in &node.selections {
        if let VisitControl::Break = walk_operation_node_at(visitor, child) {
            return VisitControl::Break;
        }
    }
    VisitControl::Continue
}
