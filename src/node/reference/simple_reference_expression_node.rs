//! Mirrors Kysely's `SimpleReferenceExpressionNode` union type.

use crate::node::{
    ColumnNode, OperationNode, ReferenceNode,
    reference::{walk_column, walk_reference},
    visitor::{OperationNodeVisitor, VisitControl, walk_node_at},
};

#[derive(Debug, Clone, PartialEq)]
#[allow(clippy::enum_variant_names, clippy::large_enum_variant)]
pub enum SimpleReferenceExpressionNode {
    Column(ColumnNode),
    Reference(ReferenceNode),
    Expression(Box<OperationNode>),
}

pub(crate) fn walk_simple_reference_expression<V: OperationNodeVisitor + ?Sized>(
    visitor: &mut V,
    node: &SimpleReferenceExpressionNode,
) -> VisitControl {
    match node {
        SimpleReferenceExpressionNode::Column(child) => walk_column(visitor, child),
        SimpleReferenceExpressionNode::Reference(child) => walk_reference(visitor, child),
        SimpleReferenceExpressionNode::Expression(child) => walk_node_at(visitor, child),
    }
}
