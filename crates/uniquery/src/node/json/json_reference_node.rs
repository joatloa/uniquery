//! Mirrors Kysely's `JSONReferenceNode`.

use crate::node::json::walk_json_traversal;
use crate::node::reference::walk_reference;
use crate::node::{JsonTraversalNode, ReferenceNode};

use crate::node::OperationNode;

use crate::node::visitor::{OperationNodeVisitor, VisitControl};

#[derive(Debug, Clone, PartialEq)]
pub struct JSONReferenceNode {
    pub reference: ReferenceNode,
    pub traversal: JsonTraversalNode,
}

impl From<JSONReferenceNode> for OperationNode {
    fn from(node: JSONReferenceNode) -> Self {
        Self::JSONReferenceNode(node)
    }
}

pub(crate) fn walk_json_reference<V: OperationNodeVisitor + ?Sized>(
    visitor: &mut V,
    node: &JSONReferenceNode,
) -> VisitControl {
    match visitor.visit_json_reference(node) {
        VisitControl::Break => return VisitControl::Break,
        VisitControl::SkipChildren => return VisitControl::Continue,
        VisitControl::Continue => {}
    }
    if let VisitControl::Break = walk_reference(visitor, &node.reference) {
        return VisitControl::Break;
    }
    if let VisitControl::Break = walk_json_traversal(visitor, &node.traversal) {
        return VisitControl::Break;
    }
    VisitControl::Continue
}
