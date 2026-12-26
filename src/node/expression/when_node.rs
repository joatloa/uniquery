//! Mirrors Kysely's `WhenNode`.

use crate::node::{
    OperationNode,
    visitor::{OperationNodeVisitor, OperationNodeWalk, VisitControl},
};

#[derive(Debug, Clone, PartialEq)]
pub struct WhenNode {
    pub condition: Box<OperationNode>,
    pub result: Option<Box<OperationNode>>,
}

impl From<WhenNode> for OperationNode {
    fn from(node: WhenNode) -> Self {
        Self::WhenNode(node)
    }
}

impl OperationNodeWalk for WhenNode {
    fn walk<V: OperationNodeVisitor + ?Sized>(&self, visitor: &mut V) -> VisitControl {
        match visitor.visit_when(self) {
            VisitControl::Break => return VisitControl::Break,
            VisitControl::SkipChildren => return VisitControl::Continue,
            VisitControl::Continue => {}
        }
        if let VisitControl::Break = OperationNodeWalk::walk(self.condition.as_ref(), visitor) {
            return VisitControl::Break;
        }
        if let Some(child) = &self.result
            && let VisitControl::Break = OperationNodeWalk::walk(child.as_ref(), visitor)
        {
            return VisitControl::Break;
        }
        VisitControl::Continue
    }
}
