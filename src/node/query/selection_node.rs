//! Mirrors Kysely's `SelectionNode`.

use crate::node::{
    AliasNode, ColumnNode, OperationNode, ReferenceNode, SelectionExpressionNode,
    query::walk_selection_expression,
    visitor::{OperationNodeVisitor, VisitControl},
};

#[derive(Debug, Clone, PartialEq)]
pub struct SelectionNode {
    pub selection: SelectionExpressionNode,
}

impl From<SelectionNode> for OperationNode {
    fn from(node: SelectionNode) -> Self {
        Self::SelectionNode(node)
    }
}

pub(crate) fn walk_selection<V: OperationNodeVisitor + ?Sized>(
    visitor: &mut V,
    node: &SelectionNode,
) -> VisitControl {
    match visitor.visit_selection(node) {
        VisitControl::Break => return VisitControl::Break,
        VisitControl::SkipChildren => return VisitControl::Continue,
        VisitControl::Continue => {}
    }
    if let VisitControl::Break = walk_selection_expression(visitor, &node.selection) {
        return VisitControl::Break;
    }
    VisitControl::Continue
}

// -------------------- Ergonomic Conversions --------------------

impl From<ReferenceNode> for SelectionNode {
    fn from(value: ReferenceNode) -> Self {
        Self {
            selection: SelectionExpressionNode::Reference(value),
        }
    }
}

impl From<ColumnNode> for SelectionNode {
    fn from(value: ColumnNode) -> Self {
        Self {
            selection: SelectionExpressionNode::Column(value),
        }
    }
}

impl From<&str> for SelectionNode {
    fn from(value: &str) -> Self {
        ReferenceNode::from(value).into()
    }
}

impl From<String> for SelectionNode {
    fn from(value: String) -> Self {
        ReferenceNode::from(value).into()
    }
}

impl From<&String> for SelectionNode {
    fn from(value: &String) -> Self {
        Self::from(value.as_str())
    }
}

impl From<AliasNode> for SelectionNode {
    fn from(value: AliasNode) -> Self {
        Self {
            selection: SelectionExpressionNode::Alias(value),
        }
    }
}
