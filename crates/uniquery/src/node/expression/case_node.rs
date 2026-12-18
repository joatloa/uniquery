//! Mirrors Kysely's `CaseNode`.

use crate::node::WhenNode;
use crate::node::expression::walk_when;

use crate::node::OperationNode;
use crate::node::visitor::walk_operation_node_at;
use crate::node::visitor::{OperationNodeVisitor, VisitControl};

#[derive(Debug, Clone, PartialEq)]
pub struct CaseNode {
    pub value: Option<Box<OperationNode>>,
    pub when: Option<Vec<WhenNode>>,
    pub else_result: Option<Box<OperationNode>>,
    pub is_statement: Option<bool>,
}

impl From<CaseNode> for OperationNode {
    fn from(node: CaseNode) -> Self {
        Self::CaseNode(node)
    }
}

pub(crate) fn walk_case<V: OperationNodeVisitor + ?Sized>(
    visitor: &mut V,
    node: &CaseNode,
) -> VisitControl {
    match visitor.visit_case(node) {
        VisitControl::Break => return VisitControl::Break,
        VisitControl::SkipChildren => return VisitControl::Continue,
        VisitControl::Continue => {}
    }
    if let Some(child) = &node.value
        && let VisitControl::Break = walk_operation_node_at(visitor, child.as_ref())
    {
        return VisitControl::Break;
    }
    if let Some(children) = &node.when {
        for child in children {
            if let VisitControl::Break = walk_when(visitor, child) {
                return VisitControl::Break;
            }
        }
    }
    if let Some(child) = &node.else_result
        && let VisitControl::Break = walk_operation_node_at(visitor, child.as_ref())
    {
        return VisitControl::Break;
    }
    VisitControl::Continue
}
