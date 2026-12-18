//! Mirrors Kysely's `SelectionExpressionNode` union type.

use crate::node::common::walk_alias;
use crate::node::query::walk_select_all;
use crate::node::reference::{walk_column, walk_reference};
use crate::node::{AliasNode, ColumnNode, ReferenceNode, SelectAllNode};

use crate::node::visitor::{OperationNodeVisitor, VisitControl};

#[derive(Debug, Clone, PartialEq)]
#[allow(clippy::enum_variant_names, clippy::large_enum_variant)]
pub enum SelectionExpressionNode {
    Column(ColumnNode),
    Reference(ReferenceNode),
    Alias(AliasNode),
    SelectAll(SelectAllNode),
}

pub(crate) fn walk_selection_expression<V: OperationNodeVisitor + ?Sized>(
    visitor: &mut V,
    node: &SelectionExpressionNode,
) -> VisitControl {
    match node {
        SelectionExpressionNode::Column(child) => walk_column(visitor, child),
        SelectionExpressionNode::Reference(child) => walk_reference(visitor, child),
        SelectionExpressionNode::Alias(child) => walk_alias(visitor, child),
        SelectionExpressionNode::SelectAll(child) => walk_select_all(visitor, child),
    }
}
