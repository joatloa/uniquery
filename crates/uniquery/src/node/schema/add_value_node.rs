//! Mirrors Kysely's `AddValueNode`.

use crate::node::ValueNode;
use crate::node::value::walk_value;

use crate::node::OperationNode;

use crate::node::visitor::{OperationNodeVisitor, VisitControl};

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

pub(crate) fn walk_add_value<V: OperationNodeVisitor + ?Sized>(
    visitor: &mut V,
    node: &AddValueNode,
) -> VisitControl {
    match visitor.visit_add_value(node) {
        VisitControl::Break => return VisitControl::Break,
        VisitControl::SkipChildren => return VisitControl::Continue,
        VisitControl::Continue => {}
    }
    if let VisitControl::Break = walk_value(visitor, &node.value) {
        return VisitControl::Break;
    }
    if let Some(child) = &node.neighbor_value
        && let VisitControl::Break = walk_value(visitor, child)
    {
        return VisitControl::Break;
    }
    VisitControl::Continue
}
