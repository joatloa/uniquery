//! Mirrors Kysely's `CommonTableExpressionNameNode`.

use crate::node::reference::{walk_column, walk_table};
use crate::node::{ColumnNode, TableNode};

use crate::node::OperationNode;

use crate::node::visitor::{OperationNodeVisitor, VisitControl};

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

pub(crate) fn walk_common_table_expression_name<V: OperationNodeVisitor + ?Sized>(
    visitor: &mut V,
    node: &CommonTableExpressionNameNode,
) -> VisitControl {
    match visitor.visit_common_table_expression_name(node) {
        VisitControl::Break => return VisitControl::Break,
        VisitControl::SkipChildren => return VisitControl::Continue,
        VisitControl::Continue => {}
    }
    if let VisitControl::Break = walk_table(visitor, &node.table) {
        return VisitControl::Break;
    }
    if let Some(children) = &node.columns {
        for child in children {
            if let VisitControl::Break = walk_column(visitor, child) {
                return VisitControl::Break;
            }
        }
    }
    VisitControl::Continue
}
