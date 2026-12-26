//! Mirrors Kysely's `ValuesNode`.

use crate::node::{
    OperationNode, ValuesItemNode,
    visitor::{OperationNodeVisitor, OperationNodeWalk, VisitControl},
};

#[derive(Debug, Clone, PartialEq)]
pub struct ValuesNode {
    pub values: Vec<ValuesItemNode>,
}

impl From<ValuesNode> for OperationNode {
    fn from(node: ValuesNode) -> Self {
        Self::ValuesNode(node)
    }
}

impl OperationNodeWalk for ValuesNode {
    fn walk<V: OperationNodeVisitor + ?Sized>(&self, visitor: &mut V) -> VisitControl {
        match visitor.visit_values(self) {
            VisitControl::Break => return VisitControl::Break,
            VisitControl::SkipChildren => return VisitControl::Continue,
            VisitControl::Continue => {}
        }
        for child in &self.values {
            if let VisitControl::Break = OperationNodeWalk::walk(child, visitor) {
                return VisitControl::Break;
            }
        }
        VisitControl::Continue
    }
}
