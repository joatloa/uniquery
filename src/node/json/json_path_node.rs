//! Mirrors Kysely's `JSONPathNode`.

use crate::node::{
    JSONPathLegNode, OperationNode, OperatorNode,
    visitor::{OperationNodeVisitor, OperationNodeWalk, VisitControl},
};

#[derive(Debug, Clone, PartialEq)]
pub struct JSONPathNode {
    pub in_operator: Option<OperatorNode>,
    pub path_legs: Vec<JSONPathLegNode>,
}

impl From<JSONPathNode> for OperationNode {
    fn from(node: JSONPathNode) -> Self {
        Self::JSONPathNode(node)
    }
}

impl OperationNodeWalk for JSONPathNode {
    fn walk<V: OperationNodeVisitor + ?Sized>(&self, visitor: &mut V) -> VisitControl {
        match visitor.visit_json_path(self) {
            VisitControl::Break => return VisitControl::Break,
            VisitControl::SkipChildren => return VisitControl::Continue,
            VisitControl::Continue => {}
        }
        if let Some(child) = &self.in_operator
            && let VisitControl::Break = OperationNodeWalk::walk(child, visitor)
        {
            return VisitControl::Break;
        }
        for child in &self.path_legs {
            if let VisitControl::Break = OperationNodeWalk::walk(child, visitor) {
                return VisitControl::Break;
            }
        }
        VisitControl::Continue
    }
}
