//! Mirrors Kysely's `AddConstraintNode`.

use crate::node::ConstraintNode;
use crate::node::schema::walk_constraint;

use crate::node::OperationNode;

use crate::node::visitor::{OperationNodeVisitor, VisitControl};

#[derive(Debug, Clone, PartialEq)]
pub struct AddConstraintNode {
    pub constraint: ConstraintNode,
}

impl From<AddConstraintNode> for OperationNode {
    fn from(node: AddConstraintNode) -> Self {
        Self::AddConstraintNode(node)
    }
}

pub(crate) fn walk_add_constraint<V: OperationNodeVisitor + ?Sized>(
    visitor: &mut V,
    node: &AddConstraintNode,
) -> VisitControl {
    match visitor.visit_add_constraint(node) {
        VisitControl::Break => return VisitControl::Break,
        VisitControl::SkipChildren => return VisitControl::Continue,
        VisitControl::Continue => {}
    }
    if let VisitControl::Break = walk_constraint(visitor, &node.constraint) {
        return VisitControl::Break;
    }
    VisitControl::Continue
}
