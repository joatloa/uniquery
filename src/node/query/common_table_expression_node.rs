//! Mirrors Kysely's `CommonTableExpressionNode`.

use crate::node::{
    CommonTableExpressionNameNode, OperationNode,
    visitor::{OperationNodeVisitor, OperationNodeWalk, VisitControl},
};

#[derive(Debug, Clone, PartialEq)]
pub struct CommonTableExpressionNode {
    pub name: CommonTableExpressionNameNode,
    pub materialized: Option<bool>,
    pub expression: Box<OperationNode>,
}

impl From<CommonTableExpressionNode> for OperationNode {
    fn from(node: CommonTableExpressionNode) -> Self {
        Self::CommonTableExpressionNode(node)
    }
}

impl OperationNodeWalk for CommonTableExpressionNode {
    fn walk<V: OperationNodeVisitor + ?Sized>(&self, visitor: &mut V) -> VisitControl {
        match visitor.visit_common_table_expression(self) {
            VisitControl::Break => return VisitControl::Break,
            VisitControl::SkipChildren => return VisitControl::Continue,
            VisitControl::Continue => {}
        }
        if let VisitControl::Break = OperationNodeWalk::walk(&self.name, visitor) {
            return VisitControl::Break;
        }
        if let VisitControl::Break = OperationNodeWalk::walk(self.expression.as_ref(), visitor) {
            return VisitControl::Break;
        }
        VisitControl::Continue
    }
}
