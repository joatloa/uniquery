//! Mirrors Kysely's `MergeTargetNode` union type.

use crate::node::{
    AliasNode, TableNode,
    common::walk_alias,
    reference::walk_table,
    visitor::{OperationNodeVisitor, VisitControl},
};

#[derive(Debug, Clone, PartialEq)]
#[allow(clippy::enum_variant_names, clippy::large_enum_variant)]
pub enum MergeTargetNode {
    Table(TableNode),
    Alias(AliasNode),
}

pub(crate) fn walk_merge_target<V: OperationNodeVisitor + ?Sized>(
    visitor: &mut V,
    node: &MergeTargetNode,
) -> VisitControl {
    match node {
        MergeTargetNode::Table(child) => walk_table(visitor, child),
        MergeTargetNode::Alias(child) => walk_alias(visitor, child),
    }
}

// -------------------- Ergonomic Conversions --------------------

impl From<&str> for MergeTargetNode {
    fn from(table: &str) -> Self {
        Self::Table(TableNode::from(table))
    }
}
impl From<String> for MergeTargetNode {
    fn from(table: String) -> Self {
        Self::Table(TableNode::from(table))
    }
}
impl From<TableNode> for MergeTargetNode {
    fn from(table: TableNode) -> Self {
        Self::Table(table)
    }
}
