//! Mirrors Kysely's `AliasNode`.

use crate::node::{
    OperationNode,
    visitor::{OperationNodeVisitor, OperationNodeWalk, VisitControl},
};

#[derive(Debug, Clone, PartialEq)]
pub struct AliasNode {
    pub node: Box<OperationNode>,
    pub alias: Box<OperationNode>,
}

impl From<AliasNode> for OperationNode {
    fn from(node: AliasNode) -> Self {
        Self::AliasNode(node)
    }
}

impl OperationNodeWalk for AliasNode {
    fn walk<V: OperationNodeVisitor + ?Sized>(&self, visitor: &mut V) -> VisitControl {
        match visitor.visit_alias(self) {
            VisitControl::Break => return VisitControl::Break,
            VisitControl::SkipChildren => return VisitControl::Continue,
            VisitControl::Continue => {}
        }
        if let VisitControl::Break = OperationNodeWalk::walk(self.node.as_ref(), visitor) {
            return VisitControl::Break;
        }
        if let VisitControl::Break = OperationNodeWalk::walk(self.alias.as_ref(), visitor) {
            return VisitControl::Break;
        }
        VisitControl::Continue
    }
}
