//! Mirrors Kysely's `JSONPathLegNode`.

use crate::node::{JsonPathLegType, JsonPathLegValue};

use crate::node::OperationNode;

use crate::node::visitor::{OperationNodeVisitor, VisitControl};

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

pub(crate) fn walk_json_path_leg<V: OperationNodeVisitor + ?Sized>(
    visitor: &mut V,
    node: &JSONPathLegNode,
) -> VisitControl {
    match visitor.visit_json_path_leg(node) {
        VisitControl::Break => return VisitControl::Break,
        VisitControl::SkipChildren => return VisitControl::Continue,
        VisitControl::Continue => {}
    }
    VisitControl::Continue
}
