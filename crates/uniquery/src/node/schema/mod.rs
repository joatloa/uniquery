//! Schema operation nodes.
//!
//! Each concrete node and each source union lives in its own file.

mod add_column_node;
mod add_constraint_node;
mod add_index_node;
mod add_value_node;
mod alter_column_node;
mod alter_table_column_alteration_node;
mod alter_table_node;
mod alter_type_node;
mod check_constraint_node;
mod column_data_type;
mod column_definition_node;
mod constraint_node;
mod create_index_node;
mod create_schema_node;
mod create_table_node;
mod create_type_node;
mod create_view_as_node;
mod create_view_node;
mod data_type_node;
mod drop_column_node;
mod drop_constraint_modifier;
mod drop_constraint_node;
mod drop_index_node;
mod drop_schema_node;
mod drop_table_node;
mod drop_type_node;
mod drop_view_node;
mod foreign_key_constraint_node;
mod generated_node;
mod modify_column_node;
mod on_commit_action;
mod on_modify_foreign_action;
mod primary_key_constraint_node;
mod references_node;
mod refresh_materialized_view_node;
mod rename_column_node;
mod rename_constraint_node;
mod rename_value_node;
mod unique_constraint_node;

// Node-specific traversal implementations.
pub(crate) use self::add_column_node::walk_add_column;
pub use self::{
    add_column_node::AddColumnNode, add_constraint_node::AddConstraintNode,
    add_index_node::AddIndexNode, add_value_node::AddValueNode, alter_column_node::AlterColumnNode,
    alter_table_column_alteration_node::AlterTableColumnAlterationNode,
    alter_table_node::AlterTableNode, alter_type_node::AlterTypeNode,
    check_constraint_node::CheckConstraintNode, column_data_type::ColumnDataType,
    column_definition_node::ColumnDefinitionNode, constraint_node::ConstraintNode,
    create_index_node::CreateIndexNode, create_schema_node::CreateSchemaNode,
    create_table_node::CreateTableNode, create_type_node::CreateTypeNode,
    create_view_as_node::CreateViewAsNode, create_view_node::CreateViewNode,
    data_type_node::DataTypeNode, drop_column_node::DropColumnNode,
    drop_constraint_modifier::DropConstraintModifier, drop_constraint_node::DropConstraintNode,
    drop_index_node::DropIndexNode, drop_schema_node::DropSchemaNode,
    drop_table_node::DropTableNode, drop_type_node::DropTypeNode, drop_view_node::DropViewNode,
    foreign_key_constraint_node::ForeignKeyConstraintNode, generated_node::GeneratedNode,
    modify_column_node::ModifyColumnNode, on_commit_action::OnCommitAction,
    on_modify_foreign_action::OnModifyForeignAction,
    primary_key_constraint_node::PrimaryKeyConstraintNode, references_node::ReferencesNode,
    refresh_materialized_view_node::RefreshMaterializedViewNode,
    rename_column_node::RenameColumnNode, rename_constraint_node::RenameConstraintNode,
    rename_value_node::RenameValueNode, unique_constraint_node::UniqueConstraintNode,
};
pub(crate) use self::{
    add_constraint_node::walk_add_constraint, add_index_node::walk_add_index,
    add_value_node::walk_add_value, alter_column_node::walk_alter_column,
    alter_table_column_alteration_node::walk_alter_table_column_alteration,
    alter_table_node::walk_alter_table, alter_type_node::walk_alter_type,
    check_constraint_node::walk_check_constraint, column_definition_node::walk_column_definition,
    constraint_node::walk_constraint, create_index_node::walk_create_index,
    create_schema_node::walk_create_schema, create_table_node::walk_create_table,
    create_type_node::walk_create_type, create_view_as_node::walk_create_view_as,
    create_view_node::walk_create_view, data_type_node::walk_data_type,
    drop_column_node::walk_drop_column, drop_constraint_node::walk_drop_constraint,
    drop_index_node::walk_drop_index, drop_schema_node::walk_drop_schema,
    drop_table_node::walk_drop_table, drop_type_node::walk_drop_type,
    drop_view_node::walk_drop_view, foreign_key_constraint_node::walk_foreign_key_constraint,
    generated_node::walk_generated, modify_column_node::walk_modify_column,
    primary_key_constraint_node::walk_primary_key_constraint, references_node::walk_references,
    refresh_materialized_view_node::walk_refresh_materialized_view,
    rename_column_node::walk_rename_column, rename_constraint_node::walk_rename_constraint,
    rename_value_node::walk_rename_value, unique_constraint_node::walk_unique_constraint,
};
