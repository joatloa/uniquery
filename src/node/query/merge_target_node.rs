//! Mirrors Kysely's `MergeTargetNode` union type.

use crate::node::{
    AliasNode, TableNode,
    visitor::{OperationNodeVisitor, OperationNodeWalk, VisitControl},
};

#[derive(Debug, Clone, PartialEq)]
#[allow(clippy::enum_variant_names, clippy::large_enum_variant)]
pub enum MergeTargetNode {
    Table(TableNode),
    Alias(AliasNode),
}

impl From<TableNode> for MergeTargetNode {
    fn from(table: TableNode) -> Self {
        Self::Table(table)
    }
}

impl OperationNodeWalk for MergeTargetNode {
    fn walk<V: OperationNodeVisitor + ?Sized>(&self, visitor: &mut V) -> VisitControl {
        match self {
            MergeTargetNode::Table(child) => OperationNodeWalk::walk(child, visitor),
            MergeTargetNode::Alias(child) => OperationNodeWalk::walk(child, visitor),
        }
    }
}
