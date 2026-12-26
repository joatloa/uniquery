//! Mirrors Kysely's `RenameValueNode`.

use crate::node::{
    OperationNode, ValueNode,
    visitor::{OperationNodeVisitor, OperationNodeWalk, VisitControl},
};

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

impl OperationNodeWalk for RenameValueNode {
    fn walk<V: OperationNodeVisitor + ?Sized>(&self, visitor: &mut V) -> VisitControl {
        match visitor.visit_rename_value(self) {
            VisitControl::Break => return VisitControl::Break,
            VisitControl::SkipChildren => return VisitControl::Continue,
            VisitControl::Continue => {}
        }
        if let VisitControl::Break = OperationNodeWalk::walk(&self.old_value, visitor) {
            return VisitControl::Break;
        }
        if let VisitControl::Break = OperationNodeWalk::walk(&self.new_value, visitor) {
            return VisitControl::Break;
        }
        VisitControl::Continue
    }
}
