//! Mirrors Kysely's `JsonTraversalNode` union type.

use crate::node::{
    JSONOperatorChainNode, JSONPathNode,
    visitor::{OperationNodeVisitor, OperationNodeWalk, VisitControl},
};

#[derive(Debug, Clone, PartialEq)]
#[allow(clippy::enum_variant_names, clippy::large_enum_variant)]
pub enum JsonTraversalNode {
    Path(JSONPathNode),
    OperatorChain(JSONOperatorChainNode),
}

impl OperationNodeWalk for JsonTraversalNode {
    fn walk<V: OperationNodeVisitor + ?Sized>(&self, visitor: &mut V) -> VisitControl {
        match self {
            JsonTraversalNode::Path(child) => OperationNodeWalk::walk(child, visitor),
            JsonTraversalNode::OperatorChain(child) => OperationNodeWalk::walk(child, visitor),
        }
    }
}
