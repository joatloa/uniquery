//! Mirrors Kysely's `JsonTraversalNode` union type.

use crate::node::json::{walk_json_operator_chain, walk_json_path};
use crate::node::{JSONOperatorChainNode, JSONPathNode};

use crate::node::visitor::{OperationNodeVisitor, VisitControl};

#[derive(Debug, Clone, PartialEq)]
#[allow(clippy::enum_variant_names, clippy::large_enum_variant)]
pub enum JsonTraversalNode {
    Path(JSONPathNode),
    OperatorChain(JSONOperatorChainNode),
}

pub(crate) fn walk_json_traversal<V: OperationNodeVisitor + ?Sized>(
    visitor: &mut V,
    node: &JsonTraversalNode,
) -> VisitControl {
    match node {
        JsonTraversalNode::Path(child) => walk_json_path(visitor, child),
        JsonTraversalNode::OperatorChain(child) => walk_json_operator_chain(visitor, child),
    }
}
