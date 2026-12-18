//! Typed operation-node visitor with default recursive traversal.
//!
//! Implement [`OperationNodeVisitor`] and override only the hooks you need.
//! Each hook returns [`VisitControl`]:
//! - `Continue` lets the walker visit the node's children in source field order.
//! - `SkipChildren` skips this node's descendants but continues with later siblings.
//! - `Break` stops the entire traversal.

use super::{
    OperationNode, common::*, expression::*, identifier::*, json::*, query::*, reference::*,
    schema::*, value::*,
};

/// Controls how traversal proceeds after a visit hook returns.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum VisitControl {
    /// Visit the node's children, then continue with siblings.
    Continue,
    /// Do not visit this node's children; continue with siblings.
    SkipChildren,
    /// Stop the traversal immediately.
    Break,
}

/// Typed visitor over all 100 node types.
///
/// Every hook defaults to returning [`VisitControl::Continue`]; the walker
/// then traverses children automatically in source field order.
pub trait OperationNodeVisitor {
    /// Visits a [`IdentifierNode`] node.
    fn visit_identifier(&mut self, _node: &IdentifierNode) -> VisitControl {
        VisitControl::Continue
    }

    /// Visits a [`SchemableIdentifierNode`] node.
    fn visit_schemable_identifier(&mut self, _node: &SchemableIdentifierNode) -> VisitControl {
        VisitControl::Continue
    }

    /// Visits a [`RawNode`] node.
    fn visit_raw(&mut self, _node: &RawNode) -> VisitControl {
        VisitControl::Continue
    }

    /// Visits a [`ReferenceNode`] node.
    fn visit_reference(&mut self, _node: &ReferenceNode) -> VisitControl {
        VisitControl::Continue
    }

    /// Visits a [`ColumnNode`] node.
    fn visit_column(&mut self, _node: &ColumnNode) -> VisitControl {
        VisitControl::Continue
    }

    /// Visits a [`TableNode`] node.
    fn visit_table(&mut self, _node: &TableNode) -> VisitControl {
        VisitControl::Continue
    }

    /// Visits a [`AliasNode`] node.
    fn visit_alias(&mut self, _node: &AliasNode) -> VisitControl {
        VisitControl::Continue
    }

    /// Visits a [`SelectAllNode`] node.
    fn visit_select_all(&mut self, _node: &SelectAllNode) -> VisitControl {
        VisitControl::Continue
    }

    /// Visits a [`ValueNode`] node.
    fn visit_value(&mut self, _node: &ValueNode) -> VisitControl {
        VisitControl::Continue
    }

    /// Visits a [`ValueListNode`] node.
    fn visit_value_list(&mut self, _node: &ValueListNode) -> VisitControl {
        VisitControl::Continue
    }

    /// Visits a [`PrimitiveValueListNode`] node.
    fn visit_primitive_value_list(&mut self, _node: &PrimitiveValueListNode) -> VisitControl {
        VisitControl::Continue
    }

    /// Visits a [`ListNode`] node.
    fn visit_list(&mut self, _node: &ListNode) -> VisitControl {
        VisitControl::Continue
    }

    /// Visits a [`DefaultValueNode`] node.
    fn visit_default_value(&mut self, _node: &DefaultValueNode) -> VisitControl {
        VisitControl::Continue
    }

    /// Visits a [`DefaultInsertValueNode`] node.
    fn visit_default_insert_value(&mut self, _node: &DefaultInsertValueNode) -> VisitControl {
        VisitControl::Continue
    }

    /// Visits a [`AndNode`] node.
    fn visit_and(&mut self, _node: &AndNode) -> VisitControl {
        VisitControl::Continue
    }

    /// Visits a [`OrNode`] node.
    fn visit_or(&mut self, _node: &OrNode) -> VisitControl {
        VisitControl::Continue
    }

    /// Visits a [`ParensNode`] node.
    fn visit_parens(&mut self, _node: &ParensNode) -> VisitControl {
        VisitControl::Continue
    }

