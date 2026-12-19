//! Mirrors Kysely's `WithNode`.

use crate::node::{
    CommonTableExpressionNode, OperationNode,
    query::walk_common_table_expression,
    visitor::{OperationNodeVisitor, VisitControl},
};

#[derive(Debug, Clone, PartialEq)]
pub struct WithNode {
    pub expressions: Vec<CommonTableExpressionNode>,
    pub recursive: Option<bool>,
}

impl From<WithNode> for OperationNode {
    fn from(node: WithNode) -> Self {
        Self::WithNode(node)
    }
}

pub(crate) fn walk_with<V: OperationNodeVisitor + ?Sized>(
    visitor: &mut V,
    node: &WithNode,
) -> VisitControl {
    match visitor.visit_with(node) {
        VisitControl::Break => return VisitControl::Break,
        VisitControl::SkipChildren => return VisitControl::Continue,
        VisitControl::Continue => {}
    }
    for child in &node.expressions {
        if let VisitControl::Break = walk_common_table_expression(visitor, child) {
            return VisitControl::Break;
        }
    }
    VisitControl::Continue
}

// -------------------- Ergonomic Conversions --------------------

impl From<CommonTableExpressionNode> for WithNode {
    fn from(expression: CommonTableExpressionNode) -> Self {
        Self {
            expressions: vec![expression],
            recursive: None,
        }
    }
}
