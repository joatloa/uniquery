//! Mirrors Kysely's `RawNode`.

use crate::node::{
    OperationNode,
    visitor::{OperationNodeVisitor, OperationNodeWalk, VisitControl},
};

#[derive(Debug, Clone, PartialEq)]
pub struct RawNode {
    pub sql_fragments: Vec<String>,
    pub parameters: Vec<OperationNode>,
}

impl From<RawNode> for OperationNode {
    fn from(node: RawNode) -> Self {
        Self::RawNode(node)
    }
}

impl OperationNodeWalk for RawNode {
    fn walk<V: OperationNodeVisitor + ?Sized>(&self, visitor: &mut V) -> VisitControl {
        match visitor.visit_raw(self) {
            VisitControl::Break => return VisitControl::Break,
            VisitControl::SkipChildren => return VisitControl::Continue,
            VisitControl::Continue => {}
        }
        for child in &self.parameters {
            if let VisitControl::Break = OperationNodeWalk::walk(child, visitor) {
                return VisitControl::Break;
            }
        }
        VisitControl::Continue
    }
}
