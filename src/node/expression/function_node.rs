//! Mirrors Kysely's `FunctionNode`.

use crate::node::{
    OperationNode,
    visitor::{OperationNodeVisitor, VisitControl, walk_operation_node_at},
};

#[derive(Debug, Clone, PartialEq)]
pub struct FunctionNode {
    pub func: String,
    pub arguments: Vec<OperationNode>,
}

impl From<FunctionNode> for OperationNode {
    fn from(node: FunctionNode) -> Self {
        Self::FunctionNode(node)
    }
}

pub(crate) fn walk_function<V: OperationNodeVisitor + ?Sized>(
    visitor: &mut V,
    node: &FunctionNode,
) -> VisitControl {
    match visitor.visit_function(node) {
        VisitControl::Break => return VisitControl::Break,
        VisitControl::SkipChildren => return VisitControl::Continue,
        VisitControl::Continue => {}
    }
    for child in &node.arguments {
        if let VisitControl::Break = walk_operation_node_at(visitor, child) {
            return VisitControl::Break;
        }
    }
    VisitControl::Continue
}
