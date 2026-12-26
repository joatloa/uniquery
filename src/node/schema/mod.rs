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
