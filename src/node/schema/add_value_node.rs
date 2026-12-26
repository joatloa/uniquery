//! Mirrors Kysely's `AddValueNode`.

use crate::node::{
    OperationNode, ValueNode,
    visitor::{OperationNodeVisitor, OperationNodeWalk, VisitControl},
};

#[derive(Debug, Clone, PartialEq)]
pub struct AddValueNode {
    pub value: ValueNode,
    pub if_not_exists: Option<bool>,
    pub neighbor_value: Option<ValueNode>,
    pub is_before: Option<bool>,
}

impl From<AddValueNode> for OperationNode {
    fn from(node: AddValueNode) -> Self {
        Self::AddValueNode(node)
    }
}

impl OperationNodeWalk for AddValueNode {
    fn walk<V: OperationNodeVisitor + ?Sized>(&self, visitor: &mut V) -> VisitControl {
        match visitor.visit_add_value(self) {
            VisitControl::Break => return VisitControl::Break,
            VisitControl::SkipChildren => return VisitControl::Continue,
            VisitControl::Continue => {}
        }
        if let VisitControl::Break = OperationNodeWalk::walk(&self.value, visitor) {
            return VisitControl::Break;
        }
        if let Some(child) = &self.neighbor_value
            && let VisitControl::Break = OperationNodeWalk::walk(child, visitor)
        {
            return VisitControl::Break;
        }
        VisitControl::Continue
    }
}
