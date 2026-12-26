//! Mirrors Kysely's `FromNode`.

use crate::node::{
    OperationNode,
    visitor::{OperationNodeVisitor, OperationNodeWalk, VisitControl},
};

#[derive(Debug, Clone, PartialEq)]
pub struct FromNode {
    pub froms: Vec<OperationNode>,
}

impl From<FromNode> for OperationNode {
    fn from(node: FromNode) -> Self {
        Self::FromNode(node)
    }
}

impl OperationNodeWalk for FromNode {
    fn walk<V: OperationNodeVisitor + ?Sized>(&self, visitor: &mut V) -> VisitControl {
        match visitor.visit_from(self) {
            VisitControl::Break => return VisitControl::Break,
            VisitControl::SkipChildren => return VisitControl::Continue,
            VisitControl::Continue => {}
        }
        for child in &self.froms {
            if let VisitControl::Break = OperationNodeWalk::walk(child, visitor) {
                return VisitControl::Break;
            }
        }
        VisitControl::Continue
    }
}
