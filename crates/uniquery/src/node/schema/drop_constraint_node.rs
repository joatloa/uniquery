//! Mirrors Kysely's `DropConstraintNode`.

use crate::node::identifier::walk_identifier;
use crate::node::{DropConstraintModifier, IdentifierNode};

use crate::node::OperationNode;

use crate::node::visitor::{OperationNodeVisitor, VisitControl};

#[derive(Debug, Clone, PartialEq)]
pub struct DropConstraintNode {
    pub constraint_name: IdentifierNode,
    pub if_exists: Option<bool>,
    pub modifier: Option<DropConstraintModifier>,
}

impl From<DropConstraintNode> for OperationNode {
    fn from(node: DropConstraintNode) -> Self {
        Self::DropConstraintNode(node)
    }
}

pub(crate) fn walk_drop_constraint<V: OperationNodeVisitor + ?Sized>(
    visitor: &mut V,
    node: &DropConstraintNode,
) -> VisitControl {
    match visitor.visit_drop_constraint(node) {
        VisitControl::Break => return VisitControl::Break,
        VisitControl::SkipChildren => return VisitControl::Continue,
        VisitControl::Continue => {}
    }
    if let VisitControl::Break = walk_identifier(visitor, &node.constraint_name) {
        return VisitControl::Break;
    }
    VisitControl::Continue
}
