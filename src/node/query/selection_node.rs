//! Mirrors Kysely's `SelectionNode`.

use crate::node::{
    OperationNode, SelectionExpressionNode,
    visitor::{OperationNodeVisitor, OperationNodeWalk, VisitControl},
};

#[derive(Debug, Clone, PartialEq)]
pub struct SelectionNode {
    pub selection: SelectionExpressionNode,
}

impl From<SelectionNode> for OperationNode {
    fn from(node: SelectionNode) -> Self {
        Self::SelectionNode(node)
    }
}

impl OperationNodeWalk for SelectionNode {
    fn walk<V: OperationNodeVisitor + ?Sized>(&self, visitor: &mut V) -> VisitControl {
        match visitor.visit_selection(self) {
            VisitControl::Break => return VisitControl::Break,
            VisitControl::SkipChildren => return VisitControl::Continue,
            VisitControl::Continue => {}
        }
        if let VisitControl::Break = OperationNodeWalk::walk(&self.selection, visitor) {
            return VisitControl::Break;
        }
        VisitControl::Continue
    }
}
