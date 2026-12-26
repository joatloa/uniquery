//! Mirrors Kysely's `CommonTableExpressionNameNode`.

use crate::node::{
    ColumnNode, OperationNode, TableNode,
    visitor::{OperationNodeVisitor, OperationNodeWalk, VisitControl},
};

#[derive(Debug, Clone, PartialEq)]
pub struct CommonTableExpressionNameNode {
    pub table: TableNode,
    pub columns: Option<Vec<ColumnNode>>,
}

impl From<CommonTableExpressionNameNode> for OperationNode {
    fn from(node: CommonTableExpressionNameNode) -> Self {
        Self::CommonTableExpressionNameNode(node)
    }
}

impl OperationNodeWalk for CommonTableExpressionNameNode {
    fn walk<V: OperationNodeVisitor + ?Sized>(&self, visitor: &mut V) -> VisitControl {
        match visitor.visit_common_table_expression_name(self) {
            VisitControl::Break => return VisitControl::Break,
            VisitControl::SkipChildren => return VisitControl::Continue,
            VisitControl::Continue => {}
        }
        if let VisitControl::Break = OperationNodeWalk::walk(&self.table, visitor) {
            return VisitControl::Break;
        }
        if let Some(children) = &self.columns {
            for child in children {
                if let VisitControl::Break = OperationNodeWalk::walk(child, visitor) {
                    return VisitControl::Break;
                }
            }
        }
        VisitControl::Continue
    }
}
