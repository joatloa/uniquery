//! Mirrors Kysely's `CheckConstraintNode`.

use crate::node::IdentifierNode;
use crate::node::OperationNode;
use crate::node::identifier::walk_identifier;

use crate::node::visitor::walk_operation_node_at;
use crate::node::visitor::{OperationNodeVisitor, VisitControl};

#[derive(Debug, Clone, PartialEq)]
pub struct CheckConstraintNode {
    pub expression: Box<OperationNode>,
    pub name: Option<IdentifierNode>,
}

impl From<CheckConstraintNode> for OperationNode {
    fn from(node: CheckConstraintNode) -> Self {
        Self::CheckConstraintNode(node)
    }
}

pub(crate) fn walk_check_constraint<V: OperationNodeVisitor + ?Sized>(
    visitor: &mut V,
    node: &CheckConstraintNode,
) -> VisitControl {
    match visitor.visit_check_constraint(node) {
        VisitControl::Break => return VisitControl::Break,
        VisitControl::SkipChildren => return VisitControl::Continue,
        VisitControl::Continue => {}
    }
    if let VisitControl::Break = walk_operation_node_at(visitor, node.expression.as_ref()) {
        return VisitControl::Break;
    }
    if let Some(child) = &node.name
        && let VisitControl::Break = walk_identifier(visitor, child)
    {
        return VisitControl::Break;
    }
    VisitControl::Continue
}
