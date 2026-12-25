//! Mirrors Kysely's `AlterTableColumnAlterationNode` union type.

use crate::node::{
    AddColumnNode, AddConstraintNode, AddIndexNode, AlterColumnNode, DropColumnNode,
    DropConstraintNode, DropIndexNode, ModifyColumnNode, RenameColumnNode,
    schema::{
        walk_add_column, walk_add_constraint, walk_add_index, walk_alter_column, walk_drop_column,
        walk_drop_constraint, walk_drop_index, walk_modify_column, walk_rename_column,
    },
    visitor::{OperationNodeVisitor, VisitControl},
};

#[derive(Debug, Clone, PartialEq)]
#[allow(clippy::enum_variant_names, clippy::large_enum_variant)]
pub enum AlterTableColumnAlterationNode {
    RenameColumn(RenameColumnNode),
    AddColumn(AddColumnNode),
    DropColumn(DropColumnNode),
    AlterColumn(AlterColumnNode),
    ModifyColumn(ModifyColumnNode),
    AddConstraint(AddConstraintNode),
    DropConstraint(DropConstraintNode),
    AddIndex(AddIndexNode),
    DropIndex(DropIndexNode),
}

pub(crate) fn walk_alter_table_column_alteration<V: OperationNodeVisitor + ?Sized>(
    visitor: &mut V,
    node: &AlterTableColumnAlterationNode,
) -> VisitControl {
    match node {
        AlterTableColumnAlterationNode::RenameColumn(child) => walk_rename_column(visitor, child),
        AlterTableColumnAlterationNode::AddColumn(child) => walk_add_column(visitor, child),
        AlterTableColumnAlterationNode::DropColumn(child) => walk_drop_column(visitor, child),
        AlterTableColumnAlterationNode::AlterColumn(child) => walk_alter_column(visitor, child),
        AlterTableColumnAlterationNode::ModifyColumn(child) => walk_modify_column(visitor, child),
        AlterTableColumnAlterationNode::AddConstraint(child) => walk_add_constraint(visitor, child),
        AlterTableColumnAlterationNode::DropConstraint(child) => {
            walk_drop_constraint(visitor, child)
        }
        AlterTableColumnAlterationNode::AddIndex(child) => walk_add_index(visitor, child),
        AlterTableColumnAlterationNode::DropIndex(child) => walk_drop_index(visitor, child),
    }
}