    /// Visits a [`OperatorNode`] node.
    fn visit_operator(&mut self, _node: &OperatorNode) -> VisitControl {
        VisitControl::Continue
    }

    /// Visits a [`BinaryOperationNode`] node.
    fn visit_binary_operation(&mut self, _node: &BinaryOperationNode) -> VisitControl {
        VisitControl::Continue
    }

    /// Visits a [`UnaryOperationNode`] node.
    fn visit_unary_operation(&mut self, _node: &UnaryOperationNode) -> VisitControl {
        VisitControl::Continue
    }

    /// Visits a [`FunctionNode`] node.
    fn visit_function(&mut self, _node: &FunctionNode) -> VisitControl {
        VisitControl::Continue
    }

    /// Visits a [`AggregateFunctionNode`] node.
    fn visit_aggregate_function(&mut self, _node: &AggregateFunctionNode) -> VisitControl {
        VisitControl::Continue
    }

    /// Visits a [`OverNode`] node.
    fn visit_over(&mut self, _node: &OverNode) -> VisitControl {
        VisitControl::Continue
    }

    /// Visits a [`PartitionByNode`] node.
    fn visit_partition_by(&mut self, _node: &PartitionByNode) -> VisitControl {
        VisitControl::Continue
    }

    /// Visits a [`PartitionByItemNode`] node.
    fn visit_partition_by_item(&mut self, _node: &PartitionByItemNode) -> VisitControl {
        VisitControl::Continue
    }

    /// Visits a [`CaseNode`] node.
    fn visit_case(&mut self, _node: &CaseNode) -> VisitControl {
        VisitControl::Continue
    }

    /// Visits a [`WhenNode`] node.
    fn visit_when(&mut self, _node: &WhenNode) -> VisitControl {
        VisitControl::Continue
    }

    /// Visits a [`CastNode`] node.
    fn visit_cast(&mut self, _node: &CastNode) -> VisitControl {
        VisitControl::Continue
    }

    /// Visits a [`CollateNode`] node.
    fn visit_collate(&mut self, _node: &CollateNode) -> VisitControl {
        VisitControl::Continue
    }

    /// Visits a [`TupleNode`] node.
    fn visit_tuple(&mut self, _node: &TupleNode) -> VisitControl {
        VisitControl::Continue
    }

    /// Visits a [`JSONReferenceNode`] node.
    fn visit_json_reference(&mut self, _node: &JSONReferenceNode) -> VisitControl {
        VisitControl::Continue
    }

    /// Visits a [`JSONPathNode`] node.
    fn visit_json_path(&mut self, _node: &JSONPathNode) -> VisitControl {
        VisitControl::Continue
    }

    /// Visits a [`JSONPathLegNode`] node.
    fn visit_json_path_leg(&mut self, _node: &JSONPathLegNode) -> VisitControl {
        VisitControl::Continue
    }

    /// Visits a [`JSONOperatorChainNode`] node.
    fn visit_json_operator_chain(&mut self, _node: &JSONOperatorChainNode) -> VisitControl {
        VisitControl::Continue
    }

    /// Visits a [`SelectQueryNode`] node.
    fn visit_select_query(&mut self, _node: &SelectQueryNode) -> VisitControl {
        VisitControl::Continue
    }

    /// Visits a [`InsertQueryNode`] node.
    fn visit_insert_query(&mut self, _node: &InsertQueryNode) -> VisitControl {
        VisitControl::Continue
    }

    /// Visits a [`UpdateQueryNode`] node.
    fn visit_update_query(&mut self, _node: &UpdateQueryNode) -> VisitControl {
        VisitControl::Continue
    }

    /// Visits a [`DeleteQueryNode`] node.
    fn visit_delete_query(&mut self, _node: &DeleteQueryNode) -> VisitControl {
        VisitControl::Continue
    }

    /// Visits a [`MergeQueryNode`] node.
    fn visit_merge_query(&mut self, _node: &MergeQueryNode) -> VisitControl {
        VisitControl::Continue
    }

