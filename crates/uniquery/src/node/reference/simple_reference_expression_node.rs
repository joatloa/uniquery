//! Mirrors Kysely's `SimpleReferenceExpressionNode` union type.

use crate::node::reference::{walk_column, walk_reference};
use crate::node::{ColumnNode, ReferenceNode};

use crate::node::visitor::{OperationNodeVisitor, VisitControl};

#[derive(Debug, Clone, PartialEq)]
#[allow(clippy::enum_variant_names, clippy::large_enum_variant)]
pub enum SimpleReferenceExpressionNode {
    Column(ColumnNode),
    Reference(ReferenceNode),
}

pub(crate) fn walk_simple_reference_expression<V: OperationNodeVisitor + ?Sized>(
    visitor: &mut V,
    node: &SimpleReferenceExpressionNode,
) -> VisitControl {
    match node {
        SimpleReferenceExpressionNode::Column(child) => walk_column(visitor, child),
        SimpleReferenceExpressionNode::Reference(child) => walk_reference(visitor, child),
    }
}
