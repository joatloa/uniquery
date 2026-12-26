//! Mirrors Kysely's `DefaultValueNode`.

use crate::node::{
    OperationNode,
    visitor::{OperationNodeVisitor, OperationNodeWalk, VisitControl},
};

#[derive(Debug, Clone, PartialEq)]
pub struct DefaultValueNode {
    pub default_value: Box<OperationNode>,
}

impl From<DefaultValueNode> for OperationNode {
    fn from(node: DefaultValueNode) -> Self {
        Self::DefaultValueNode(node)
    }
}

impl OperationNodeWalk for DefaultValueNode {
    fn walk<V: OperationNodeVisitor + ?Sized>(&self, visitor: &mut V) -> VisitControl {
        match visitor.visit_default_value(self) {
            VisitControl::Break => return VisitControl::Break,
            VisitControl::SkipChildren => return VisitControl::Continue,
            VisitControl::Continue => {}
        }
        if let VisitControl::Break = OperationNodeWalk::walk(self.default_value.as_ref(), visitor) {
            return VisitControl::Break;
        }
        VisitControl::Continue
    }
}
