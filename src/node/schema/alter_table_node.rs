//! Mirrors Kysely's `AlterTableNode`.

use crate::node::{
    AlterTableColumnAlterationNode, IdentifierNode, OperationNode, RenameConstraintNode, TableNode,
    identifier::walk_identifier,
    reference::walk_table,
    schema::{walk_alter_table_column_alteration, walk_rename_constraint},
    visitor::{OperationNodeVisitor, VisitControl},
};

#[derive(Debug, Clone, PartialEq)]
pub struct AlterTableNode {
    pub table: TableNode,
    pub rename_to: Option<TableNode>,
    pub set_schema: Option<IdentifierNode>,
    pub column_alterations: Option<Vec<AlterTableColumnAlterationNode>>,
    pub rename_constraint: Option<RenameConstraintNode>,
}

impl From<AlterTableNode> for OperationNode {
    fn from(node: AlterTableNode) -> Self {
        Self::AlterTableNode(node)
    }
}

pub(crate) fn walk_alter_table<V: OperationNodeVisitor + ?Sized>(
    visitor: &mut V,
    node: &AlterTableNode,
) -> VisitControl {
    match visitor.visit_alter_table(node) {
        VisitControl::Break => return VisitControl::Break,
        VisitControl::SkipChildren => return VisitControl::Continue,
        VisitControl::Continue => {}
    }
    if let VisitControl::Break = walk_table(visitor, &node.table) {
        return VisitControl::Break;
    }
    if let Some(child) = &node.rename_to
        && let VisitControl::Break = walk_table(visitor, child)
    {
        return VisitControl::Break;
    }
    if let Some(child) = &node.set_schema
        && let VisitControl::Break = walk_identifier(visitor, child)
    {
        return VisitControl::Break;
    }
    if let Some(children) = &node.column_alterations {
        for child in children {
            if let VisitControl::Break = walk_alter_table_column_alteration(visitor, child) {
                return VisitControl::Break;
            }
        }
    }
    if let Some(child) = &node.rename_constraint
        && let VisitControl::Break = walk_rename_constraint(visitor, child)
    {
        return VisitControl::Break;
    }
    VisitControl::Continue
}
