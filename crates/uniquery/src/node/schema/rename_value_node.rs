//! Mirrors Kysely's `RenameValueNode`.

use crate::node::ValueNode;
use crate::node::value::walk_value;

use crate::node::OperationNode;

use crate::node::visitor::{OperationNodeVisitor, VisitControl};

#[derive(Debug, Clone, PartialEq)]
pub struct RenameValueNode {
    pub old_value: ValueNode,
    pub new_value: ValueNode,
}

impl From<RenameValueNode> for OperationNode {
    fn from(node: RenameValueNode) -> Self {
        Self::RenameValueNode(node)
    }
}

pub(crate) fn walk_rename_value<V: OperationNodeVisitor + ?Sized>(
    visitor: &mut V,
    node: &RenameValueNode,
) -> VisitControl {
    match visitor.visit_rename_value(node) {
        VisitControl::Break => return VisitControl::Break,
        VisitControl::SkipChildren => return VisitControl::Continue,
        VisitControl::Continue => {}
    }
    if let VisitControl::Break = walk_value(visitor, &node.old_value) {
        return VisitControl::Break;
    }
    if let VisitControl::Break = walk_value(visitor, &node.new_value) {
        return VisitControl::Break;
    }
    VisitControl::Continue
}
