//! Mirrors Kysely's `LimitNode`.

use crate::node::{
    OperationNode,
    visitor::{OperationNodeVisitor, OperationNodeWalk, VisitControl},
};

#[derive(Debug, Clone, PartialEq)]
pub struct LimitNode {
    pub limit: Box<OperationNode>,
}

impl From<LimitNode> for OperationNode {
    fn from(node: LimitNode) -> Self {
        Self::LimitNode(node)
    }
}

impl OperationNodeWalk for LimitNode {
    fn walk<V: OperationNodeVisitor + ?Sized>(&self, visitor: &mut V) -> VisitControl {
        match visitor.visit_limit(self) {
            VisitControl::Break => return VisitControl::Break,
            VisitControl::SkipChildren => return VisitControl::Continue,
            VisitControl::Continue => {}
        }
        if let VisitControl::Break = OperationNodeWalk::walk(self.limit.as_ref(), visitor) {
            return VisitControl::Break;
        }
        VisitControl::Continue
    }
}
