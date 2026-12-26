//! Mirrors Kysely's `SetOperationNode`.

use crate::node::{
    OperationNode, SetOperator,
    visitor::{OperationNodeVisitor, OperationNodeWalk, VisitControl},
};

#[derive(Debug, Clone, PartialEq)]
pub struct SetOperationNode {
    pub operator: SetOperator,
    pub expression: Box<OperationNode>,
    pub all: bool,
}

impl From<SetOperationNode> for OperationNode {
    fn from(node: SetOperationNode) -> Self {
        Self::SetOperationNode(node)
    }
}

impl OperationNodeWalk for SetOperationNode {
    fn walk<V: OperationNodeVisitor + ?Sized>(&self, visitor: &mut V) -> VisitControl {
        match visitor.visit_set_operation(self) {
            VisitControl::Break => return VisitControl::Break,
            VisitControl::SkipChildren => return VisitControl::Continue,
            VisitControl::Continue => {}
        }
        if let VisitControl::Break = OperationNodeWalk::walk(self.expression.as_ref(), visitor) {
            return VisitControl::Break;
        }
        VisitControl::Continue
    }
}
