//! Mirrors Kysely's `CreateViewAsNode` union type.

use crate::node::{
    RawNode, SelectQueryNode,
    visitor::{OperationNodeVisitor, OperationNodeWalk, VisitControl},
};

#[derive(Debug, Clone, PartialEq)]
#[allow(clippy::enum_variant_names, clippy::large_enum_variant)]
pub enum CreateViewAsNode {
    SelectQuery(SelectQueryNode),
    Raw(RawNode),
}

impl OperationNodeWalk for CreateViewAsNode {
    fn walk<V: OperationNodeVisitor + ?Sized>(&self, visitor: &mut V) -> VisitControl {
        match self {
            CreateViewAsNode::SelectQuery(child) => OperationNodeWalk::walk(child, visitor),
            CreateViewAsNode::Raw(child) => OperationNodeWalk::walk(child, visitor),
        }
    }
}
