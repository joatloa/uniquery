//! Mirrors Kysely's `CommonTableExpressionNode`.

use crate::node::{
    CommonTableExpressionNameNode, OperationNode,
    query::walk_common_table_expression_name,
    visitor::{OperationNodeVisitor, VisitControl, walk_operation_node_at},
};

#[derive(Debug, Clone, PartialEq)]
pub struct CommonTableExpressionNode {
    pub name: CommonTableExpressionNameNode,
    pub materialized: Option<bool>,
    pub expression: Box<OperationNode>,
}

impl From<CommonTableExpressionNode> for OperationNode {
    fn from(node: CommonTableExpressionNode) -> Self {
        Self::CommonTableExpressionNode(node)
    }
}

pub(crate) fn walk_common_table_expression<V: OperationNodeVisitor + ?Sized>(
    visitor: &mut V,
    node: &CommonTableExpressionNode,
) -> VisitControl {
    match visitor.visit_common_table_expression(node) {
        VisitControl::Break => return VisitControl::Break,
        VisitControl::SkipChildren => return VisitControl::Continue,
        VisitControl::Continue => {}
    }
    if let VisitControl::Break = walk_common_table_expression_name(visitor, &node.name) {
        return VisitControl::Break;
    }
    if let VisitControl::Break = walk_operation_node_at(visitor, node.expression.as_ref()) {
        return VisitControl::Break;
    }
    VisitControl::Continue
}
