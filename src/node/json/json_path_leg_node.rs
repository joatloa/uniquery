//! Mirrors Kysely's `JSONPathLegNode`.

use crate::node::{
    JsonPathLegType, JsonPathLegValue, OperationNode,
    visitor::{OperationNodeVisitor, OperationNodeWalk, VisitControl},
};

#[derive(Debug, Clone, PartialEq)]
pub struct JSONPathLegNode {
    pub leg_type: JsonPathLegType,
    pub value: JsonPathLegValue,
}

impl From<JSONPathLegNode> for OperationNode {
    fn from(node: JSONPathLegNode) -> Self {
        Self::JSONPathLegNode(node)
    }
}

impl OperationNodeWalk for JSONPathLegNode {
    fn walk<V: OperationNodeVisitor + ?Sized>(&self, visitor: &mut V) -> VisitControl {
        match visitor.visit_json_path_leg(self) {
            VisitControl::Break => return VisitControl::Break,
            VisitControl::SkipChildren => return VisitControl::Continue,
            VisitControl::Continue => {}
        }
        VisitControl::Continue
    }
}
