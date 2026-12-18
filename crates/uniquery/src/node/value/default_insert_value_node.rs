//! Mirrors Kysely's `DefaultInsertValueNode`.

use crate::node::OperationNode;
use crate::node::visitor::{OperationNodeVisitor, VisitControl};

#[derive(Debug, Clone, PartialEq)]
pub struct DefaultInsertValueNode;

impl From<DefaultInsertValueNode> for OperationNode {
    fn from(node: DefaultInsertValueNode) -> Self {
        Self::DefaultInsertValueNode(node)
    }
}

pub(crate) fn walk_default_insert_value<V: OperationNodeVisitor + ?Sized>(
    visitor: &mut V,
    node: &DefaultInsertValueNode,
) -> VisitControl {
    match visitor.visit_default_insert_value(node) {
        VisitControl::Break => return VisitControl::Break,
        VisitControl::SkipChildren => return VisitControl::Continue,
        VisitControl::Continue => {}
    }
    VisitControl::Continue
}
