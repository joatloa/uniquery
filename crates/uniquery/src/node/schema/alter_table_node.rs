//! Mirrors Kysely's `AlterTableNode`.

use crate::node::identifier::walk_identifier;
use crate::node::reference::walk_table;
use crate::node::schema::{
    walk_add_constraint, walk_add_index, walk_alter_table_column_alteration, walk_drop_constraint,
    walk_drop_index, walk_rename_constraint,
};
use crate::node::{
    AddConstraintNode, AddIndexNode, AlterTableColumnAlterationNode, DropConstraintNode,
    DropIndexNode, IdentifierNode, RenameConstraintNode, TableNode,
};

use crate::node::OperationNode;

use crate::node::visitor::{OperationNodeVisitor, VisitControl};

#[derive(Debug, Clone, PartialEq)]
pub struct AlterTableNode {
    pub table: TableNode,
    pub rename_to: Option<TableNode>,
    pub set_schema: Option<IdentifierNode>,
    pub column_alterations: Option<Vec<AlterTableColumnAlterationNode>>,
    pub add_constraint: Option<AddConstraintNode>,
    pub drop_constraint: Option<DropConstraintNode>,
    pub rename_constraint: Option<RenameConstraintNode>,
    pub add_index: Option<AddIndexNode>,
    pub drop_index: Option<DropIndexNode>,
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
    if let Some(child) = &node.add_constraint
        && let VisitControl::Break = walk_add_constraint(visitor, child)
    {
        return VisitControl::Break;
    }
    if let Some(child) = &node.drop_constraint
        && let VisitControl::Break = walk_drop_constraint(visitor, child)
    {
        return VisitControl::Break;
    }
    if let Some(child) = &node.rename_constraint
        && let VisitControl::Break = walk_rename_constraint(visitor, child)
    {
        return VisitControl::Break;
    }
    if let Some(child) = &node.add_index
        && let VisitControl::Break = walk_add_index(visitor, child)
    {
        return VisitControl::Break;
    }
    if let Some(child) = &node.drop_index
        && let VisitControl::Break = walk_drop_index(visitor, child)
    {
        return VisitControl::Break;
    }
    VisitControl::Continue
}
