//! Mirrors Kysely's `ReferenceColumnNode` union type.

use crate::node::query::walk_select_all;
use crate::node::reference::walk_column;
use crate::node::{ColumnNode, SelectAllNode};

use crate::node::visitor::{OperationNodeVisitor, VisitControl};

#[derive(Debug, Clone, PartialEq)]
#[allow(clippy::enum_variant_names, clippy::large_enum_variant)]
pub enum ReferenceColumnNode {
    Column(ColumnNode),
    SelectAll(SelectAllNode),
}

pub(crate) fn walk_reference_column<V: OperationNodeVisitor + ?Sized>(
    visitor: &mut V,
    node: &ReferenceColumnNode,
) -> VisitControl {
    match node {
        ReferenceColumnNode::Column(child) => walk_column(visitor, child),
        ReferenceColumnNode::SelectAll(child) => walk_select_all(visitor, child),
    }
}
