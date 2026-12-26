//! Mirrors Kysely's `SimpleReferenceExpressionNode` union type.

use crate::node::{
    ColumnNode, OperationNode, ReferenceNode,
    visitor::{OperationNodeVisitor, OperationNodeWalk, VisitControl},
};

#[derive(Debug, Clone, PartialEq)]
#[allow(clippy::enum_variant_names, clippy::large_enum_variant)]
pub enum SimpleReferenceExpressionNode {
    Column(ColumnNode),
    Reference(ReferenceNode),
    Expression(Box<OperationNode>),
}

impl OperationNodeWalk for SimpleReferenceExpressionNode {
    fn walk<V: OperationNodeVisitor + ?Sized>(&self, visitor: &mut V) -> VisitControl {
        match self {
            SimpleReferenceExpressionNode::Column(child) => OperationNodeWalk::walk(child, visitor),
            SimpleReferenceExpressionNode::Reference(child) => {
                OperationNodeWalk::walk(child, visitor)
            }
            SimpleReferenceExpressionNode::Expression(child) => {
                OperationNodeWalk::walk(child.as_ref(), visitor)
            }
        }
    }
}