    /// Visits a [`SelectionNode`] node.
    fn visit_selection(&mut self, _node: &SelectionNode) -> VisitControl {
        VisitControl::Continue
    }

    /// Visits a [`FromNode`] node.
    fn visit_from(&mut self, _node: &FromNode) -> VisitControl {
        VisitControl::Continue
    }

    /// Visits a [`JoinNode`] node.
    fn visit_join(&mut self, _node: &JoinNode) -> VisitControl {
        VisitControl::Continue
    }

    /// Visits a [`OnNode`] node.
    fn visit_on(&mut self, _node: &OnNode) -> VisitControl {
        VisitControl::Continue
    }

    /// Visits a [`UsingNode`] node.
    fn visit_using(&mut self, _node: &UsingNode) -> VisitControl {
        VisitControl::Continue
    }

    /// Visits a [`WhereNode`] node.
    fn visit_where(&mut self, _node: &WhereNode) -> VisitControl {
        VisitControl::Continue
    }

    /// Visits a [`HavingNode`] node.
    fn visit_having(&mut self, _node: &HavingNode) -> VisitControl {
        VisitControl::Continue
    }

    /// Visits a [`GroupByNode`] node.
    fn visit_group_by(&mut self, _node: &GroupByNode) -> VisitControl {
        VisitControl::Continue
    }

    /// Visits a [`GroupByItemNode`] node.
    fn visit_group_by_item(&mut self, _node: &GroupByItemNode) -> VisitControl {
        VisitControl::Continue
    }

    /// Visits a [`OrderByNode`] node.
    fn visit_order_by(&mut self, _node: &OrderByNode) -> VisitControl {
        VisitControl::Continue
    }

    /// Visits a [`OrderByItemNode`] node.
    fn visit_order_by_item(&mut self, _node: &OrderByItemNode) -> VisitControl {
        VisitControl::Continue
    }

    /// Visits a [`LimitNode`] node.
    fn visit_limit(&mut self, _node: &LimitNode) -> VisitControl {
        VisitControl::Continue
    }

    /// Visits a [`OffsetNode`] node.
    fn visit_offset(&mut self, _node: &OffsetNode) -> VisitControl {
        VisitControl::Continue
    }

    /// Visits a [`ReturningNode`] node.
    fn visit_returning(&mut self, _node: &ReturningNode) -> VisitControl {
        VisitControl::Continue
    }

    /// Visits a [`OutputNode`] node.
    fn visit_output(&mut self, _node: &OutputNode) -> VisitControl {
        VisitControl::Continue
    }

    /// Visits a [`WithNode`] node.
    fn visit_with(&mut self, _node: &WithNode) -> VisitControl {
        VisitControl::Continue
    }

    /// Visits a [`CommonTableExpressionNode`] node.
    fn visit_common_table_expression(&mut self, _node: &CommonTableExpressionNode) -> VisitControl {
        VisitControl::Continue
    }

    /// Visits a [`CommonTableExpressionNameNode`] node.
    fn visit_common_table_expression_name(
        &mut self,
        _node: &CommonTableExpressionNameNode,
    ) -> VisitControl {
        VisitControl::Continue
    }

    /// Visits a [`ValuesNode`] node.
    fn visit_values(&mut self, _node: &ValuesNode) -> VisitControl {
        VisitControl::Continue
    }

    /// Visits a [`SetOperationNode`] node.
    fn visit_set_operation(&mut self, _node: &SetOperationNode) -> VisitControl {
        VisitControl::Continue
    }

    /// Visits a [`OnConflictNode`] node.
    fn visit_on_conflict(&mut self, _node: &OnConflictNode) -> VisitControl {
        VisitControl::Continue
    }

    /// Visits a [`OnDuplicateKeyNode`] node.
    fn visit_on_duplicate_key(&mut self, _node: &OnDuplicateKeyNode) -> VisitControl {
        VisitControl::Continue
    }

    /// Visits a [`OrActionNode`] node.
    fn visit_or_action(&mut self, _node: &OrActionNode) -> VisitControl {
        VisitControl::Continue
    }

