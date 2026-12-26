//! Mirrors Kysely's `CastNode`.

use crate::node::{
    OperationNode,
    visitor::{OperationNodeVisitor, OperationNodeWalk, VisitControl},
};

#[derive(Debug, Clone, PartialEq)]
pub struct CastNode {
    pub expression: Box<OperationNode>,
    pub data_type: Box<OperationNode>,
}

impl From<CastNode> for OperationNode {
    fn from(node: CastNode) -> Self {
        Self::CastNode(node)
    }
}

impl OperationNodeWalk for CastNode {
    fn walk<V: OperationNodeVisitor + ?Sized>(&self, visitor: &mut V) -> VisitControl {
        match visitor.visit_cast(self) {
            VisitControl::Break => return VisitControl::Break,
            VisitControl::SkipChildren => return VisitControl::Continue,
            VisitControl::Continue => {}
        }
        if let VisitControl::Break = OperationNodeWalk::walk(self.expression.as_ref(), visitor) {
            return VisitControl::Break;
        }
        if let VisitControl::Break = OperationNodeWalk::walk(self.data_type.as_ref(), visitor) {
            return VisitControl::Break;
        }
        VisitControl::Continue
    }
}
