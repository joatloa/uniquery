//! Mirrors Kysely's `JoinNode`.

use crate::node::{
    JoinType, OnNode, OperationNode,
    visitor::{OperationNodeVisitor, OperationNodeWalk, VisitControl},
};

#[derive(Debug, Clone, PartialEq)]
pub struct JoinNode {
    pub join_type: JoinType,
    pub table: Box<OperationNode>,
    pub on: Option<OnNode>,
}

impl From<JoinNode> for OperationNode {
    fn from(node: JoinNode) -> Self {
        Self::JoinNode(node)
    }
}

impl OperationNodeWalk for JoinNode {
    fn walk<V: OperationNodeVisitor + ?Sized>(&self, visitor: &mut V) -> VisitControl {
        match visitor.visit_join(self) {
            VisitControl::Break => return VisitControl::Break,
            VisitControl::SkipChildren => return VisitControl::Continue,
            VisitControl::Continue => {}
        }
        if let VisitControl::Break = OperationNodeWalk::walk(self.table.as_ref(), visitor) {
            return VisitControl::Break;
        }
        if let Some(child) = &self.on
            && let VisitControl::Break = OperationNodeWalk::walk(child, visitor)
        {
            return VisitControl::Break;
        }
        VisitControl::Continue
    }
}