    /// Visits a [`SelectModifierNode`] node.
    fn visit_select_modifier(&mut self, _node: &SelectModifierNode) -> VisitControl {
        VisitControl::Continue
    }

    /// Visits a [`ExplainNode`] node.
    fn visit_explain(&mut self, _node: &ExplainNode) -> VisitControl {
        VisitControl::Continue
    }

    /// Visits a [`TopNode`] node.
    fn visit_top(&mut self, _node: &TopNode) -> VisitControl {
        VisitControl::Continue
    }

    /// Visits a [`FetchNode`] node.
    fn visit_fetch(&mut self, _node: &FetchNode) -> VisitControl {
        VisitControl::Continue
    }

    /// Visits a [`MatchedNode`] node.
    fn visit_matched(&mut self, _node: &MatchedNode) -> VisitControl {
        VisitControl::Continue
    }

    /// Visits a [`ColumnUpdateNode`] node.
    fn visit_column_update(&mut self, _node: &ColumnUpdateNode) -> VisitControl {
        VisitControl::Continue
    }

    /// Visits a [`CreateTableNode`] node.
    fn visit_create_table(&mut self, _node: &CreateTableNode) -> VisitControl {
        VisitControl::Continue
    }

    /// Visits a [`ColumnDefinitionNode`] node.
    fn visit_column_definition(&mut self, _node: &ColumnDefinitionNode) -> VisitControl {
        VisitControl::Continue
    }

    /// Visits a [`AddColumnNode`] node.
    fn visit_add_column(&mut self, _node: &AddColumnNode) -> VisitControl {
        VisitControl::Continue
    }

    /// Visits a [`DropTableNode`] node.
    fn visit_drop_table(&mut self, _node: &DropTableNode) -> VisitControl {
        VisitControl::Continue
    }

    /// Visits a [`DataTypeNode`] node.
    fn visit_data_type(&mut self, _node: &DataTypeNode) -> VisitControl {
        VisitControl::Continue
    }

    /// Visits a [`CreateIndexNode`] node.
    fn visit_create_index(&mut self, _node: &CreateIndexNode) -> VisitControl {
        VisitControl::Continue
    }

    /// Visits a [`DropIndexNode`] node.
    fn visit_drop_index(&mut self, _node: &DropIndexNode) -> VisitControl {
        VisitControl::Continue
    }

    /// Visits a [`AddIndexNode`] node.
    fn visit_add_index(&mut self, _node: &AddIndexNode) -> VisitControl {
        VisitControl::Continue
    }

    /// Visits a [`ReferencesNode`] node.
    fn visit_references(&mut self, _node: &ReferencesNode) -> VisitControl {
        VisitControl::Continue
    }

    /// Visits a [`PrimaryKeyConstraintNode`] node.
    fn visit_primary_key_constraint(&mut self, _node: &PrimaryKeyConstraintNode) -> VisitControl {
        VisitControl::Continue
    }

    /// Visits a [`UniqueConstraintNode`] node.
    fn visit_unique_constraint(&mut self, _node: &UniqueConstraintNode) -> VisitControl {
        VisitControl::Continue
    }

    /// Visits a [`CheckConstraintNode`] node.
    fn visit_check_constraint(&mut self, _node: &CheckConstraintNode) -> VisitControl {
        VisitControl::Continue
    }

    /// Visits a [`ForeignKeyConstraintNode`] node.
    fn visit_foreign_key_constraint(&mut self, _node: &ForeignKeyConstraintNode) -> VisitControl {
        VisitControl::Continue
    }

    /// Visits a [`CreateSchemaNode`] node.
    fn visit_create_schema(&mut self, _node: &CreateSchemaNode) -> VisitControl {
        VisitControl::Continue
    }

    /// Visits a [`DropSchemaNode`] node.
    fn visit_drop_schema(&mut self, _node: &DropSchemaNode) -> VisitControl {
        VisitControl::Continue
    }

    /// Visits a [`AlterTableNode`] node.
    fn visit_alter_table(&mut self, _node: &AlterTableNode) -> VisitControl {
        VisitControl::Continue
    }

