//! Mirrors Kysely's `JSONReferenceNode`.

use crate::node::{
    JsonTraversalNode, OperationNode, ReferenceNode,
    visitor::{OperationNodeVisitor, OperationNodeWalk, VisitControl},
};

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

impl OperationNodeWalk for JSONReferenceNode {
    fn walk<V: OperationNodeVisitor + ?Sized>(&self, visitor: &mut V) -> VisitControl {
        match visitor.visit_json_reference(self) {
            VisitControl::Break => return VisitControl::Break,
            VisitControl::SkipChildren => return VisitControl::Continue,
            VisitControl::Continue => {}
        }
        if let VisitControl::Break = OperationNodeWalk::walk(&self.reference, visitor) {
            return VisitControl::Break;
        }
        if let VisitControl::Break = OperationNodeWalk::walk(&self.traversal, visitor) {
            return VisitControl::Break;
        }
        VisitControl::Continue
    }
}
