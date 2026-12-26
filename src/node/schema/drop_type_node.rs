//! Mirrors Kysely's `DropTypeNode`.

use crate::node::{
    OperationNode, SchemableIdentifierNode,
    visitor::{OperationNodeVisitor, OperationNodeWalk, VisitControl},
};

#[derive(Debug, Clone, PartialEq)]
pub struct DropTypeNode {
    pub name: SchemableIdentifierNode,
    pub additional_names: Option<Vec<SchemableIdentifierNode>>,
    pub if_exists: Option<bool>,
    pub cascade: Option<bool>,
}

impl From<DropTypeNode> for OperationNode {
    fn from(node: DropTypeNode) -> Self {
        Self::DropTypeNode(node)
    }
}

impl OperationNodeWalk for DropTypeNode {
    fn walk<V: OperationNodeVisitor + ?Sized>(&self, visitor: &mut V) -> VisitControl {
        match visitor.visit_drop_type(self) {
            VisitControl::Break => return VisitControl::Break,
            VisitControl::SkipChildren => return VisitControl::Continue,
            VisitControl::Continue => {}
        }
        if let VisitControl::Break = OperationNodeWalk::walk(&self.name, visitor) {
            return VisitControl::Break;
        }
        if let Some(children) = &self.additional_names {
            for child in children {
                if let VisitControl::Break = OperationNodeWalk::walk(child, visitor) {
                    return VisitControl::Break;
                }
            }
        }
        VisitControl::Continue
    }
}
