//! Mirrors Kysely's `CreateSchemaNode`.

use crate::node::{
    IdentifierNode, OperationNode,
    visitor::{OperationNodeVisitor, OperationNodeWalk, VisitControl},
};

#[derive(Debug, Clone, PartialEq)]
pub struct CreateSchemaNode {
    pub schema: IdentifierNode,
    pub if_not_exists: Option<bool>,
}

impl From<CreateSchemaNode> for OperationNode {
    fn from(node: CreateSchemaNode) -> Self {
        Self::CreateSchemaNode(node)
    }
}

impl OperationNodeWalk for CreateSchemaNode {
    fn walk<V: OperationNodeVisitor + ?Sized>(&self, visitor: &mut V) -> VisitControl {
        match visitor.visit_create_schema(self) {
            VisitControl::Break => return VisitControl::Break,
            VisitControl::SkipChildren => return VisitControl::Continue,
            VisitControl::Continue => {}
        }
        if let VisitControl::Break = OperationNodeWalk::walk(&self.schema, visitor) {
            return VisitControl::Break;
        }
        VisitControl::Continue
    }
}
