//! Mirrors Kysely's `PrimitiveValueListNode`.

use crate::node::SqlValue;

use crate::node::OperationNode;

use crate::node::visitor::{OperationNodeVisitor, VisitControl};

#[derive(Debug, Clone, PartialEq)]
pub struct PrimitiveValueListNode {
    pub values: Vec<SqlValue>,
}

impl From<PrimitiveValueListNode> for OperationNode {
    fn from(node: PrimitiveValueListNode) -> Self {
        Self::PrimitiveValueListNode(node)
    }
}

pub(crate) fn walk_primitive_value_list<V: OperationNodeVisitor + ?Sized>(
    visitor: &mut V,
    node: &PrimitiveValueListNode,
) -> VisitControl {
    match visitor.visit_primitive_value_list(node) {
        VisitControl::Break => return VisitControl::Break,
        VisitControl::SkipChildren => return VisitControl::Continue,
        VisitControl::Continue => {}
    }
    VisitControl::Continue
}
