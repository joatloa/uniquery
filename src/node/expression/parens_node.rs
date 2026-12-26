//! Mirrors Kysely's `ParensNode`.

use crate::node::{
    OperationNode,
    visitor::{OperationNodeVisitor, OperationNodeWalk, VisitControl},
};

#[derive(Debug, Clone, PartialEq)]
pub struct ParensNode {
    pub node: Box<OperationNode>,
}

impl From<ParensNode> for OperationNode {
    fn from(node: ParensNode) -> Self {
        Self::ParensNode(node)
    }
}

impl OperationNodeWalk for ParensNode {
    fn walk<V: OperationNodeVisitor + ?Sized>(&self, visitor: &mut V) -> VisitControl {
        match visitor.visit_parens(self) {
            VisitControl::Break => return VisitControl::Break,
            VisitControl::SkipChildren => return VisitControl::Continue,
            VisitControl::Continue => {}
        }
        if let VisitControl::Break = OperationNodeWalk::walk(self.node.as_ref(), visitor) {
            return VisitControl::Break;
        }
        VisitControl::Continue
    }
}
