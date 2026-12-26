//! Mirrors Kysely's `WhereNode`.

use crate::node::{
    OperationNode,
    visitor::{OperationNodeVisitor, OperationNodeWalk, VisitControl},
};

#[derive(Debug, Clone, PartialEq)]
pub struct WhereNode {
    pub filter: Box<OperationNode>,
}

impl From<WhereNode> for OperationNode {
    fn from(node: WhereNode) -> Self {
        Self::WhereNode(node)
    }
}

impl OperationNodeWalk for WhereNode {
    fn walk<V: OperationNodeVisitor + ?Sized>(&self, visitor: &mut V) -> VisitControl {
        match visitor.visit_where(self) {
            VisitControl::Break => return VisitControl::Break,
            VisitControl::SkipChildren => return VisitControl::Continue,
            VisitControl::Continue => {}
        }
        if let VisitControl::Break = OperationNodeWalk::walk(self.filter.as_ref(), visitor) {
            return VisitControl::Break;
        }
        VisitControl::Continue
    }
}
