//! Mirrors Kysely's `AlterTypeNode`.

use crate::node::{
    AddValueNode, IdentifierNode, OperationNode, RenameValueNode, SchemableIdentifierNode,
    visitor::{OperationNodeVisitor, OperationNodeWalk, VisitControl},
};

#[derive(Debug, Clone, PartialEq)]
pub struct AlterTypeNode {
    pub name: SchemableIdentifierNode,
    pub add_value: Option<AddValueNode>,
    pub rename_to: Option<IdentifierNode>,
    pub rename_value: Option<RenameValueNode>,
    pub set_schema: Option<IdentifierNode>,
}

impl From<AlterTypeNode> for OperationNode {
    fn from(node: AlterTypeNode) -> Self {
        Self::AlterTypeNode(node)
    }
}

impl OperationNodeWalk for AlterTypeNode {
    fn walk<V: OperationNodeVisitor + ?Sized>(&self, visitor: &mut V) -> VisitControl {
        match visitor.visit_alter_type(self) {
            VisitControl::Break => return VisitControl::Break,
            VisitControl::SkipChildren => return VisitControl::Continue,
            VisitControl::Continue => {}
        }
        if let VisitControl::Break = OperationNodeWalk::walk(&self.name, visitor) {
            return VisitControl::Break;
        }
        if let Some(child) = &self.add_value
            && let VisitControl::Break = OperationNodeWalk::walk(child, visitor)
        {
            return VisitControl::Break;
        }
        if let Some(child) = &self.rename_to
            && let VisitControl::Break = OperationNodeWalk::walk(child, visitor)
        {
            return VisitControl::Break;
        }
        if let Some(child) = &self.rename_value
            && let VisitControl::Break = OperationNodeWalk::walk(child, visitor)
        {
            return VisitControl::Break;
        }
        if let Some(child) = &self.set_schema
            && let VisitControl::Break = OperationNodeWalk::walk(child, visitor)
        {
            return VisitControl::Break;
        }
        VisitControl::Continue
    }
}
