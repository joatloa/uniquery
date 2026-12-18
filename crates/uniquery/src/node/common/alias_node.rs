//! Mirrors Kysely's `AliasNode`.

use crate::node::OperationNode;
use crate::node::visitor::walk_operation_node_at;
use crate::node::visitor::{OperationNodeVisitor, VisitControl};

#[derive(Debug, Clone, PartialEq)]
pub struct AliasNode {
    pub node: Box<OperationNode>,
    pub alias: Box<OperationNode>,
}

impl From<AliasNode> for OperationNode {
    fn from(node: AliasNode) -> Self {
        Self::AliasNode(node)
    }
}

pub(crate) fn walk_alias<V: OperationNodeVisitor + ?Sized>(
    visitor: &mut V,
    node: &AliasNode,
) -> VisitControl {
    match visitor.visit_alias(node) {
        VisitControl::Break => return VisitControl::Break,
        VisitControl::SkipChildren => return VisitControl::Continue,
        VisitControl::Continue => {}
    }
    if let VisitControl::Break = walk_operation_node_at(visitor, node.node.as_ref()) {
        return VisitControl::Break;
    }
    if let VisitControl::Break = walk_operation_node_at(visitor, node.alias.as_ref()) {
        return VisitControl::Break;
    }
    VisitControl::Continue
}
