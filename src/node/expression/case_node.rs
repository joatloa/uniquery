//! Mirrors Kysely's `CaseNode`.

use crate::node::{
    OperationNode, WhenNode,
    visitor::{OperationNodeVisitor, OperationNodeWalk, VisitControl},
};

#[derive(Debug, Clone, PartialEq)]
pub struct CaseNode {
    pub value: Option<Box<OperationNode>>,
    pub when: Option<Vec<WhenNode>>,
    pub else_result: Option<Box<OperationNode>>,
    pub is_statement: Option<bool>,
}

impl From<CaseNode> for OperationNode {
    fn from(node: CaseNode) -> Self {
        Self::CaseNode(node)
    }
}

impl OperationNodeWalk for CaseNode {
    fn walk<V: OperationNodeVisitor + ?Sized>(&self, visitor: &mut V) -> VisitControl {
        match visitor.visit_case(self) {
            VisitControl::Break => return VisitControl::Break,
            VisitControl::SkipChildren => return VisitControl::Continue,
            VisitControl::Continue => {}
        }
        if let Some(child) = &self.value
            && let VisitControl::Break = OperationNodeWalk::walk(child.as_ref(), visitor)
        {
            return VisitControl::Break;
        }
        if let Some(children) = &self.when {
            for child in children {
                if let VisitControl::Break = OperationNodeWalk::walk(child, visitor) {
                    return VisitControl::Break;
                }
            }
        }
        if let Some(child) = &self.else_result
            && let VisitControl::Break = OperationNodeWalk::walk(child.as_ref(), visitor)
        {
            return VisitControl::Break;
        }
        VisitControl::Continue
    }
}
