//! Mirrors Kysely's `CreateTypeNode`.

use crate::node::{
    OperationNode, SchemableIdentifierNode, ValueListNode,
    visitor::{OperationNodeVisitor, OperationNodeWalk, VisitControl},
};

#[derive(Debug, Clone, PartialEq)]
pub struct CreateTypeNode {
    pub name: SchemableIdentifierNode,
    pub enum_values: Option<ValueListNode>,
}

impl From<CreateTypeNode> for OperationNode {
    fn from(node: CreateTypeNode) -> Self {
        Self::CreateTypeNode(node)
    }
}

impl OperationNodeWalk for CreateTypeNode {
    fn walk<V: OperationNodeVisitor + ?Sized>(&self, visitor: &mut V) -> VisitControl {
        match visitor.visit_create_type(self) {
            VisitControl::Break => return VisitControl::Break,
            VisitControl::SkipChildren => return VisitControl::Continue,
            VisitControl::Continue => {}
        }
        if let VisitControl::Break = OperationNodeWalk::walk(&self.name, visitor) {
            return VisitControl::Break;
        }
        if let Some(child) = &self.enum_values
            && let VisitControl::Break = OperationNodeWalk::walk(child, visitor)
        {
            return VisitControl::Break;
        }
        VisitControl::Continue
    }
}
