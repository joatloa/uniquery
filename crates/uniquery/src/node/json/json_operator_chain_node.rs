//! Mirrors Kysely's `JSONOperatorChainNode`.

use crate::node::expression::walk_operator;
use crate::node::value::walk_value;
use crate::node::{OperatorNode, ValueNode};

use crate::node::OperationNode;

use crate::node::visitor::{OperationNodeVisitor, VisitControl};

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

pub(crate) fn walk_json_operator_chain<V: OperationNodeVisitor + ?Sized>(
    visitor: &mut V,
    node: &JSONOperatorChainNode,
) -> VisitControl {
    match visitor.visit_json_operator_chain(node) {
        VisitControl::Break => return VisitControl::Break,
        VisitControl::SkipChildren => return VisitControl::Continue,
        VisitControl::Continue => {}
    }
    if let VisitControl::Break = walk_operator(visitor, &node.operator) {
        return VisitControl::Break;
    }
    for child in &node.values {
        if let VisitControl::Break = walk_value(visitor, child) {
            return VisitControl::Break;
        }
    }
    VisitControl::Continue
}
