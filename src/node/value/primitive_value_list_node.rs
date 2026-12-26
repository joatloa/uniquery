//! Mirrors Kysely's `PrimitiveValueListNode`.

use crate::node::{
    OperationNode, SqlValue,
    visitor::{OperationNodeVisitor, OperationNodeWalk, VisitControl},
};

#[derive(Debug, Clone, PartialEq)]
pub struct PrimitiveValueListNode {
    pub values: Vec<SqlValue>,
}

impl From<PrimitiveValueListNode> for OperationNode {
    fn from(node: PrimitiveValueListNode) -> Self {
        Self::PrimitiveValueListNode(node)
    }
}

impl OperationNodeWalk for PrimitiveValueListNode {
    fn walk<V: OperationNodeVisitor + ?Sized>(&self, visitor: &mut V) -> VisitControl {
        match visitor.visit_primitive_value_list(self) {
            VisitControl::Break => return VisitControl::Break,
            VisitControl::SkipChildren => return VisitControl::Continue,
            VisitControl::Continue => {}
        }
        VisitControl::Continue
    }
}
