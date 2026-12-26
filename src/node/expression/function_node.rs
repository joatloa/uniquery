//! Mirrors Kysely's `FunctionNode`.

use crate::node::{
    OperationNode,
    visitor::{OperationNodeVisitor, OperationNodeWalk, VisitControl},
};

#[derive(Debug, Clone, PartialEq)]
pub struct FunctionNode {
    pub func: String,
    pub arguments: Vec<OperationNode>,
}

impl From<FunctionNode> for OperationNode {
    fn from(node: FunctionNode) -> Self {
        Self::FunctionNode(node)
    }
}

impl OperationNodeWalk for FunctionNode {
    fn walk<V: OperationNodeVisitor + ?Sized>(&self, visitor: &mut V) -> VisitControl {
        match visitor.visit_function(self) {
            VisitControl::Break => return VisitControl::Break,
            VisitControl::SkipChildren => return VisitControl::Continue,
            VisitControl::Continue => {}
        }
        for child in &self.arguments {
            if let VisitControl::Break = OperationNodeWalk::walk(child, visitor) {
                return VisitControl::Break;
            }
        }
        VisitControl::Continue
    }
}
