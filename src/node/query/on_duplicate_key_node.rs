//! Mirrors Kysely's `OnDuplicateKeyNode`.

use crate::node::{
    ColumnUpdateNode, OperationNode,
    visitor::{OperationNodeVisitor, OperationNodeWalk, VisitControl},
};

#[derive(Debug, Clone, PartialEq)]
pub struct OnDuplicateKeyNode {
    pub updates: Vec<ColumnUpdateNode>,
}

impl From<OnDuplicateKeyNode> for OperationNode {
    fn from(node: OnDuplicateKeyNode) -> Self {
        Self::OnDuplicateKeyNode(node)
    }
}

impl OperationNodeWalk for OnDuplicateKeyNode {
    fn walk<V: OperationNodeVisitor + ?Sized>(&self, visitor: &mut V) -> VisitControl {
        match visitor.visit_on_duplicate_key(self) {
            VisitControl::Break => return VisitControl::Break,
            VisitControl::SkipChildren => return VisitControl::Continue,
            VisitControl::Continue => {}
        }
        for child in &self.updates {
            if let VisitControl::Break = OperationNodeWalk::walk(child, visitor) {
                return VisitControl::Break;
            }
        }
        VisitControl::Continue
    }
}
