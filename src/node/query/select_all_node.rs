//! Mirrors Kysely's `SelectAllNode`.

use crate::node::{
    OperationNode,
    visitor::{OperationNodeVisitor, OperationNodeWalk, VisitControl},
};

#[derive(Debug, Clone, PartialEq)]
pub struct SelectAllNode;

impl From<SelectAllNode> for OperationNode {
    fn from(node: SelectAllNode) -> Self {
        Self::SelectAllNode(node)
    }
}

impl OperationNodeWalk for SelectAllNode {
    fn walk<V: OperationNodeVisitor + ?Sized>(&self, visitor: &mut V) -> VisitControl {
        match visitor.visit_select_all(self) {
            VisitControl::Break => return VisitControl::Break,
            VisitControl::SkipChildren => return VisitControl::Continue,
            VisitControl::Continue => {}
        }
        VisitControl::Continue
    }
}
