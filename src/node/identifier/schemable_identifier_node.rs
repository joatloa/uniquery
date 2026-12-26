//! Mirrors Kysely's `SchemableIdentifierNode`.

use crate::node::{
    IdentifierNode, OperationNode,
    visitor::{OperationNodeVisitor, OperationNodeWalk, VisitControl},
};

#[derive(Debug, Clone, PartialEq)]
pub struct SchemableIdentifierNode {
    pub schema: Option<IdentifierNode>,
    pub identifier: IdentifierNode,
}

impl From<SchemableIdentifierNode> for OperationNode {
    fn from(node: SchemableIdentifierNode) -> Self {
        Self::SchemableIdentifierNode(node)
    }
}

impl OperationNodeWalk for SchemableIdentifierNode {
    fn walk<V: OperationNodeVisitor + ?Sized>(&self, visitor: &mut V) -> VisitControl {
        match visitor.visit_schemable_identifier(self) {
            VisitControl::Break => return VisitControl::Break,
            VisitControl::SkipChildren => return VisitControl::Continue,
            VisitControl::Continue => {}
        }
        if let Some(child) = &self.schema
            && let VisitControl::Break = OperationNodeWalk::walk(child, visitor)
        {
            return VisitControl::Break;
        }
        if let VisitControl::Break = OperationNodeWalk::walk(&self.identifier, visitor) {
            return VisitControl::Break;
        }
        VisitControl::Continue
    }
}