    /// Visits a [`ModifyColumnNode`] node.
    fn visit_modify_column(&mut self, _node: &ModifyColumnNode) -> VisitControl {
        VisitControl::Continue
    }

    /// Visits a [`DropColumnNode`] node.
    fn visit_drop_column(&mut self, _node: &DropColumnNode) -> VisitControl {
        VisitControl::Continue
    }

    /// Visits a [`RenameColumnNode`] node.
    fn visit_rename_column(&mut self, _node: &RenameColumnNode) -> VisitControl {
        VisitControl::Continue
    }

    /// Visits a [`AlterColumnNode`] node.
    fn visit_alter_column(&mut self, _node: &AlterColumnNode) -> VisitControl {
        VisitControl::Continue
    }

    /// Visits a [`AddConstraintNode`] node.
    fn visit_add_constraint(&mut self, _node: &AddConstraintNode) -> VisitControl {
        VisitControl::Continue
    }

    /// Visits a [`DropConstraintNode`] node.
    fn visit_drop_constraint(&mut self, _node: &DropConstraintNode) -> VisitControl {
        VisitControl::Continue
    }

    /// Visits a [`RenameConstraintNode`] node.
    fn visit_rename_constraint(&mut self, _node: &RenameConstraintNode) -> VisitControl {
        VisitControl::Continue
    }

    /// Visits a [`CreateViewNode`] node.
    fn visit_create_view(&mut self, _node: &CreateViewNode) -> VisitControl {
        VisitControl::Continue
    }

    /// Visits a [`RefreshMaterializedViewNode`] node.
    fn visit_refresh_materialized_view(
        &mut self,
        _node: &RefreshMaterializedViewNode,
    ) -> VisitControl {
        VisitControl::Continue
    }

    /// Visits a [`DropViewNode`] node.
    fn visit_drop_view(&mut self, _node: &DropViewNode) -> VisitControl {
        VisitControl::Continue
    }

    /// Visits a [`GeneratedNode`] node.
    fn visit_generated(&mut self, _node: &GeneratedNode) -> VisitControl {
        VisitControl::Continue
    }

    /// Visits a [`CreateTypeNode`] node.
    fn visit_create_type(&mut self, _node: &CreateTypeNode) -> VisitControl {
        VisitControl::Continue
    }

    /// Visits a [`DropTypeNode`] node.
    fn visit_drop_type(&mut self, _node: &DropTypeNode) -> VisitControl {
        VisitControl::Continue
    }

    /// Visits a [`AlterTypeNode`] node.
    fn visit_alter_type(&mut self, _node: &AlterTypeNode) -> VisitControl {
        VisitControl::Continue
    }

    /// Visits a [`AddValueNode`] node.
    fn visit_add_value(&mut self, _node: &AddValueNode) -> VisitControl {
        VisitControl::Continue
    }

    /// Visits a [`RenameValueNode`] node.
    fn visit_rename_value(&mut self, _node: &RenameValueNode) -> VisitControl {
        VisitControl::Continue
    }
}

