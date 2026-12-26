//! Mirrors Kysely's `UniqueConstraintNode`.

use crate::node::{
    IdentifierNode, OperationNode,
    visitor::{OperationNodeVisitor, OperationNodeWalk, VisitControl},
};

#[derive(Debug, Clone, PartialEq)]
pub struct UniqueConstraintNode {
    pub columns: Vec<OperationNode>,
    pub name: Option<IdentifierNode>,
    pub nulls_not_distinct: Option<bool>,
    pub deferrable: Option<bool>,
    pub initially_deferred: Option<bool>,
}

impl From<UniqueConstraintNode> for OperationNode {
    fn from(node: UniqueConstraintNode) -> Self {
        Self::UniqueConstraintNode(node)
    }
}

impl OperationNodeWalk for UniqueConstraintNode {
    fn walk<V: OperationNodeVisitor + ?Sized>(&self, visitor: &mut V) -> VisitControl {
        match visitor.visit_unique_constraint(self) {
            VisitControl::Break => return VisitControl::Break,
            VisitControl::SkipChildren => return VisitControl::Continue,
            VisitControl::Continue => {}
        }
        for child in &self.columns {
            if let VisitControl::Break = OperationNodeWalk::walk(child, visitor) {
                return VisitControl::Break;
            }
        }
        if let Some(child) = &self.name
            && let VisitControl::Break = OperationNodeWalk::walk(child, visitor)
        {
            return VisitControl::Break;
        }
        VisitControl::Continue
    }
}
