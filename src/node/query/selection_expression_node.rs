//! Mirrors Kysely's `SelectionExpressionNode` union type.

use crate::node::{
    AliasNode, ColumnNode, OperationNode, ReferenceNode, SelectAllNode,
    visitor::{OperationNodeVisitor, OperationNodeWalk, VisitControl},
};

#[derive(Debug, Clone, PartialEq)]
#[allow(clippy::enum_variant_names, clippy::large_enum_variant)]
pub enum SelectionExpressionNode {
    Column(ColumnNode),
    Reference(ReferenceNode),
    Alias(AliasNode),
    SelectAll(SelectAllNode),
    Expression(Box<OperationNode>),
}

impl OperationNodeWalk for SelectionExpressionNode {
    fn walk<V: OperationNodeVisitor + ?Sized>(&self, visitor: &mut V) -> VisitControl {
        match self {
            SelectionExpressionNode::Column(child) => OperationNodeWalk::walk(child, visitor),
            SelectionExpressionNode::Reference(child) => OperationNodeWalk::walk(child, visitor),
            SelectionExpressionNode::Alias(child) => OperationNodeWalk::walk(child, visitor),
            SelectionExpressionNode::SelectAll(child) => OperationNodeWalk::walk(child, visitor),
            SelectionExpressionNode::Expression(child) => {
                OperationNodeWalk::walk(child.as_ref(), visitor)
            }
        }
    }
}
