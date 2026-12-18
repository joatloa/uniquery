//! Mirrors Kysely's `ModifyColumnNode`.

use crate::node::{
    ColumnDefinitionNode, OperationNode,
    schema::walk_column_definition,
    visitor::{OperationNodeVisitor, VisitControl},
};

#[derive(Debug, Clone, PartialEq)]
pub struct ModifyColumnNode {
    pub column: ColumnDefinitionNode,
}

impl From<ModifyColumnNode> for OperationNode {
    fn from(node: ModifyColumnNode) -> Self {
        Self::ModifyColumnNode(node)
    }
}

pub(crate) fn walk_modify_column<V: OperationNodeVisitor + ?Sized>(
    visitor: &mut V,
    node: &ModifyColumnNode,
) -> VisitControl {
    match visitor.visit_modify_column(node) {
        VisitControl::Break => return VisitControl::Break,
        VisitControl::SkipChildren => return VisitControl::Continue,
        VisitControl::Continue => {}
    }
    if let VisitControl::Break = walk_column_definition(visitor, &node.column) {
        return VisitControl::Break;
    }
    VisitControl::Continue
}
