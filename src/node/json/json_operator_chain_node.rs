//! Mirrors Kysely's `JSONOperatorChainNode`.

use crate::node::{
    OperationNode, OperatorNode, ValueNode,
    visitor::{OperationNodeVisitor, OperationNodeWalk, VisitControl},
};

#[derive(Debug, Clone, PartialEq)]
pub struct JSONOperatorChainNode {
    pub operator: OperatorNode,
    pub values: Vec<ValueNode>,
}

impl From<JSONOperatorChainNode> for OperationNode {
    fn from(node: JSONOperatorChainNode) -> Self {
        Self::JSONOperatorChainNode(node)
    }
}

impl OperationNodeWalk for JSONOperatorChainNode {
    fn walk<V: OperationNodeVisitor + ?Sized>(&self, visitor: &mut V) -> VisitControl {
        match visitor.visit_json_operator_chain(self) {
            VisitControl::Break => return VisitControl::Break,
            VisitControl::SkipChildren => return VisitControl::Continue,
            VisitControl::Continue => {}
        }
        if let VisitControl::Break = OperationNodeWalk::walk(&self.operator, visitor) {
            return VisitControl::Break;
        }
        for child in &self.values {
            if let VisitControl::Break = OperationNodeWalk::walk(child, visitor) {
                return VisitControl::Break;
            }
        }
        VisitControl::Continue
    }
}
