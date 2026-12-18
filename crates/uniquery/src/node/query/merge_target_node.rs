//! Mirrors Kysely's `MergeTargetNode` union type.

use crate::node::common::walk_alias;
use crate::node::reference::walk_table;
use crate::node::{AliasNode, TableNode};

use crate::node::visitor::{OperationNodeVisitor, VisitControl};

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
