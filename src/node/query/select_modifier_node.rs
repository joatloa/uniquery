//! Mirrors Kysely's `SelectModifierNode`.

use crate::node::{
    OperationNode, SelectModifier,
    visitor::{OperationNodeVisitor, OperationNodeWalk, VisitControl},
};

#[derive(Debug, Clone, PartialEq)]
pub struct SelectModifierNode {
    pub modifier: Option<SelectModifier>,
    pub raw_modifier: Option<Box<OperationNode>>,
    pub of: Option<Vec<OperationNode>>,
}

impl From<SelectModifierNode> for OperationNode {
    fn from(node: SelectModifierNode) -> Self {
        Self::SelectModifierNode(node)
    }
}

impl OperationNodeWalk for SelectModifierNode {
    fn walk<V: OperationNodeVisitor + ?Sized>(&self, visitor: &mut V) -> VisitControl {
        match visitor.visit_select_modifier(self) {
            VisitControl::Break => return VisitControl::Break,
            VisitControl::SkipChildren => return VisitControl::Continue,
            VisitControl::Continue => {}
        }
        if let Some(child) = &self.raw_modifier
            && let VisitControl::Break = OperationNodeWalk::walk(child.as_ref(), visitor)
        {
            return VisitControl::Break;
        }
        if let Some(children) = &self.of {
            for child in children {
                if let VisitControl::Break = OperationNodeWalk::walk(child, visitor) {
                    return VisitControl::Break;
                }
            }
        }
        VisitControl::Continue
    }
}