/// Starts a deterministic, borrowing traversal of a single node.
///
/// Returns `VisitControl::Break` if traversal was terminated early.
pub fn walk_node_at<V: OperationNodeVisitor + ?Sized>(
    visitor: &mut V,
    node: &OperationNode,
) -> VisitControl {
    match node {
        OperationNode::IdentifierNode(node) => walk_identifier(visitor, node),
        OperationNode::SchemableIdentifierNode(node) => walk_schemable_identifier(visitor, node),
        OperationNode::RawNode(node) => walk_raw(visitor, node),
        OperationNode::SelectQueryNode(node) => walk_select_query(visitor, node),
        OperationNode::SelectionNode(node) => walk_selection(visitor, node),
        OperationNode::ReferenceNode(node) => walk_reference(visitor, node),
        OperationNode::ColumnNode(node) => walk_column(visitor, node),
        OperationNode::TableNode(node) => walk_table(visitor, node),
        OperationNode::AliasNode(node) => walk_alias(visitor, node),
        OperationNode::FromNode(node) => walk_from(visitor, node),
        OperationNode::SelectAllNode(node) => walk_select_all(visitor, node),
        OperationNode::AndNode(node) => walk_and(visitor, node),
        OperationNode::OrNode(node) => walk_or(visitor, node),
        OperationNode::ParensNode(node) => walk_parens(visitor, node),
        OperationNode::ValueNode(node) => walk_value(visitor, node),
        OperationNode::ValueListNode(node) => walk_value_list(visitor, node),
        OperationNode::PrimitiveValueListNode(node) => walk_primitive_value_list(visitor, node),
        OperationNode::JoinNode(node) => walk_join(visitor, node),
        OperationNode::OperatorNode(node) => walk_operator(visitor, node),
        OperationNode::WhereNode(node) => walk_where(visitor, node),
        OperationNode::InsertQueryNode(node) => walk_insert_query(visitor, node),
        OperationNode::DeleteQueryNode(node) => walk_delete_query(visitor, node),
        OperationNode::ReturningNode(node) => walk_returning(visitor, node),
        OperationNode::CreateTableNode(node) => walk_create_table(visitor, node),
        OperationNode::ColumnDefinitionNode(node) => walk_column_definition(visitor, node),
        OperationNode::AddColumnNode(node) => walk_add_column(visitor, node),
        OperationNode::DropTableNode(node) => walk_drop_table(visitor, node),
        OperationNode::DataTypeNode(node) => walk_data_type(visitor, node),
        OperationNode::OrderByNode(node) => walk_order_by(visitor, node),
        OperationNode::OrderByItemNode(node) => walk_order_by_item(visitor, node),
        OperationNode::GroupByNode(node) => walk_group_by(visitor, node),
        OperationNode::GroupByItemNode(node) => walk_group_by_item(visitor, node),
        OperationNode::UpdateQueryNode(node) => walk_update_query(visitor, node),
        OperationNode::ColumnUpdateNode(node) => walk_column_update(visitor, node),
        OperationNode::LimitNode(node) => walk_limit(visitor, node),
        OperationNode::OffsetNode(node) => walk_offset(visitor, node),
        OperationNode::OnConflictNode(node) => walk_on_conflict(visitor, node),
        OperationNode::OnDuplicateKeyNode(node) => walk_on_duplicate_key(visitor, node),
        OperationNode::CreateIndexNode(node) => walk_create_index(visitor, node),
        OperationNode::DropIndexNode(node) => walk_drop_index(visitor, node),
        OperationNode::ListNode(node) => walk_list(visitor, node),
        OperationNode::ReferencesNode(node) => walk_references(visitor, node),
        OperationNode::PrimaryKeyConstraintNode(node) => walk_primary_key_constraint(visitor, node),
        OperationNode::UniqueConstraintNode(node) => walk_unique_constraint(visitor, node),
        OperationNode::CheckConstraintNode(node) => walk_check_constraint(visitor, node),
        OperationNode::ForeignKeyConstraintNode(node) => walk_foreign_key_constraint(visitor, node),
        OperationNode::WithNode(node) => walk_with(visitor, node),
        OperationNode::CommonTableExpressionNode(node) => {
            walk_common_table_expression(visitor, node)
        }
        OperationNode::HavingNode(node) => walk_having(visitor, node),
        OperationNode::CreateSchemaNode(node) => walk_create_schema(visitor, node),
        OperationNode::DropSchemaNode(node) => walk_drop_schema(visitor, node),
        OperationNode::AlterTableNode(node) => walk_alter_table(visitor, node),
        OperationNode::ModifyColumnNode(node) => walk_modify_column(visitor, node),
        OperationNode::DropColumnNode(node) => walk_drop_column(visitor, node),
        OperationNode::RenameColumnNode(node) => walk_rename_column(visitor, node),
        OperationNode::AlterColumnNode(node) => walk_alter_column(visitor, node),
        OperationNode::AddConstraintNode(node) => walk_add_constraint(visitor, node),
        OperationNode::DropConstraintNode(node) => walk_drop_constraint(visitor, node),
        OperationNode::CreateViewNode(node) => walk_create_view(visitor, node),
        OperationNode::RefreshMaterializedViewNode(node) => {
            walk_refresh_materialized_view(visitor, node)
        }
        OperationNode::DropViewNode(node) => walk_drop_view(visitor, node),
        OperationNode::GeneratedNode(node) => walk_generated(visitor, node),
        OperationNode::DefaultValueNode(node) => walk_default_value(visitor, node),
        OperationNode::OnNode(node) => walk_on(visitor, node),
        OperationNode::ValuesNode(node) => walk_values(visitor, node),
        OperationNode::CommonTableExpressionNameNode(node) => {
            walk_common_table_expression_name(visitor, node)
        }
        OperationNode::SelectModifierNode(node) => walk_select_modifier(visitor, node),
        OperationNode::CreateTypeNode(node) => walk_create_type(visitor, node),
        OperationNode::DropTypeNode(node) => walk_drop_type(visitor, node),
        OperationNode::ExplainNode(node) => walk_explain(visitor, node),
        OperationNode::DefaultInsertValueNode(node) => walk_default_insert_value(visitor, node),
        OperationNode::AggregateFunctionNode(node) => walk_aggregate_function(visitor, node),
        OperationNode::OverNode(node) => walk_over(visitor, node),
        OperationNode::PartitionByNode(node) => walk_partition_by(visitor, node),
        OperationNode::PartitionByItemNode(node) => walk_partition_by_item(visitor, node),
        OperationNode::SetOperationNode(node) => walk_set_operation(visitor, node),
        OperationNode::BinaryOperationNode(node) => walk_binary_operation(visitor, node),
        OperationNode::UnaryOperationNode(node) => walk_unary_operation(visitor, node),
        OperationNode::UsingNode(node) => walk_using(visitor, node),
        OperationNode::FunctionNode(node) => walk_function(visitor, node),
        OperationNode::CaseNode(node) => walk_case(visitor, node),
        OperationNode::WhenNode(node) => walk_when(visitor, node),
        OperationNode::JSONReferenceNode(node) => walk_json_reference(visitor, node),
        OperationNode::JSONPathNode(node) => walk_json_path(visitor, node),
        OperationNode::JSONPathLegNode(node) => walk_json_path_leg(visitor, node),
        OperationNode::JSONOperatorChainNode(node) => walk_json_operator_chain(visitor, node),
        OperationNode::TupleNode(node) => walk_tuple(visitor, node),
        OperationNode::MergeQueryNode(node) => walk_merge_query(visitor, node),
        OperationNode::MatchedNode(node) => walk_matched(visitor, node),
        OperationNode::AddIndexNode(node) => walk_add_index(visitor, node),
        OperationNode::CastNode(node) => walk_cast(visitor, node),
        OperationNode::FetchNode(node) => walk_fetch(visitor, node),
        OperationNode::TopNode(node) => walk_top(visitor, node),
        OperationNode::OutputNode(node) => walk_output(visitor, node),
        OperationNode::OrActionNode(node) => walk_or_action(visitor, node),
        OperationNode::CollateNode(node) => walk_collate(visitor, node),
        OperationNode::RenameConstraintNode(node) => walk_rename_constraint(visitor, node),
        OperationNode::AlterTypeNode(node) => walk_alter_type(visitor, node),
        OperationNode::AddValueNode(node) => walk_add_value(visitor, node),
        OperationNode::RenameValueNode(node) => walk_rename_value(visitor, node),
    }
}

/// Starts a deterministic, borrowing traversal of a list of nodes.
///
/// Returns `VisitControl::Break` if traversal was terminated early.
pub fn walk_list_at<V: OperationNodeVisitor + ?Sized>(
    visitor: &mut V,
    nodes: &[OperationNode],
) -> VisitControl {
    for node in nodes {
        if walk_node_at(visitor, node) == VisitControl::Break {
            return VisitControl::Break;
        }
    }

    VisitControl::Continue
}
