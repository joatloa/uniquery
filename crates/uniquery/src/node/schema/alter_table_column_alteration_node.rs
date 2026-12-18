//! Mirrors Kysely's `AlterTableColumnAlterationNode` union type.

use crate::node::schema::{
    walk_add_column, walk_alter_column, walk_drop_column, walk_modify_column, walk_rename_column,
};
use crate::node::{
    AddColumnNode, AlterColumnNode, DropColumnNode, ModifyColumnNode, RenameColumnNode,
};

use crate::node::visitor::{OperationNodeVisitor, VisitControl};

#[derive(Debug, Clone, PartialEq)]
#[allow(clippy::enum_variant_names, clippy::large_enum_variant)]
pub enum AlterTableColumnAlterationNode {
    RenameColumn(RenameColumnNode),
    AddColumn(AddColumnNode),
    DropColumn(DropColumnNode),
    AlterColumn(AlterColumnNode),
    ModifyColumn(ModifyColumnNode),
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
    }
}
