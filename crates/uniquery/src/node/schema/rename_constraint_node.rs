//! Mirrors Kysely's `RenameConstraintNode`.

use crate::node::IdentifierNode;
use crate::node::identifier::walk_identifier;

use crate::node::OperationNode;

use crate::node::visitor::{OperationNodeVisitor, VisitControl};

#[derive(Debug, Clone, PartialEq)]
pub struct RenameConstraintNode {
    pub old_name: IdentifierNode,
    pub new_name: IdentifierNode,
}

impl From<RenameConstraintNode> for OperationNode {
    fn from(node: RenameConstraintNode) -> Self {
        Self::RenameConstraintNode(node)
    }
}

pub(crate) fn walk_rename_constraint<V: OperationNodeVisitor + ?Sized>(
    visitor: &mut V,
    node: &RenameConstraintNode,
) -> VisitControl {
    match visitor.visit_rename_constraint(node) {
        VisitControl::Break => return VisitControl::Break,
        VisitControl::SkipChildren => return VisitControl::Continue,
        VisitControl::Continue => {}
    }
    if let VisitControl::Break = walk_identifier(visitor, &node.old_name) {
        return VisitControl::Break;
    }
    if let VisitControl::Break = walk_identifier(visitor, &node.new_name) {
        return VisitControl::Break;
    }
    VisitControl::Continue
}
