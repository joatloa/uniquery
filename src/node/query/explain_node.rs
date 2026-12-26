//! Mirrors Kysely's `ExplainNode`.

use crate::node::{
    ExplainFormat, OperationNode,
    visitor::{OperationNodeVisitor, OperationNodeWalk, VisitControl},
};

#[derive(Debug, Clone, PartialEq)]
pub struct ExplainNode {
    pub format: Option<ExplainFormat>,
    pub options: Option<Box<OperationNode>>,
}

impl From<ExplainNode> for OperationNode {
    fn from(node: ExplainNode) -> Self {
        Self::ExplainNode(node)
    }
}

impl OperationNodeWalk for ExplainNode {
    fn walk<V: OperationNodeVisitor + ?Sized>(&self, visitor: &mut V) -> VisitControl {
        match visitor.visit_explain(self) {
            VisitControl::Break => return VisitControl::Break,
            VisitControl::SkipChildren => return VisitControl::Continue,
            VisitControl::Continue => {}
        }
        if let Some(child) = &self.options
            && let VisitControl::Break = OperationNodeWalk::walk(child.as_ref(), visitor)
        {
            return VisitControl::Break;
        }
        VisitControl::Continue
    }
}
