//! Mirrors Kysely's `DropSchemaNode`.

use crate::node::{
    IdentifierNode, OperationNode,
    visitor::{OperationNodeVisitor, OperationNodeWalk, VisitControl},
};

#[derive(Debug, Clone, PartialEq)]
pub struct DropSchemaNode {
    pub schema: IdentifierNode,
    pub if_exists: Option<bool>,
    pub cascade: Option<bool>,
}

impl From<DropSchemaNode> for OperationNode {
    fn from(node: DropSchemaNode) -> Self {
        Self::DropSchemaNode(node)
    }
}

impl OperationNodeWalk for DropSchemaNode {
    fn walk<V: OperationNodeVisitor + ?Sized>(&self, visitor: &mut V) -> VisitControl {
        match visitor.visit_drop_schema(self) {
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
