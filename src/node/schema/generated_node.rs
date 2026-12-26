//! Mirrors Kysely's `GeneratedNode`.

use crate::node::{
    OperationNode,
    visitor::{OperationNodeVisitor, OperationNodeWalk, VisitControl},
};

#[derive(Debug, Clone, PartialEq)]
pub struct GeneratedNode {
    pub by_default: Option<bool>,
    pub always: Option<bool>,
    pub identity: Option<bool>,
    pub stored: Option<bool>,
    pub expression: Option<Box<OperationNode>>,
}

impl From<GeneratedNode> for OperationNode {
    fn from(node: GeneratedNode) -> Self {
        Self::GeneratedNode(node)
    }
}

impl OperationNodeWalk for GeneratedNode {
    fn walk<V: OperationNodeVisitor + ?Sized>(&self, visitor: &mut V) -> VisitControl {
        match visitor.visit_generated(self) {
            VisitControl::Break => return VisitControl::Break,
            VisitControl::SkipChildren => return VisitControl::Continue,
            VisitControl::Continue => {}
        }
        if let Some(child) = &self.expression
            && let VisitControl::Break = OperationNodeWalk::walk(child.as_ref(), visitor)
        {
            return VisitControl::Break;
        }
        VisitControl::Continue
    }
}
