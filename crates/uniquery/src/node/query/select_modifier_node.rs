//! Mirrors Kysely's `SelectModifierNode`.

use crate::node::SelectModifier;

use crate::node::OperationNode;
use crate::node::visitor::walk_operation_node_at;
use crate::node::visitor::{OperationNodeVisitor, VisitControl};

#[derive(Debug, Clone, PartialEq)]
pub struct SelectModifierNode {
    pub modifier: Option<SelectModifier>,
    pub raw_modifier: Option<Box<OperationNode>>,
    pub of: Option<Vec<OperationNode>>,
}

impl From<SelectModifierNode> for OperationNode {
    fn from(node: SelectModifierNode) -> Self {
        Self::SelectModifierNode(node)
    }
}

pub(crate) fn walk_select_modifier<V: OperationNodeVisitor + ?Sized>(
    visitor: &mut V,
    node: &SelectModifierNode,
) -> VisitControl {
    match visitor.visit_select_modifier(node) {
        VisitControl::Break => return VisitControl::Break,
        VisitControl::SkipChildren => return VisitControl::Continue,
        VisitControl::Continue => {}
    }
    if let Some(child) = &node.raw_modifier
        && let VisitControl::Break = walk_operation_node_at(visitor, child.as_ref())
    {
        return VisitControl::Break;
    }
    if let Some(children) = &node.of {
        for child in children {
            if let VisitControl::Break = walk_operation_node_at(visitor, child) {
                return VisitControl::Break;
            }
        }
    }
    VisitControl::Continue
}
