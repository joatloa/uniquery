//! Mirrors Kysely's `DefaultInsertValueNode`.

use crate::node::{
    OperationNode,
    visitor::{OperationNodeVisitor, OperationNodeWalk, VisitControl},
};

#[derive(Debug, Clone, PartialEq)]
pub struct DefaultInsertValueNode;

impl From<DefaultInsertValueNode> for OperationNode {
    fn from(node: DefaultInsertValueNode) -> Self {
        Self::DefaultInsertValueNode(node)
    }
}

impl OperationNodeWalk for DefaultInsertValueNode {
    fn walk<V: OperationNodeVisitor + ?Sized>(&self, visitor: &mut V) -> VisitControl {
        match visitor.visit_default_insert_value(self) {
            VisitControl::Break => return VisitControl::Break,
            VisitControl::SkipChildren => return VisitControl::Continue,
            VisitControl::Continue => {}
        }
        VisitControl::Continue
    }
}
