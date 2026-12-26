//! Mirrors Kysely's `AddIndexNode`.

use crate::node::{
    IdentifierNode, OperationNode, RawNode,
    visitor::{OperationNodeVisitor, OperationNodeWalk, VisitControl},
};

#[derive(Debug, Clone, PartialEq)]
pub struct AddIndexNode {
    pub name: IdentifierNode,
    pub columns: Option<Vec<OperationNode>>,
    pub unique: Option<bool>,
    pub using: Option<RawNode>,
    pub if_not_exists: Option<bool>,
}

impl From<AddIndexNode> for OperationNode {
    fn from(node: AddIndexNode) -> Self {
        Self::AddIndexNode(node)
    }
}

impl OperationNodeWalk for AddIndexNode {
    fn walk<V: OperationNodeVisitor + ?Sized>(&self, visitor: &mut V) -> VisitControl {
        match visitor.visit_add_index(self) {
            VisitControl::Break => return VisitControl::Break,
            VisitControl::SkipChildren => return VisitControl::Continue,
            VisitControl::Continue => {}
        }
        if let VisitControl::Break = OperationNodeWalk::walk(&self.name, visitor) {
            return VisitControl::Break;
        }
        if let Some(children) = &self.columns {
            for child in children {
                if let VisitControl::Break = OperationNodeWalk::walk(child, visitor) {
                    return VisitControl::Break;
                }
            }
        }
        if let Some(child) = &self.using
            && let VisitControl::Break = OperationNodeWalk::walk(child, visitor)
        {
            return VisitControl::Break;
        }
        VisitControl::Continue
    }
}
