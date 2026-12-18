//! Mirrors Kysely's `JSONPathNode`.

use crate::node::expression::walk_operator;
use crate::node::json::walk_json_path_leg;
use crate::node::{JSONPathLegNode, OperatorNode};

use crate::node::OperationNode;

use crate::node::visitor::{OperationNodeVisitor, VisitControl};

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

pub(crate) fn walk_json_path<V: OperationNodeVisitor + ?Sized>(
    visitor: &mut V,
    node: &JSONPathNode,
) -> VisitControl {
    match visitor.visit_json_path(node) {
        VisitControl::Break => return VisitControl::Break,
        VisitControl::SkipChildren => return VisitControl::Continue,
        VisitControl::Continue => {}
    }
    if let Some(child) = &node.in_operator
        && let VisitControl::Break = walk_operator(visitor, child)
    {
        return VisitControl::Break;
    }
    for child in &node.path_legs {
        if let VisitControl::Break = walk_json_path_leg(visitor, child) {
            return VisitControl::Break;
        }
    }
    VisitControl::Continue
}
