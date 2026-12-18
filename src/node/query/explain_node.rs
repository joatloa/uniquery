//! Mirrors Kysely's `ExplainNode`.

use crate::node::{
    ExplainFormat, OperationNode,
    visitor::{OperationNodeVisitor, VisitControl, walk_operation_node_at},
};

#[derive(Debug, Clone, PartialEq)]
pub struct ExplainNode {
    pub format: Option<ExplainFormat>,
    pub options: Option<Box<OperationNode>>,
}

impl From<ExplainNode> for OperationNode {
    fn from(node: ExplainNode) -> Self {
        Self::ExplainNode(node)
    }
}

pub(crate) fn walk_explain<V: OperationNodeVisitor + ?Sized>(
    visitor: &mut V,
    node: &ExplainNode,
) -> VisitControl {
    match visitor.visit_explain(node) {
        VisitControl::Break => return VisitControl::Break,
        VisitControl::SkipChildren => return VisitControl::Continue,
        VisitControl::Continue => {}
    }
    if let Some(child) = &node.options
        && let VisitControl::Break = walk_operation_node_at(visitor, child.as_ref())
    {
        return VisitControl::Break;
    }
    VisitControl::Continue
}
