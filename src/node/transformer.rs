//! Consuming typed operation-node transformer.
//!
//! Override a `transform_*` hook to customize a node type. The default
//! hook delegates to `default_transform_*`, which recursively transforms
//! children while moving every value without cloning. Overrides that want
//! the standard child transformation before customizing can call the
//! matching `default_transform_*` method explicitly.

use super::{
    OperationNode, common::*, expression::*, identifier::*, json::*, query::*, reference::*,
    schema::*, value::*,
};

/// Typed, consuming transformer over all 100 node types.
pub trait OperationNodeTransformer {
    // ----- Entry Point
    /// Dispatches an owned [`OperationNode`] to its typed transform hook.
    fn transform_operation_node(&mut self, node: OperationNode) -> OperationNode {
        match node {
            OperationNode::IdentifierNode(node) => {
                OperationNode::IdentifierNode(self.transform_identifier(node))
            }
            OperationNode::SchemableIdentifierNode(node) => {
                OperationNode::SchemableIdentifierNode(self.transform_schemable_identifier(node))
            }
            OperationNode::RawNode(node) => OperationNode::RawNode(self.transform_raw(node)),
            OperationNode::SelectQueryNode(node) => {
                OperationNode::SelectQueryNode(self.transform_select_query(node))
            }
            OperationNode::SelectionNode(node) => {
                OperationNode::SelectionNode(self.transform_selection(node))
            }
            OperationNode::ReferenceNode(node) => {
                OperationNode::ReferenceNode(self.transform_reference(node))
            }
            OperationNode::ColumnNode(node) => {
                OperationNode::ColumnNode(self.transform_column(node))
            }
            OperationNode::TableNode(node) => OperationNode::TableNode(self.transform_table(node)),
            OperationNode::AliasNode(node) => OperationNode::AliasNode(self.transform_alias(node)),
            OperationNode::FromNode(node) => OperationNode::FromNode(self.transform_from(node)),
            OperationNode::SelectAllNode(node) => {
                OperationNode::SelectAllNode(self.transform_select_all(node))
            }
            OperationNode::AndNode(node) => OperationNode::AndNode(self.transform_and(node)),
            OperationNode::OrNode(node) => OperationNode::OrNode(self.transform_or(node)),
            OperationNode::ParensNode(node) => {
                OperationNode::ParensNode(self.transform_parens(node))
            }
            OperationNode::ValueNode(node) => OperationNode::ValueNode(self.transform_value(node)),
            OperationNode::ValueListNode(node) => {
                OperationNode::ValueListNode(self.transform_value_list(node))
            }
            OperationNode::PrimitiveValueListNode(node) => {
                OperationNode::PrimitiveValueListNode(self.transform_primitive_value_list(node))
            }
            OperationNode::JoinNode(node) => OperationNode::JoinNode(self.transform_join(node)),
            OperationNode::OperatorNode(node) => {
                OperationNode::OperatorNode(self.transform_operator(node))
            }
            OperationNode::WhereNode(node) => OperationNode::WhereNode(self.transform_where(node)),
            OperationNode::InsertQueryNode(node) => {
                OperationNode::InsertQueryNode(self.transform_insert_query(node))
            }
            OperationNode::DeleteQueryNode(node) => {
                OperationNode::DeleteQueryNode(self.transform_delete_query(node))
            }
            OperationNode::ReturningNode(node) => {
                OperationNode::ReturningNode(self.transform_returning(node))
            }
            OperationNode::CreateTableNode(node) => {
                OperationNode::CreateTableNode(self.transform_create_table(node))
            }
            OperationNode::ColumnDefinitionNode(node) => {
                OperationNode::ColumnDefinitionNode(self.transform_column_definition(node))
            }
            OperationNode::AddColumnNode(node) => {
                OperationNode::AddColumnNode(self.transform_add_column(node))
            }
            OperationNode::DropTableNode(node) => {
                OperationNode::DropTableNode(self.transform_drop_table(node))
            }
            OperationNode::DataTypeNode(node) => {
                OperationNode::DataTypeNode(self.transform_data_type(node))
            }
            OperationNode::OrderByNode(node) => {
                OperationNode::OrderByNode(self.transform_order_by(node))
            }
            OperationNode::OrderByItemNode(node) => {
                OperationNode::OrderByItemNode(self.transform_order_by_item(node))
            }
            OperationNode::GroupByNode(node) => {
                OperationNode::GroupByNode(self.transform_group_by(node))
            }
            OperationNode::GroupByItemNode(node) => {
                OperationNode::GroupByItemNode(self.transform_group_by_item(node))
            }
            OperationNode::UpdateQueryNode(node) => {
                OperationNode::UpdateQueryNode(self.transform_update_query(node))
            }
            OperationNode::ColumnUpdateNode(node) => {
                OperationNode::ColumnUpdateNode(self.transform_column_update(node))
            }
            OperationNode::LimitNode(node) => OperationNode::LimitNode(self.transform_limit(node)),
            OperationNode::OffsetNode(node) => {
                OperationNode::OffsetNode(self.transform_offset(node))
            }
            OperationNode::OnConflictNode(node) => {
                OperationNode::OnConflictNode(self.transform_on_conflict(node))
            }
            OperationNode::OnDuplicateKeyNode(node) => {
                OperationNode::OnDuplicateKeyNode(self.transform_on_duplicate_key(node))
            }
            OperationNode::CreateIndexNode(node) => {
                OperationNode::CreateIndexNode(self.transform_create_index(node))
            }
            OperationNode::DropIndexNode(node) => {
                OperationNode::DropIndexNode(self.transform_drop_index(node))
            }
            OperationNode::ListNode(node) => OperationNode::ListNode(self.transform_list(node)),
            OperationNode::ReferencesNode(node) => {
                OperationNode::ReferencesNode(self.transform_references(node))
            }
            OperationNode::PrimaryKeyConstraintNode(node) => {
                OperationNode::PrimaryKeyConstraintNode(self.transform_primary_key_constraint(node))
            }
            OperationNode::UniqueConstraintNode(node) => {
                OperationNode::UniqueConstraintNode(self.transform_unique_constraint(node))
            }
            OperationNode::CheckConstraintNode(node) => {
                OperationNode::CheckConstraintNode(self.transform_check_constraint(node))
            }
            OperationNode::ForeignKeyConstraintNode(node) => {
                OperationNode::ForeignKeyConstraintNode(self.transform_foreign_key_constraint(node))
            }
            OperationNode::WithNode(node) => OperationNode::WithNode(self.transform_with(node)),
            OperationNode::CommonTableExpressionNode(node) => {
                OperationNode::CommonTableExpressionNode(
                    self.transform_common_table_expression(node),
                )
            }
            OperationNode::HavingNode(node) => {
                OperationNode::HavingNode(self.transform_having(node))
            }
            OperationNode::CreateSchemaNode(node) => {
                OperationNode::CreateSchemaNode(self.transform_create_schema(node))
            }
            OperationNode::DropSchemaNode(node) => {
                OperationNode::DropSchemaNode(self.transform_drop_schema(node))
            }
            OperationNode::AlterTableNode(node) => {
                OperationNode::AlterTableNode(self.transform_alter_table(node))
            }
            OperationNode::ModifyColumnNode(node) => {
                OperationNode::ModifyColumnNode(self.transform_modify_column(node))
            }
            OperationNode::DropColumnNode(node) => {
                OperationNode::DropColumnNode(self.transform_drop_column(node))
            }
            OperationNode::RenameColumnNode(node) => {
                OperationNode::RenameColumnNode(self.transform_rename_column(node))
            }
            OperationNode::AlterColumnNode(node) => {
                OperationNode::AlterColumnNode(self.transform_alter_column(node))
            }
            OperationNode::AddConstraintNode(node) => {
                OperationNode::AddConstraintNode(self.transform_add_constraint(node))
            }
            OperationNode::DropConstraintNode(node) => {
                OperationNode::DropConstraintNode(self.transform_drop_constraint(node))
            }
            OperationNode::CreateViewNode(node) => {
                OperationNode::CreateViewNode(self.transform_create_view(node))
            }
            OperationNode::RefreshMaterializedViewNode(node) => {
                OperationNode::RefreshMaterializedViewNode(
                    self.transform_refresh_materialized_view(node),
                )
            }
            OperationNode::DropViewNode(node) => {
                OperationNode::DropViewNode(self.transform_drop_view(node))
            }
            OperationNode::GeneratedNode(node) => {
                OperationNode::GeneratedNode(self.transform_generated(node))
            }
            OperationNode::DefaultValueNode(node) => {
                OperationNode::DefaultValueNode(self.transform_default_value(node))
            }
            OperationNode::OnNode(node) => OperationNode::OnNode(self.transform_on(node)),
            OperationNode::ValuesNode(node) => {
                OperationNode::ValuesNode(self.transform_values(node))
            }
            OperationNode::CommonTableExpressionNameNode(node) => {
                OperationNode::CommonTableExpressionNameNode(
                    self.transform_common_table_expression_name(node),
                )
            }
            OperationNode::SelectModifierNode(node) => {
                OperationNode::SelectModifierNode(self.transform_select_modifier(node))
            }
            OperationNode::CreateTypeNode(node) => {
                OperationNode::CreateTypeNode(self.transform_create_type(node))
            }
            OperationNode::DropTypeNode(node) => {
                OperationNode::DropTypeNode(self.transform_drop_type(node))
            }
            OperationNode::ExplainNode(node) => {
                OperationNode::ExplainNode(self.transform_explain(node))
            }
            OperationNode::DefaultInsertValueNode(node) => {
                OperationNode::DefaultInsertValueNode(self.transform_default_insert_value(node))
            }
            OperationNode::AggregateFunctionNode(node) => {
                OperationNode::AggregateFunctionNode(self.transform_aggregate_function(node))
            }
            OperationNode::OverNode(node) => OperationNode::OverNode(self.transform_over(node)),
            OperationNode::PartitionByNode(node) => {
                OperationNode::PartitionByNode(self.transform_partition_by(node))
            }
            OperationNode::PartitionByItemNode(node) => {
                OperationNode::PartitionByItemNode(self.transform_partition_by_item(node))
            }
            OperationNode::SetOperationNode(node) => {
                OperationNode::SetOperationNode(self.transform_set_operation(node))
            }
            OperationNode::BinaryOperationNode(node) => {
                OperationNode::BinaryOperationNode(self.transform_binary_operation(node))
            }
            OperationNode::UnaryOperationNode(node) => {
                OperationNode::UnaryOperationNode(self.transform_unary_operation(node))
            }
            OperationNode::UsingNode(node) => OperationNode::UsingNode(self.transform_using(node)),
            OperationNode::FunctionNode(node) => {
                OperationNode::FunctionNode(self.transform_function(node))
            }
            OperationNode::CaseNode(node) => OperationNode::CaseNode(self.transform_case(node)),
            OperationNode::WhenNode(node) => OperationNode::WhenNode(self.transform_when(node)),
            OperationNode::JSONReferenceNode(node) => {
                OperationNode::JSONReferenceNode(self.transform_json_reference(node))
            }
            OperationNode::JSONPathNode(node) => {
                OperationNode::JSONPathNode(self.transform_json_path(node))
            }
            OperationNode::JSONPathLegNode(node) => {
                OperationNode::JSONPathLegNode(self.transform_json_path_leg(node))
            }
            OperationNode::JSONOperatorChainNode(node) => {
                OperationNode::JSONOperatorChainNode(self.transform_json_operator_chain(node))
            }
            OperationNode::TupleNode(node) => OperationNode::TupleNode(self.transform_tuple(node)),
            OperationNode::MergeQueryNode(node) => {
                OperationNode::MergeQueryNode(self.transform_merge_query(node))
            }
            OperationNode::MatchedNode(node) => {
                OperationNode::MatchedNode(self.transform_matched(node))
            }
            OperationNode::AddIndexNode(node) => {
                OperationNode::AddIndexNode(self.transform_add_index(node))
            }
            OperationNode::CastNode(node) => OperationNode::CastNode(self.transform_cast(node)),
            OperationNode::FetchNode(node) => OperationNode::FetchNode(self.transform_fetch(node)),
            OperationNode::TopNode(node) => OperationNode::TopNode(self.transform_top(node)),
            OperationNode::OutputNode(node) => {
                OperationNode::OutputNode(self.transform_output(node))
            }
            OperationNode::OrActionNode(node) => {
                OperationNode::OrActionNode(self.transform_or_action(node))
            }
            OperationNode::CollateNode(node) => {
                OperationNode::CollateNode(self.transform_collate(node))
            }
            OperationNode::RenameConstraintNode(node) => {
                OperationNode::RenameConstraintNode(self.transform_rename_constraint(node))
            }
            OperationNode::AlterTypeNode(node) => {
                OperationNode::AlterTypeNode(self.transform_alter_type(node))
            }
            OperationNode::AddValueNode(node) => {
                OperationNode::AddValueNode(self.transform_add_value(node))
            }
            OperationNode::RenameValueNode(node) => {
                OperationNode::RenameValueNode(self.transform_rename_value(node))
            }
        }
    }

    // ----- Helpers
    /// Transforms a vector of arbitrary operation nodes in order.
    fn transform_node_vec(&mut self, nodes: Vec<OperationNode>) -> Vec<OperationNode> {
        nodes
            .into_iter()
            .map(|node| self.transform_operation_node(node))
            .collect()
    }

    /// Transforms an optional vector of arbitrary operation nodes.
    fn transform_opt_node_vec(
        &mut self,
        nodes: Option<Vec<OperationNode>>,
    ) -> Option<Vec<OperationNode>> {
        nodes.map(|nodes| self.transform_node_vec(nodes))
    }

    /// Transforms a boxed arbitrary operation node.
    fn transform_boxed_node(&mut self, node: Box<OperationNode>) -> Box<OperationNode> {
        Box::new(self.transform_operation_node(*node))
    }

    /// Transforms an optional boxed arbitrary operation node.
    fn transform_opt_boxed_node(
        &mut self,
        node: Option<Box<OperationNode>>,
    ) -> Option<Box<OperationNode>> {
        node.map(|node| self.transform_boxed_node(node))
    }

    /// Transforms every alternative of the `ReferenceColumnNode` union.
    fn transform_reference_column(&mut self, node: ReferenceColumnNode) -> ReferenceColumnNode {
        match node {
            ReferenceColumnNode::Column(child) => {
                ReferenceColumnNode::Column(self.transform_column(child))
            }
            ReferenceColumnNode::SelectAll(child) => {
                ReferenceColumnNode::SelectAll(self.transform_select_all(child))
            }
        }
    }

    /// Transforms every alternative of the `SimpleReferenceExpressionNode` union.
    fn transform_simple_reference_expression(
        &mut self,
        node: SimpleReferenceExpressionNode,
    ) -> SimpleReferenceExpressionNode {
        match node {
            SimpleReferenceExpressionNode::Column(child) => {
                SimpleReferenceExpressionNode::Column(self.transform_column(child))
            }
            SimpleReferenceExpressionNode::Reference(child) => {
                SimpleReferenceExpressionNode::Reference(self.transform_reference(child))
            }
            SimpleReferenceExpressionNode::Expression(child) => {
                SimpleReferenceExpressionNode::Expression(self.transform_boxed_node(child))
            }
        }
    }

    /// Transforms every alternative of the `JsonTraversalNode` union.
    fn transform_json_traversal(&mut self, node: JsonTraversalNode) -> JsonTraversalNode {
        match node {
            JsonTraversalNode::Path(child) => {
                JsonTraversalNode::Path(self.transform_json_path(child))
            }
            JsonTraversalNode::OperatorChain(child) => {
                JsonTraversalNode::OperatorChain(self.transform_json_operator_chain(child))
            }
        }
    }

    /// Transforms every alternative of the `SelectionExpressionNode` union.
    fn transform_selection_expression(
        &mut self,
        node: SelectionExpressionNode,
    ) -> SelectionExpressionNode {
        match node {
            SelectionExpressionNode::Column(child) => {
                SelectionExpressionNode::Column(self.transform_column(child))
            }
            SelectionExpressionNode::Reference(child) => {
                SelectionExpressionNode::Reference(self.transform_reference(child))
            }
            SelectionExpressionNode::Alias(child) => {
                SelectionExpressionNode::Alias(self.transform_alias(child))
            }
            SelectionExpressionNode::SelectAll(child) => {
                SelectionExpressionNode::SelectAll(self.transform_select_all(child))
            }
            SelectionExpressionNode::Expression(child) => {
                SelectionExpressionNode::Expression(self.transform_boxed_node(child))
            }
        }
    }

    /// Transforms every alternative of the `ValuesItemNode` union.
    fn transform_values_item(&mut self, node: ValuesItemNode) -> ValuesItemNode {
        match node {
            ValuesItemNode::ValueList(child) => {
                ValuesItemNode::ValueList(self.transform_value_list(child))
            }
            ValuesItemNode::PrimitiveValueList(child) => {
                ValuesItemNode::PrimitiveValueList(self.transform_primitive_value_list(child))
            }
        }
    }

    /// Transforms every alternative of the `MergeTargetNode` union.
    fn transform_merge_target(&mut self, node: MergeTargetNode) -> MergeTargetNode {
        match node {
            MergeTargetNode::Table(child) => MergeTargetNode::Table(self.transform_table(child)),
            MergeTargetNode::Alias(child) => MergeTargetNode::Alias(self.transform_alias(child)),
        }
    }

    /// Transforms every alternative of the `ConstraintNode` union.
    fn transform_constraint(&mut self, node: ConstraintNode) -> ConstraintNode {
        match node {
            ConstraintNode::PrimaryKey(child) => {
                ConstraintNode::PrimaryKey(self.transform_primary_key_constraint(child))
            }
            ConstraintNode::Unique(child) => {
                ConstraintNode::Unique(self.transform_unique_constraint(child))
            }
            ConstraintNode::Check(child) => {
                ConstraintNode::Check(self.transform_check_constraint(child))
            }
            ConstraintNode::ForeignKey(child) => {
                ConstraintNode::ForeignKey(self.transform_foreign_key_constraint(child))
            }
        }
    }

    /// Transforms every alternative of the `AlterTableColumnAlterationNode` union.
    fn transform_alter_table_column_alteration(
        &mut self,
        node: AlterTableColumnAlterationNode,
    ) -> AlterTableColumnAlterationNode {
        match node {
            AlterTableColumnAlterationNode::RenameColumn(child) => {
                AlterTableColumnAlterationNode::RenameColumn(self.transform_rename_column(child))
            }
            AlterTableColumnAlterationNode::AddColumn(child) => {
                AlterTableColumnAlterationNode::AddColumn(self.transform_add_column(child))
            }
            AlterTableColumnAlterationNode::DropColumn(child) => {
                AlterTableColumnAlterationNode::DropColumn(self.transform_drop_column(child))
            }
            AlterTableColumnAlterationNode::AlterColumn(child) => {
                AlterTableColumnAlterationNode::AlterColumn(self.transform_alter_column(child))
            }
            AlterTableColumnAlterationNode::AddConstraint(child) => {
                AlterTableColumnAlterationNode::AddConstraint(self.transform_add_constraint(child))
            }
            AlterTableColumnAlterationNode::DropConstraint(child) => {
                AlterTableColumnAlterationNode::DropConstraint(
                    self.transform_drop_constraint(child),
                )
            }
            AlterTableColumnAlterationNode::AddIndex(child) => {
                AlterTableColumnAlterationNode::AddIndex(self.transform_add_index(child))
            }
            AlterTableColumnAlterationNode::DropIndex(child) => {
                AlterTableColumnAlterationNode::DropIndex(self.transform_drop_index(child))
            }
            AlterTableColumnAlterationNode::ModifyColumn(child) => {
                AlterTableColumnAlterationNode::ModifyColumn(self.transform_modify_column(child))
            }
        }
    }

    /// Transforms every alternative of the `CreateViewAsNode` union.
    fn transform_create_view_as(&mut self, node: CreateViewAsNode) -> CreateViewAsNode {
        match node {
            CreateViewAsNode::SelectQuery(child) => {
                CreateViewAsNode::SelectQuery(self.transform_select_query(child))
            }
            CreateViewAsNode::Raw(child) => CreateViewAsNode::Raw(self.transform_raw(child)),
        }
    }

    // ----- Identifiers and references
    /// Transforms a [`IdentifierNode`] node.
    fn transform_identifier(&mut self, node: IdentifierNode) -> IdentifierNode {
        self.default_transform_identifier(node)
    }

    /// Default recursive transformation for [`IdentifierNode`].
    fn default_transform_identifier(&mut self, node: IdentifierNode) -> IdentifierNode {
        IdentifierNode { name: node.name }
    }

    /// Transforms a [`SchemableIdentifierNode`] node.
    fn transform_schemable_identifier(
        &mut self,
        node: SchemableIdentifierNode,
    ) -> SchemableIdentifierNode {
        self.default_transform_schemable_identifier(node)
    }

    /// Default recursive transformation for [`SchemableIdentifierNode`].
    fn default_transform_schemable_identifier(
        &mut self,
        node: SchemableIdentifierNode,
    ) -> SchemableIdentifierNode {
        SchemableIdentifierNode {
            schema: node.schema.map(|child| self.transform_identifier(child)),
            identifier: self.transform_identifier(node.identifier),
        }
    }

    /// Transforms a [`RawNode`] node.
    fn transform_raw(&mut self, node: RawNode) -> RawNode {
        self.default_transform_raw(node)
    }

    /// Default recursive transformation for [`RawNode`].
    fn default_transform_raw(&mut self, node: RawNode) -> RawNode {
        RawNode {
            sql_fragments: node.sql_fragments,
            parameters: self.transform_node_vec(node.parameters),
        }
    }

    /// Transforms a [`ReferenceNode`] node.
    fn transform_reference(&mut self, node: ReferenceNode) -> ReferenceNode {
        self.default_transform_reference(node)
    }

    /// Default recursive transformation for [`ReferenceNode`].
    fn default_transform_reference(&mut self, node: ReferenceNode) -> ReferenceNode {
        ReferenceNode {
            column: self.transform_reference_column(node.column),
            table: node.table.map(|child| self.transform_table(child)),
        }
    }

    /// Transforms a [`ColumnNode`] node.
    fn transform_column(&mut self, node: ColumnNode) -> ColumnNode {
        self.default_transform_column(node)
    }

    /// Default recursive transformation for [`ColumnNode`].
    fn default_transform_column(&mut self, node: ColumnNode) -> ColumnNode {
        ColumnNode {
            column: self.transform_identifier(node.column),
        }
    }

    /// Transforms a [`TableNode`] node.
    fn transform_table(&mut self, node: TableNode) -> TableNode {
        self.default_transform_table(node)
    }

    /// Default recursive transformation for [`TableNode`].
    fn default_transform_table(&mut self, node: TableNode) -> TableNode {
        TableNode {
            table: self.transform_schemable_identifier(node.table),
        }
    }

    /// Transforms a [`AliasNode`] node.
    fn transform_alias(&mut self, node: AliasNode) -> AliasNode {
        self.default_transform_alias(node)
    }

    /// Default recursive transformation for [`AliasNode`].
    fn default_transform_alias(&mut self, node: AliasNode) -> AliasNode {
        AliasNode {
            node: self.transform_boxed_node(node.node),
            alias: self.transform_boxed_node(node.alias),
        }
    }

    /// Transforms a [`SelectAllNode`] node.
    fn transform_select_all(&mut self, node: SelectAllNode) -> SelectAllNode {
        self.default_transform_select_all(node)
    }

    /// Default recursive transformation for [`SelectAllNode`].
    fn default_transform_select_all(&mut self, node: SelectAllNode) -> SelectAllNode {
        node
    }

    // ----- Values
    /// Transforms a [`ValueNode`] node.
    fn transform_value(&mut self, node: ValueNode) -> ValueNode {
        self.default_transform_value(node)
    }

    /// Default recursive transformation for [`ValueNode`].
    fn default_transform_value(&mut self, node: ValueNode) -> ValueNode {
        ValueNode {
            value: node.value,
            immediate: node.immediate,
        }
    }

    /// Transforms a [`ValueListNode`] node.
    fn transform_value_list(&mut self, node: ValueListNode) -> ValueListNode {
        self.default_transform_value_list(node)
    }

    /// Default recursive transformation for [`ValueListNode`].
    fn default_transform_value_list(&mut self, node: ValueListNode) -> ValueListNode {
        ValueListNode {
            values: self.transform_node_vec(node.values),
        }
    }

    /// Transforms a [`PrimitiveValueListNode`] node.
    fn transform_primitive_value_list(
        &mut self,
        node: PrimitiveValueListNode,
    ) -> PrimitiveValueListNode {
        self.default_transform_primitive_value_list(node)
    }

    /// Default recursive transformation for [`PrimitiveValueListNode`].
    fn default_transform_primitive_value_list(
        &mut self,
        node: PrimitiveValueListNode,
    ) -> PrimitiveValueListNode {
        PrimitiveValueListNode {
            values: node.values,
        }
    }

    /// Transforms a [`ListNode`] node.
    fn transform_list(&mut self, node: ListNode) -> ListNode {
        self.default_transform_list(node)
    }

    /// Default recursive transformation for [`ListNode`].
    fn default_transform_list(&mut self, node: ListNode) -> ListNode {
        ListNode {
            items: self.transform_node_vec(node.items),
        }
    }

    /// Transforms a [`DefaultValueNode`] node.
    fn transform_default_value(&mut self, node: DefaultValueNode) -> DefaultValueNode {
        self.default_transform_default_value(node)
    }

    /// Default recursive transformation for [`DefaultValueNode`].
    fn default_transform_default_value(&mut self, node: DefaultValueNode) -> DefaultValueNode {
        DefaultValueNode {
            default_value: self.transform_boxed_node(node.default_value),
        }
    }

    /// Transforms a [`DefaultInsertValueNode`] node.
    fn transform_default_insert_value(
        &mut self,
        node: DefaultInsertValueNode,
    ) -> DefaultInsertValueNode {
        self.default_transform_default_insert_value(node)
    }

    /// Default recursive transformation for [`DefaultInsertValueNode`].
    fn default_transform_default_insert_value(
        &mut self,
        node: DefaultInsertValueNode,
    ) -> DefaultInsertValueNode {
        node
    }

    // ----- Expressions
    /// Transforms a [`AndNode`] node.
    fn transform_and(&mut self, node: AndNode) -> AndNode {
        self.default_transform_and(node)
    }

    /// Default recursive transformation for [`AndNode`].
    fn default_transform_and(&mut self, node: AndNode) -> AndNode {
        AndNode {
            left: self.transform_boxed_node(node.left),
            right: self.transform_boxed_node(node.right),
        }
    }

    /// Transforms a [`OrNode`] node.
    fn transform_or(&mut self, node: OrNode) -> OrNode {
        self.default_transform_or(node)
    }

    /// Default recursive transformation for [`OrNode`].
    fn default_transform_or(&mut self, node: OrNode) -> OrNode {
        OrNode {
            left: self.transform_boxed_node(node.left),
            right: self.transform_boxed_node(node.right),
        }
    }

    /// Transforms a [`ParensNode`] node.
    fn transform_parens(&mut self, node: ParensNode) -> ParensNode {
        self.default_transform_parens(node)
    }

    /// Default recursive transformation for [`ParensNode`].
    fn default_transform_parens(&mut self, node: ParensNode) -> ParensNode {
        ParensNode {
            node: self.transform_boxed_node(node.node),
        }
    }

    /// Transforms a [`OperatorNode`] node.
    fn transform_operator(&mut self, node: OperatorNode) -> OperatorNode {
        self.default_transform_operator(node)
    }

    /// Default recursive transformation for [`OperatorNode`].
    fn default_transform_operator(&mut self, node: OperatorNode) -> OperatorNode {
        OperatorNode {
            operator: node.operator,
        }
    }

    /// Transforms a [`BinaryOperationNode`] node.
    fn transform_binary_operation(&mut self, node: BinaryOperationNode) -> BinaryOperationNode {
        self.default_transform_binary_operation(node)
    }

    /// Default recursive transformation for [`BinaryOperationNode`].
    fn default_transform_binary_operation(
        &mut self,
        node: BinaryOperationNode,
    ) -> BinaryOperationNode {
        BinaryOperationNode {
            left_operand: self.transform_boxed_node(node.left_operand),
            operator: self.transform_boxed_node(node.operator),
            right_operand: self.transform_boxed_node(node.right_operand),
        }
    }

    /// Transforms a [`UnaryOperationNode`] node.
    fn transform_unary_operation(&mut self, node: UnaryOperationNode) -> UnaryOperationNode {
        self.default_transform_unary_operation(node)
    }

    /// Default recursive transformation for [`UnaryOperationNode`].
    fn default_transform_unary_operation(
        &mut self,
        node: UnaryOperationNode,
    ) -> UnaryOperationNode {
        UnaryOperationNode {
            operator: self.transform_boxed_node(node.operator),
            operand: self.transform_boxed_node(node.operand),
        }
    }

    /// Transforms a [`FunctionNode`] node.
    fn transform_function(&mut self, node: FunctionNode) -> FunctionNode {
        self.default_transform_function(node)
    }

    /// Default recursive transformation for [`FunctionNode`].
    fn default_transform_function(&mut self, node: FunctionNode) -> FunctionNode {
        FunctionNode {
            func: node.func,
            arguments: self.transform_node_vec(node.arguments),
        }
    }

    /// Transforms a [`AggregateFunctionNode`] node.
    fn transform_aggregate_function(
        &mut self,
        node: AggregateFunctionNode,
    ) -> AggregateFunctionNode {
        self.default_transform_aggregate_function(node)
    }

    /// Default recursive transformation for [`AggregateFunctionNode`].
    fn default_transform_aggregate_function(
        &mut self,
        node: AggregateFunctionNode,
    ) -> AggregateFunctionNode {
        AggregateFunctionNode {
            func: node.func,
            aggregated: self.transform_node_vec(node.aggregated),
            distinct: node.distinct,
            order_by: node.order_by.map(|child| self.transform_order_by(child)),
            within_group: node
                .within_group
                .map(|child| self.transform_order_by(child)),
            filter: node.filter.map(|child| self.transform_where(child)),
            over: node.over.map(|child| self.transform_over(child)),
        }
    }

    /// Transforms a [`OverNode`] node.
    fn transform_over(&mut self, node: OverNode) -> OverNode {
        self.default_transform_over(node)
    }

    /// Default recursive transformation for [`OverNode`].
    fn default_transform_over(&mut self, node: OverNode) -> OverNode {
        OverNode {
            frame: node.frame,
            order_by: node.order_by.map(|child| self.transform_order_by(child)),
            partition_by: node
                .partition_by
                .map(|child| self.transform_partition_by(child)),
        }
    }

    /// Transforms a [`PartitionByNode`] node.
    fn transform_partition_by(&mut self, node: PartitionByNode) -> PartitionByNode {
        self.default_transform_partition_by(node)
    }

    /// Default recursive transformation for [`PartitionByNode`].
    fn default_transform_partition_by(&mut self, node: PartitionByNode) -> PartitionByNode {
        PartitionByNode {
            items: node
                .items
                .into_iter()
                .map(|child| self.transform_partition_by_item(child))
                .collect(),
        }
    }

    /// Transforms a [`PartitionByItemNode`] node.
    fn transform_partition_by_item(&mut self, node: PartitionByItemNode) -> PartitionByItemNode {
        self.default_transform_partition_by_item(node)
    }

    /// Default recursive transformation for [`PartitionByItemNode`].
    fn default_transform_partition_by_item(
        &mut self,
        node: PartitionByItemNode,
    ) -> PartitionByItemNode {
        PartitionByItemNode {
            partition_by: self.transform_simple_reference_expression(node.partition_by),
        }
    }

    /// Transforms a [`CaseNode`] node.
    fn transform_case(&mut self, node: CaseNode) -> CaseNode {
        self.default_transform_case(node)
    }

    /// Default recursive transformation for [`CaseNode`].
    fn default_transform_case(&mut self, node: CaseNode) -> CaseNode {
        CaseNode {
            value: self.transform_opt_boxed_node(node.value),
            when: node.when.map(|children| {
                children
                    .into_iter()
                    .map(|child| self.transform_when(child))
                    .collect()
            }),
            else_result: self.transform_opt_boxed_node(node.else_result),
            is_statement: node.is_statement,
        }
    }

    /// Transforms a [`WhenNode`] node.
    fn transform_when(&mut self, node: WhenNode) -> WhenNode {
        self.default_transform_when(node)
    }

    /// Default recursive transformation for [`WhenNode`].
    fn default_transform_when(&mut self, node: WhenNode) -> WhenNode {
        WhenNode {
            condition: self.transform_boxed_node(node.condition),
            result: self.transform_opt_boxed_node(node.result),
        }
    }

    /// Transforms a [`CastNode`] node.
    fn transform_cast(&mut self, node: CastNode) -> CastNode {
        self.default_transform_cast(node)
    }

    /// Default recursive transformation for [`CastNode`].
    fn default_transform_cast(&mut self, node: CastNode) -> CastNode {
        CastNode {
            expression: self.transform_boxed_node(node.expression),
            data_type: self.transform_boxed_node(node.data_type),
        }
    }

    /// Transforms a [`CollateNode`] node.
    fn transform_collate(&mut self, node: CollateNode) -> CollateNode {
        self.default_transform_collate(node)
    }

    /// Default recursive transformation for [`CollateNode`].
    fn default_transform_collate(&mut self, node: CollateNode) -> CollateNode {
        CollateNode {
            collation: self.transform_identifier(node.collation),
        }
    }

    /// Transforms a [`TupleNode`] node.
    fn transform_tuple(&mut self, node: TupleNode) -> TupleNode {
        self.default_transform_tuple(node)
    }

    /// Default recursive transformation for [`TupleNode`].
    fn default_transform_tuple(&mut self, node: TupleNode) -> TupleNode {
        TupleNode {
            values: self.transform_node_vec(node.values),
        }
    }

    // ----- JSON
    /// Transforms a [`JSONReferenceNode`] node.
    fn transform_json_reference(&mut self, node: JSONReferenceNode) -> JSONReferenceNode {
        self.default_transform_json_reference(node)
    }

    /// Default recursive transformation for [`JSONReferenceNode`].
    fn default_transform_json_reference(&mut self, node: JSONReferenceNode) -> JSONReferenceNode {
        JSONReferenceNode {
            reference: self.transform_reference(node.reference),
            traversal: self.transform_json_traversal(node.traversal),
        }
    }

    /// Transforms a [`JSONPathNode`] node.
    fn transform_json_path(&mut self, node: JSONPathNode) -> JSONPathNode {
        self.default_transform_json_path(node)
    }

    /// Default recursive transformation for [`JSONPathNode`].
    fn default_transform_json_path(&mut self, node: JSONPathNode) -> JSONPathNode {
        JSONPathNode {
            in_operator: node.in_operator.map(|child| self.transform_operator(child)),
            path_legs: node
                .path_legs
                .into_iter()
                .map(|child| self.transform_json_path_leg(child))
                .collect(),
        }
    }

    /// Transforms a [`JSONPathLegNode`] node.
    fn transform_json_path_leg(&mut self, node: JSONPathLegNode) -> JSONPathLegNode {
        self.default_transform_json_path_leg(node)
    }

    /// Default recursive transformation for [`JSONPathLegNode`].
    fn default_transform_json_path_leg(&mut self, node: JSONPathLegNode) -> JSONPathLegNode {
        JSONPathLegNode {
            leg_type: node.leg_type,
            value: node.value,
        }
    }

    /// Transforms a [`JSONOperatorChainNode`] node.
    fn transform_json_operator_chain(
        &mut self,
        node: JSONOperatorChainNode,
    ) -> JSONOperatorChainNode {
        self.default_transform_json_operator_chain(node)
    }

    /// Default recursive transformation for [`JSONOperatorChainNode`].
    fn default_transform_json_operator_chain(
        &mut self,
        node: JSONOperatorChainNode,
    ) -> JSONOperatorChainNode {
        JSONOperatorChainNode {
            operator: self.transform_operator(node.operator),
            values: node
                .values
                .into_iter()
                .map(|child| self.transform_value(child))
                .collect(),
        }
    }

    // ----- Statements
    /// Transforms a [`SelectQueryNode`] node.
    fn transform_select_query(&mut self, node: SelectQueryNode) -> SelectQueryNode {
        self.default_transform_select_query(node)
    }

    /// Default recursive transformation for [`SelectQueryNode`].
    fn default_transform_select_query(&mut self, node: SelectQueryNode) -> SelectQueryNode {
        SelectQueryNode {
            from: node.from.map(|child| self.transform_from(child)),
            selections: node.selections.map(|children| {
                children
                    .into_iter()
                    .map(|child| self.transform_selection(child))
                    .collect()
            }),
            distinct_on: self.transform_opt_node_vec(node.distinct_on),
            joins: node.joins.map(|children| {
                children
                    .into_iter()
                    .map(|child| self.transform_join(child))
                    .collect()
            }),
            group_by: node.group_by.map(|child| self.transform_group_by(child)),
            order_by: node.order_by.map(|child| self.transform_order_by(child)),
            filter: node.filter.map(|child| self.transform_where(child)),
            front_modifiers: node.front_modifiers.map(|children| {
                children
                    .into_iter()
                    .map(|child| self.transform_select_modifier(child))
                    .collect()
            }),
            end_modifiers: node.end_modifiers.map(|children| {
                children
                    .into_iter()
                    .map(|child| self.transform_select_modifier(child))
                    .collect()
            }),
            limit: node.limit.map(|child| self.transform_limit(child)),
            offset: node.offset.map(|child| self.transform_offset(child)),
            with: node.with.map(|child| self.transform_with(child)),
            having: node.having.map(|child| self.transform_having(child)),
            explain: node.explain.map(|child| self.transform_explain(child)),
            set_operations: node.set_operations.map(|children| {
                children
                    .into_iter()
                    .map(|child| self.transform_set_operation(child))
                    .collect()
            }),
            fetch: node.fetch.map(|child| self.transform_fetch(child)),
            top: node.top.map(|child| self.transform_top(child)),
        }
    }

    /// Transforms a [`InsertQueryNode`] node.
    fn transform_insert_query(&mut self, node: InsertQueryNode) -> InsertQueryNode {
        self.default_transform_insert_query(node)
    }

    /// Default recursive transformation for [`InsertQueryNode`].
    fn default_transform_insert_query(&mut self, node: InsertQueryNode) -> InsertQueryNode {
        InsertQueryNode {
            into: node.into.map(|child| self.transform_table(child)),
            columns: node.columns.map(|children| {
                children
                    .into_iter()
                    .map(|child| self.transform_column(child))
                    .collect()
            }),
            values: self.transform_opt_boxed_node(node.values),
            returning: node.returning.map(|child| self.transform_returning(child)),
            on_conflict: node
                .on_conflict
                .map(|child| self.transform_on_conflict(child)),
            on_duplicate_key: node
                .on_duplicate_key
                .map(|child| self.transform_on_duplicate_key(child)),
            with: node.with.map(|child| self.transform_with(child)),
            or_action: node.or_action.map(|child| self.transform_or_action(child)),
            replace: node.replace,
            explain: node.explain.map(|child| self.transform_explain(child)),
            default_values: node.default_values,
            end_modifiers: self.transform_opt_node_vec(node.end_modifiers),
            top: node.top.map(|child| self.transform_top(child)),
            output: node.output.map(|child| self.transform_output(child)),
        }
    }

    /// Transforms a [`UpdateQueryNode`] node.
    fn transform_update_query(&mut self, node: UpdateQueryNode) -> UpdateQueryNode {
        self.default_transform_update_query(node)
    }

    /// Default recursive transformation for [`UpdateQueryNode`].
    fn default_transform_update_query(&mut self, node: UpdateQueryNode) -> UpdateQueryNode {
        UpdateQueryNode {
            table: self.transform_opt_boxed_node(node.table),
            from: node.from.map(|child| self.transform_from(child)),
            joins: node.joins.map(|children| {
                children
                    .into_iter()
                    .map(|child| self.transform_join(child))
                    .collect()
            }),
            filter: node.filter.map(|child| self.transform_where(child)),
            updates: node.updates.map(|children| {
                children
                    .into_iter()
                    .map(|child| self.transform_column_update(child))
                    .collect()
            }),
            returning: node.returning.map(|child| self.transform_returning(child)),
            with: node.with.map(|child| self.transform_with(child)),
            explain: node.explain.map(|child| self.transform_explain(child)),
            end_modifiers: self.transform_opt_node_vec(node.end_modifiers),
            limit: node.limit.map(|child| self.transform_limit(child)),
            top: node.top.map(|child| self.transform_top(child)),
            output: node.output.map(|child| self.transform_output(child)),
            order_by: node.order_by.map(|child| self.transform_order_by(child)),
        }
    }

    /// Transforms a [`DeleteQueryNode`] node.
    fn transform_delete_query(&mut self, node: DeleteQueryNode) -> DeleteQueryNode {
        self.default_transform_delete_query(node)
    }

    /// Default recursive transformation for [`DeleteQueryNode`].
    fn default_transform_delete_query(&mut self, node: DeleteQueryNode) -> DeleteQueryNode {
        DeleteQueryNode {
            from: self.transform_from(node.from),
            using: node.using.map(|child| self.transform_using(child)),
            joins: node.joins.map(|children| {
                children
                    .into_iter()
                    .map(|child| self.transform_join(child))
                    .collect()
            }),
            filter: node.filter.map(|child| self.transform_where(child)),
            returning: node.returning.map(|child| self.transform_returning(child)),
            with: node.with.map(|child| self.transform_with(child)),
            order_by: node.order_by.map(|child| self.transform_order_by(child)),
            limit: node.limit.map(|child| self.transform_limit(child)),
            explain: node.explain.map(|child| self.transform_explain(child)),
            end_modifiers: self.transform_opt_node_vec(node.end_modifiers),
            top: node.top.map(|child| self.transform_top(child)),
            output: node.output.map(|child| self.transform_output(child)),
        }
    }

    /// Transforms a [`MergeQueryNode`] node.
    fn transform_merge_query(&mut self, node: MergeQueryNode) -> MergeQueryNode {
        self.default_transform_merge_query(node)
    }

    /// Default recursive transformation for [`MergeQueryNode`].
    fn default_transform_merge_query(&mut self, node: MergeQueryNode) -> MergeQueryNode {
        MergeQueryNode {
            into: self.transform_merge_target(node.into),
            using: node.using.map(|child| self.transform_join(child)),
            whens: node.whens.map(|children| {
                children
                    .into_iter()
                    .map(|child| self.transform_when(child))
                    .collect()
            }),
            with: node.with.map(|child| self.transform_with(child)),
            top: node.top.map(|child| self.transform_top(child)),
            returning: node.returning.map(|child| self.transform_returning(child)),
            output: node.output.map(|child| self.transform_output(child)),
            explain: node.explain.map(|child| self.transform_explain(child)),
            end_modifiers: self.transform_opt_node_vec(node.end_modifiers),
        }
    }

    // ----- Query clauses
    /// Transforms a [`SelectionNode`] node.
    fn transform_selection(&mut self, node: SelectionNode) -> SelectionNode {
        self.default_transform_selection(node)
    }

    /// Default recursive transformation for [`SelectionNode`].
    fn default_transform_selection(&mut self, node: SelectionNode) -> SelectionNode {
        SelectionNode {
            selection: self.transform_selection_expression(node.selection),
        }
    }

    /// Transforms a [`FromNode`] node.
    fn transform_from(&mut self, node: FromNode) -> FromNode {
        self.default_transform_from(node)
    }

    /// Default recursive transformation for [`FromNode`].
    fn default_transform_from(&mut self, node: FromNode) -> FromNode {
        FromNode {
            froms: self.transform_node_vec(node.froms),
        }
    }

    /// Transforms a [`JoinNode`] node.
    fn transform_join(&mut self, node: JoinNode) -> JoinNode {
        self.default_transform_join(node)
    }

    /// Default recursive transformation for [`JoinNode`].
    fn default_transform_join(&mut self, node: JoinNode) -> JoinNode {
        JoinNode {
            join_type: node.join_type,
            table: self.transform_boxed_node(node.table),
            on: node.on.map(|child| self.transform_on(child)),
        }
    }

    /// Transforms a [`OnNode`] node.
    fn transform_on(&mut self, node: OnNode) -> OnNode {
        self.default_transform_on(node)
    }

    /// Default recursive transformation for [`OnNode`].
    fn default_transform_on(&mut self, node: OnNode) -> OnNode {
        OnNode {
            on: self.transform_boxed_node(node.on),
        }
    }

    /// Transforms a [`UsingNode`] node.
    fn transform_using(&mut self, node: UsingNode) -> UsingNode {
        self.default_transform_using(node)
    }

    /// Default recursive transformation for [`UsingNode`].
    fn default_transform_using(&mut self, node: UsingNode) -> UsingNode {
        UsingNode {
            tables: self.transform_node_vec(node.tables),
        }
    }

    /// Transforms a [`WhereNode`] node.
    fn transform_where(&mut self, node: WhereNode) -> WhereNode {
        self.default_transform_where(node)
    }

    /// Default recursive transformation for [`WhereNode`].
    fn default_transform_where(&mut self, node: WhereNode) -> WhereNode {
        WhereNode {
            filter: self.transform_boxed_node(node.filter),
        }
    }

    /// Transforms a [`HavingNode`] node.
    fn transform_having(&mut self, node: HavingNode) -> HavingNode {
        self.default_transform_having(node)
    }

    /// Default recursive transformation for [`HavingNode`].
    fn default_transform_having(&mut self, node: HavingNode) -> HavingNode {
        HavingNode {
            having: self.transform_boxed_node(node.having),
        }
    }

    /// Transforms a [`GroupByNode`] node.
    fn transform_group_by(&mut self, node: GroupByNode) -> GroupByNode {
        self.default_transform_group_by(node)
    }

    /// Default recursive transformation for [`GroupByNode`].
    fn default_transform_group_by(&mut self, node: GroupByNode) -> GroupByNode {
        GroupByNode {
            items: node
                .items
                .into_iter()
                .map(|child| self.transform_group_by_item(child))
                .collect(),
        }
    }

    /// Transforms a [`GroupByItemNode`] node.
    fn transform_group_by_item(&mut self, node: GroupByItemNode) -> GroupByItemNode {
        self.default_transform_group_by_item(node)
    }

    /// Default recursive transformation for [`GroupByItemNode`].
    fn default_transform_group_by_item(&mut self, node: GroupByItemNode) -> GroupByItemNode {
        GroupByItemNode {
            group_by: self.transform_boxed_node(node.group_by),
        }
    }

    /// Transforms a [`OrderByNode`] node.
    fn transform_order_by(&mut self, node: OrderByNode) -> OrderByNode {
        self.default_transform_order_by(node)
    }

    /// Default recursive transformation for [`OrderByNode`].
    fn default_transform_order_by(&mut self, node: OrderByNode) -> OrderByNode {
        OrderByNode {
            items: node
                .items
                .into_iter()
                .map(|child| self.transform_order_by_item(child))
                .collect(),
        }
    }

    /// Transforms a [`OrderByItemNode`] node.
    fn transform_order_by_item(&mut self, node: OrderByItemNode) -> OrderByItemNode {
        self.default_transform_order_by_item(node)
    }

    /// Default recursive transformation for [`OrderByItemNode`].
    fn default_transform_order_by_item(&mut self, node: OrderByItemNode) -> OrderByItemNode {
        OrderByItemNode {
            order_by: self.transform_boxed_node(node.order_by),
            direction: self.transform_opt_boxed_node(node.direction),
            nulls: node.nulls,
            collation: node.collation.map(|child| self.transform_collate(child)),
        }
    }

    /// Transforms a [`LimitNode`] node.
    fn transform_limit(&mut self, node: LimitNode) -> LimitNode {
        self.default_transform_limit(node)
    }

    /// Default recursive transformation for [`LimitNode`].
    fn default_transform_limit(&mut self, node: LimitNode) -> LimitNode {
        LimitNode {
            limit: self.transform_boxed_node(node.limit),
        }
    }

    /// Transforms a [`OffsetNode`] node.
    fn transform_offset(&mut self, node: OffsetNode) -> OffsetNode {
        self.default_transform_offset(node)
    }

    /// Default recursive transformation for [`OffsetNode`].
    fn default_transform_offset(&mut self, node: OffsetNode) -> OffsetNode {
        OffsetNode {
            offset: self.transform_boxed_node(node.offset),
        }
    }

    /// Transforms a [`ReturningNode`] node.
    fn transform_returning(&mut self, node: ReturningNode) -> ReturningNode {
        self.default_transform_returning(node)
    }

    /// Default recursive transformation for [`ReturningNode`].
    fn default_transform_returning(&mut self, node: ReturningNode) -> ReturningNode {
        ReturningNode {
            selections: node
                .selections
                .into_iter()
                .map(|child| self.transform_selection(child))
                .collect(),
        }
    }

    /// Transforms a [`OutputNode`] node.
    fn transform_output(&mut self, node: OutputNode) -> OutputNode {
        self.default_transform_output(node)
    }

    /// Default recursive transformation for [`OutputNode`].
    fn default_transform_output(&mut self, node: OutputNode) -> OutputNode {
        OutputNode {
            selections: self.transform_node_vec(node.selections),
        }
    }

    /// Transforms a [`WithNode`] node.
    fn transform_with(&mut self, node: WithNode) -> WithNode {
        self.default_transform_with(node)
    }

    /// Default recursive transformation for [`WithNode`].
    fn default_transform_with(&mut self, node: WithNode) -> WithNode {
        WithNode {
            expressions: node
                .expressions
                .into_iter()
                .map(|child| self.transform_common_table_expression(child))
                .collect(),
            recursive: node.recursive,
        }
    }

    /// Transforms a [`CommonTableExpressionNode`] node.
    fn transform_common_table_expression(
        &mut self,
        node: CommonTableExpressionNode,
    ) -> CommonTableExpressionNode {
        self.default_transform_common_table_expression(node)
    }

    /// Default recursive transformation for [`CommonTableExpressionNode`].
    fn default_transform_common_table_expression(
        &mut self,
        node: CommonTableExpressionNode,
    ) -> CommonTableExpressionNode {
        CommonTableExpressionNode {
            name: self.transform_common_table_expression_name(node.name),
            materialized: node.materialized,
            expression: self.transform_boxed_node(node.expression),
        }
    }

    /// Transforms a [`CommonTableExpressionNameNode`] node.
    fn transform_common_table_expression_name(
        &mut self,
        node: CommonTableExpressionNameNode,
    ) -> CommonTableExpressionNameNode {
        self.default_transform_common_table_expression_name(node)
    }

    /// Default recursive transformation for [`CommonTableExpressionNameNode`].
    fn default_transform_common_table_expression_name(
        &mut self,
        node: CommonTableExpressionNameNode,
    ) -> CommonTableExpressionNameNode {
        CommonTableExpressionNameNode {
            table: self.transform_table(node.table),
            columns: node.columns.map(|children| {
                children
                    .into_iter()
                    .map(|child| self.transform_column(child))
                    .collect()
            }),
        }
    }

    /// Transforms a [`ValuesNode`] node.
    fn transform_values(&mut self, node: ValuesNode) -> ValuesNode {
        self.default_transform_values(node)
    }

    /// Default recursive transformation for [`ValuesNode`].
    fn default_transform_values(&mut self, node: ValuesNode) -> ValuesNode {
        ValuesNode {
            values: node
                .values
                .into_iter()
                .map(|child| self.transform_values_item(child))
                .collect(),
        }
    }

    /// Transforms a [`SetOperationNode`] node.
    fn transform_set_operation(&mut self, node: SetOperationNode) -> SetOperationNode {
        self.default_transform_set_operation(node)
    }

    /// Default recursive transformation for [`SetOperationNode`].
    fn default_transform_set_operation(&mut self, node: SetOperationNode) -> SetOperationNode {
        SetOperationNode {
            operator: node.operator,
            expression: self.transform_boxed_node(node.expression),
            all: node.all,
        }
    }

    /// Transforms a [`OnConflictNode`] node.
    fn transform_on_conflict(&mut self, node: OnConflictNode) -> OnConflictNode {
        self.default_transform_on_conflict(node)
    }

    /// Default recursive transformation for [`OnConflictNode`].
    fn default_transform_on_conflict(&mut self, node: OnConflictNode) -> OnConflictNode {
        OnConflictNode {
            columns: node.columns.map(|children| {
                children
                    .into_iter()
                    .map(|child| self.transform_column(child))
                    .collect()
            }),
            constraint: node
                .constraint
                .map(|child| self.transform_identifier(child)),
            index_expression: self.transform_opt_boxed_node(node.index_expression),
            index_where: node.index_where.map(|child| self.transform_where(child)),
            updates: node.updates.map(|children| {
                children
                    .into_iter()
                    .map(|child| self.transform_column_update(child))
                    .collect()
            }),
            update_where: node.update_where.map(|child| self.transform_where(child)),
            do_nothing: node.do_nothing,
        }
    }

    /// Transforms a [`OnDuplicateKeyNode`] node.
    fn transform_on_duplicate_key(&mut self, node: OnDuplicateKeyNode) -> OnDuplicateKeyNode {
        self.default_transform_on_duplicate_key(node)
    }

    /// Default recursive transformation for [`OnDuplicateKeyNode`].
    fn default_transform_on_duplicate_key(
        &mut self,
        node: OnDuplicateKeyNode,
    ) -> OnDuplicateKeyNode {
        OnDuplicateKeyNode {
            updates: node
                .updates
                .into_iter()
                .map(|child| self.transform_column_update(child))
                .collect(),
        }
    }

    /// Transforms a [`OrActionNode`] node.
    fn transform_or_action(&mut self, node: OrActionNode) -> OrActionNode {
        self.default_transform_or_action(node)
    }

    /// Default recursive transformation for [`OrActionNode`].
    fn default_transform_or_action(&mut self, node: OrActionNode) -> OrActionNode {
        OrActionNode {
            action: node.action,
        }
    }

    /// Transforms a [`SelectModifierNode`] node.
    fn transform_select_modifier(&mut self, node: SelectModifierNode) -> SelectModifierNode {
        self.default_transform_select_modifier(node)
    }

    /// Default recursive transformation for [`SelectModifierNode`].
    fn default_transform_select_modifier(
        &mut self,
        node: SelectModifierNode,
    ) -> SelectModifierNode {
        SelectModifierNode {
            modifier: node.modifier,
            raw_modifier: self.transform_opt_boxed_node(node.raw_modifier),
            of: self.transform_opt_node_vec(node.of),
        }
    }

    /// Transforms a [`ExplainNode`] node.
    fn transform_explain(&mut self, node: ExplainNode) -> ExplainNode {
        self.default_transform_explain(node)
    }

    /// Default recursive transformation for [`ExplainNode`].
    fn default_transform_explain(&mut self, node: ExplainNode) -> ExplainNode {
        ExplainNode {
            format: node.format,
            options: self.transform_opt_boxed_node(node.options),
        }
    }

    /// Transforms a [`TopNode`] node.
    fn transform_top(&mut self, node: TopNode) -> TopNode {
        self.default_transform_top(node)
    }

    /// Default recursive transformation for [`TopNode`].
    fn default_transform_top(&mut self, node: TopNode) -> TopNode {
        TopNode {
            expression: node.expression,
            modifiers: node.modifiers,
        }
    }

    /// Transforms a [`FetchNode`] node.
    fn transform_fetch(&mut self, node: FetchNode) -> FetchNode {
        self.default_transform_fetch(node)
    }

    /// Default recursive transformation for [`FetchNode`].
    fn default_transform_fetch(&mut self, node: FetchNode) -> FetchNode {
        FetchNode {
            row_count: self.transform_value(node.row_count),
            modifier: node.modifier,
        }
    }

    /// Transforms a [`MatchedNode`] node.
    fn transform_matched(&mut self, node: MatchedNode) -> MatchedNode {
        self.default_transform_matched(node)
    }

    /// Default recursive transformation for [`MatchedNode`].
    fn default_transform_matched(&mut self, node: MatchedNode) -> MatchedNode {
        MatchedNode {
            not: node.not,
            by_source: node.by_source,
        }
    }

    /// Transforms a [`ColumnUpdateNode`] node.
    fn transform_column_update(&mut self, node: ColumnUpdateNode) -> ColumnUpdateNode {
        self.default_transform_column_update(node)
    }

    /// Default recursive transformation for [`ColumnUpdateNode`].
    fn default_transform_column_update(&mut self, node: ColumnUpdateNode) -> ColumnUpdateNode {
        ColumnUpdateNode {
            column: self.transform_boxed_node(node.column),
            value: self.transform_boxed_node(node.value),
        }
    }

    // ----- Tables and columns
    /// Transforms a [`CreateTableNode`] node.
    fn transform_create_table(&mut self, node: CreateTableNode) -> CreateTableNode {
        self.default_transform_create_table(node)
    }

    /// Default recursive transformation for [`CreateTableNode`].
    fn default_transform_create_table(&mut self, node: CreateTableNode) -> CreateTableNode {
        CreateTableNode {
            table: self.transform_table(node.table),
            columns: node
                .columns
                .into_iter()
                .map(|child| self.transform_column_definition(child))
                .collect(),
            constraints: node.constraints.map(|children| {
                children
                    .into_iter()
                    .map(|child| self.transform_constraint(child))
                    .collect()
            }),
            indexes: node.indexes.map(|children| {
                children
                    .into_iter()
                    .map(|child| self.transform_add_index(child))
                    .collect()
            }),
            temporary: node.temporary,
            if_not_exists: node.if_not_exists,
            on_commit: node.on_commit,
            front_modifiers: self.transform_opt_node_vec(node.front_modifiers),
            end_modifiers: self.transform_opt_node_vec(node.end_modifiers),
            select_query: self.transform_opt_boxed_node(node.select_query),
        }
    }

    /// Transforms a [`ColumnDefinitionNode`] node.
    fn transform_column_definition(&mut self, node: ColumnDefinitionNode) -> ColumnDefinitionNode {
        self.default_transform_column_definition(node)
    }

    /// Default recursive transformation for [`ColumnDefinitionNode`].
    fn default_transform_column_definition(
        &mut self,
        node: ColumnDefinitionNode,
    ) -> ColumnDefinitionNode {
        ColumnDefinitionNode {
            column: self.transform_column(node.column),
            data_type: self.transform_boxed_node(node.data_type),
            references: node
                .references
                .map(|child| self.transform_references(child)),
            primary_key: node.primary_key,
            auto_increment: node.auto_increment,
            unique: node.unique,
            not_null: node.not_null,
            default_to: node
                .default_to
                .map(|child| self.transform_default_value(child)),
            check: node
                .check
                .map(|child| self.transform_check_constraint(child)),
            generated: node.generated.map(|child| self.transform_generated(child)),
            unsigned: node.unsigned,
            front_modifiers: self.transform_opt_node_vec(node.front_modifiers),
            end_modifiers: self.transform_opt_node_vec(node.end_modifiers),
            nulls_not_distinct: node.nulls_not_distinct,
            identity: node.identity,
            if_not_exists: node.if_not_exists,
        }
    }

    /// Transforms a [`AddColumnNode`] node.
    fn transform_add_column(&mut self, node: AddColumnNode) -> AddColumnNode {
        self.default_transform_add_column(node)
    }

    /// Default recursive transformation for [`AddColumnNode`].
    fn default_transform_add_column(&mut self, node: AddColumnNode) -> AddColumnNode {
        AddColumnNode {
            column: self.transform_column_definition(node.column),
        }
    }

    /// Transforms a [`DropTableNode`] node.
    fn transform_drop_table(&mut self, node: DropTableNode) -> DropTableNode {
        self.default_transform_drop_table(node)
    }

    /// Default recursive transformation for [`DropTableNode`].
    fn default_transform_drop_table(&mut self, node: DropTableNode) -> DropTableNode {
        DropTableNode {
            table: self.transform_table(node.table),
            if_exists: node.if_exists,
            cascade: node.cascade,
            temporary: node.temporary,
        }
    }

    /// Transforms a [`DataTypeNode`] node.
    fn transform_data_type(&mut self, node: DataTypeNode) -> DataTypeNode {
        self.default_transform_data_type(node)
    }

    /// Default recursive transformation for [`DataTypeNode`].
    fn default_transform_data_type(&mut self, node: DataTypeNode) -> DataTypeNode {
        DataTypeNode {
            data_type: node.data_type,
        }
    }

    // ----- Constraints and indexes
    /// Transforms a [`CreateIndexNode`] node.
    fn transform_create_index(&mut self, node: CreateIndexNode) -> CreateIndexNode {
        self.default_transform_create_index(node)
    }

    /// Default recursive transformation for [`CreateIndexNode`].
    fn default_transform_create_index(&mut self, node: CreateIndexNode) -> CreateIndexNode {
        CreateIndexNode {
            name: self.transform_identifier(node.name),
            table: node.table.map(|child| self.transform_table(child)),
            columns: self.transform_opt_node_vec(node.columns),
            unique: node.unique,
            using: node.using.map(|child| self.transform_raw(child)),
            if_not_exists: node.if_not_exists,
            where_clause: node.where_clause.map(|child| self.transform_where(child)),
            nulls_not_distinct: node.nulls_not_distinct,
        }
    }

    /// Transforms a [`DropIndexNode`] node.
    fn transform_drop_index(&mut self, node: DropIndexNode) -> DropIndexNode {
        self.default_transform_drop_index(node)
    }

    /// Default recursive transformation for [`DropIndexNode`].
    fn default_transform_drop_index(&mut self, node: DropIndexNode) -> DropIndexNode {
        DropIndexNode {
            name: self.transform_schemable_identifier(node.name),
            table: node.table.map(|child| self.transform_table(child)),
            if_exists: node.if_exists,
            cascade: node.cascade,
        }
    }

    /// Transforms a [`AddIndexNode`] node.
    fn transform_add_index(&mut self, node: AddIndexNode) -> AddIndexNode {
        self.default_transform_add_index(node)
    }

    /// Default recursive transformation for [`AddIndexNode`].
    fn default_transform_add_index(&mut self, node: AddIndexNode) -> AddIndexNode {
        AddIndexNode {
            name: self.transform_identifier(node.name),
            columns: self.transform_opt_node_vec(node.columns),
            unique: node.unique,
            using: node.using.map(|child| self.transform_raw(child)),
            if_not_exists: node.if_not_exists,
        }
    }

    /// Transforms a [`ReferencesNode`] node.
    fn transform_references(&mut self, node: ReferencesNode) -> ReferencesNode {
        self.default_transform_references(node)
    }

    /// Default recursive transformation for [`ReferencesNode`].
    fn default_transform_references(&mut self, node: ReferencesNode) -> ReferencesNode {
        ReferencesNode {
            table: self.transform_table(node.table),
            columns: node
                .columns
                .into_iter()
                .map(|child| self.transform_column(child))
                .collect(),
            on_delete: node.on_delete,
            on_update: node.on_update,
        }
    }

    /// Transforms a [`PrimaryKeyConstraintNode`] node.
    fn transform_primary_key_constraint(
        &mut self,
        node: PrimaryKeyConstraintNode,
    ) -> PrimaryKeyConstraintNode {
        self.default_transform_primary_key_constraint(node)
    }

    /// Default recursive transformation for [`PrimaryKeyConstraintNode`].
    fn default_transform_primary_key_constraint(
        &mut self,
        node: PrimaryKeyConstraintNode,
    ) -> PrimaryKeyConstraintNode {
        PrimaryKeyConstraintNode {
            columns: node
                .columns
                .into_iter()
                .map(|child| self.transform_column(child))
                .collect(),
            name: node.name.map(|child| self.transform_identifier(child)),
            deferrable: node.deferrable,
            initially_deferred: node.initially_deferred,
        }
    }

    /// Transforms a [`UniqueConstraintNode`] node.
    fn transform_unique_constraint(&mut self, node: UniqueConstraintNode) -> UniqueConstraintNode {
        self.default_transform_unique_constraint(node)
    }

    /// Default recursive transformation for [`UniqueConstraintNode`].
    fn default_transform_unique_constraint(
        &mut self,
        node: UniqueConstraintNode,
    ) -> UniqueConstraintNode {
        UniqueConstraintNode {
            columns: self.transform_node_vec(node.columns),
            name: node.name.map(|child| self.transform_identifier(child)),
            nulls_not_distinct: node.nulls_not_distinct,
            deferrable: node.deferrable,
            initially_deferred: node.initially_deferred,
        }
    }

    /// Transforms a [`CheckConstraintNode`] node.
    fn transform_check_constraint(&mut self, node: CheckConstraintNode) -> CheckConstraintNode {
        self.default_transform_check_constraint(node)
    }

    /// Default recursive transformation for [`CheckConstraintNode`].
    fn default_transform_check_constraint(
        &mut self,
        node: CheckConstraintNode,
    ) -> CheckConstraintNode {
        CheckConstraintNode {
            expression: self.transform_boxed_node(node.expression),
            name: node.name.map(|child| self.transform_identifier(child)),
        }
    }

    /// Transforms a [`ForeignKeyConstraintNode`] node.
    fn transform_foreign_key_constraint(
        &mut self,
        node: ForeignKeyConstraintNode,
    ) -> ForeignKeyConstraintNode {
        self.default_transform_foreign_key_constraint(node)
    }

    /// Default recursive transformation for [`ForeignKeyConstraintNode`].
    fn default_transform_foreign_key_constraint(
        &mut self,
        node: ForeignKeyConstraintNode,
    ) -> ForeignKeyConstraintNode {
        ForeignKeyConstraintNode {
            columns: node
                .columns
                .into_iter()
                .map(|child| self.transform_column(child))
                .collect(),
            references: self.transform_references(node.references),
            on_delete: node.on_delete,
            on_update: node.on_update,
            name: node.name.map(|child| self.transform_identifier(child)),
            deferrable: node.deferrable,
            initially_deferred: node.initially_deferred,
        }
    }

    // ----- Schemas and table changes
    /// Transforms a [`CreateSchemaNode`] node.
    fn transform_create_schema(&mut self, node: CreateSchemaNode) -> CreateSchemaNode {
        self.default_transform_create_schema(node)
    }

    /// Default recursive transformation for [`CreateSchemaNode`].
    fn default_transform_create_schema(&mut self, node: CreateSchemaNode) -> CreateSchemaNode {
        CreateSchemaNode {
            schema: self.transform_identifier(node.schema),
            if_not_exists: node.if_not_exists,
        }
    }

    /// Transforms a [`DropSchemaNode`] node.
    fn transform_drop_schema(&mut self, node: DropSchemaNode) -> DropSchemaNode {
        self.default_transform_drop_schema(node)
    }

    /// Default recursive transformation for [`DropSchemaNode`].
    fn default_transform_drop_schema(&mut self, node: DropSchemaNode) -> DropSchemaNode {
        DropSchemaNode {
            schema: self.transform_identifier(node.schema),
            if_exists: node.if_exists,
            cascade: node.cascade,
        }
    }

    /// Transforms a [`AlterTableNode`] node.
    fn transform_alter_table(&mut self, node: AlterTableNode) -> AlterTableNode {
        self.default_transform_alter_table(node)
    }

    /// Default recursive transformation for [`AlterTableNode`].
    fn default_transform_alter_table(&mut self, node: AlterTableNode) -> AlterTableNode {
        AlterTableNode {
            table: self.transform_table(node.table),
            rename_to: node.rename_to.map(|child| self.transform_table(child)),
            set_schema: node
                .set_schema
                .map(|child| self.transform_identifier(child)),
            column_alterations: node.column_alterations.map(|children| {
                children
                    .into_iter()
                    .map(|child| self.transform_alter_table_column_alteration(child))
                    .collect()
            }),
            rename_constraint: node
                .rename_constraint
                .map(|child| self.transform_rename_constraint(child)),
        }
    }

    /// Transforms a [`ModifyColumnNode`] node.
    fn transform_modify_column(&mut self, node: ModifyColumnNode) -> ModifyColumnNode {
        self.default_transform_modify_column(node)
    }

    /// Default recursive transformation for [`ModifyColumnNode`].
    fn default_transform_modify_column(&mut self, node: ModifyColumnNode) -> ModifyColumnNode {
        ModifyColumnNode {
            column: self.transform_column_definition(node.column),
        }
    }

    /// Transforms a [`DropColumnNode`] node.
    fn transform_drop_column(&mut self, node: DropColumnNode) -> DropColumnNode {
        self.default_transform_drop_column(node)
    }

    /// Default recursive transformation for [`DropColumnNode`].
    fn default_transform_drop_column(&mut self, node: DropColumnNode) -> DropColumnNode {
        DropColumnNode {
            column: self.transform_column(node.column),
            if_exists: node.if_exists,
        }
    }

    /// Transforms a [`RenameColumnNode`] node.
    fn transform_rename_column(&mut self, node: RenameColumnNode) -> RenameColumnNode {
        self.default_transform_rename_column(node)
    }

    /// Default recursive transformation for [`RenameColumnNode`].
    fn default_transform_rename_column(&mut self, node: RenameColumnNode) -> RenameColumnNode {
        RenameColumnNode {
            column: self.transform_column(node.column),
            rename_to: self.transform_column(node.rename_to),
        }
    }

    /// Transforms a [`AlterColumnNode`] node.
    fn transform_alter_column(&mut self, node: AlterColumnNode) -> AlterColumnNode {
        self.default_transform_alter_column(node)
    }

    /// Default recursive transformation for [`AlterColumnNode`].
    fn default_transform_alter_column(&mut self, node: AlterColumnNode) -> AlterColumnNode {
        AlterColumnNode {
            column: self.transform_column(node.column),
            data_type: self.transform_opt_boxed_node(node.data_type),
            data_type_expression: node
                .data_type_expression
                .map(|child| self.transform_raw(child)),
            set_default: self.transform_opt_boxed_node(node.set_default),
            drop_default: node.drop_default,
            set_not_null: node.set_not_null,
            drop_not_null: node.drop_not_null,
        }
    }

    /// Transforms a [`AddConstraintNode`] node.
    fn transform_add_constraint(&mut self, node: AddConstraintNode) -> AddConstraintNode {
        self.default_transform_add_constraint(node)
    }

    /// Default recursive transformation for [`AddConstraintNode`].
    fn default_transform_add_constraint(&mut self, node: AddConstraintNode) -> AddConstraintNode {
        AddConstraintNode {
            constraint: self.transform_constraint(node.constraint),
        }
    }

    /// Transforms a [`DropConstraintNode`] node.
    fn transform_drop_constraint(&mut self, node: DropConstraintNode) -> DropConstraintNode {
        self.default_transform_drop_constraint(node)
    }

    /// Default recursive transformation for [`DropConstraintNode`].
    fn default_transform_drop_constraint(
        &mut self,
        node: DropConstraintNode,
    ) -> DropConstraintNode {
        DropConstraintNode {
            constraint_name: self.transform_identifier(node.constraint_name),
            if_exists: node.if_exists,
            modifier: node.modifier,
        }
    }

    /// Transforms a [`RenameConstraintNode`] node.
    fn transform_rename_constraint(&mut self, node: RenameConstraintNode) -> RenameConstraintNode {
        self.default_transform_rename_constraint(node)
    }

    /// Default recursive transformation for [`RenameConstraintNode`].
    fn default_transform_rename_constraint(
        &mut self,
        node: RenameConstraintNode,
    ) -> RenameConstraintNode {
        RenameConstraintNode {
            old_name: self.transform_identifier(node.old_name),
            new_name: self.transform_identifier(node.new_name),
        }
    }

    // ----- Views and types
    /// Transforms a [`CreateViewNode`] node.
    fn transform_create_view(&mut self, node: CreateViewNode) -> CreateViewNode {
        self.default_transform_create_view(node)
    }

    /// Default recursive transformation for [`CreateViewNode`].
    fn default_transform_create_view(&mut self, node: CreateViewNode) -> CreateViewNode {
        CreateViewNode {
            name: self.transform_schemable_identifier(node.name),
            temporary: node.temporary,
            materialized: node.materialized,
            or_replace: node.or_replace,
            if_not_exists: node.if_not_exists,
            columns: node.columns.map(|children| {
                children
                    .into_iter()
                    .map(|child| self.transform_column(child))
                    .collect()
            }),
            as_query: node
                .as_query
                .map(|child| self.transform_create_view_as(child)),
        }
    }

    /// Transforms a [`RefreshMaterializedViewNode`] node.
    fn transform_refresh_materialized_view(
        &mut self,
        node: RefreshMaterializedViewNode,
    ) -> RefreshMaterializedViewNode {
        self.default_transform_refresh_materialized_view(node)
    }

    /// Default recursive transformation for [`RefreshMaterializedViewNode`].
    fn default_transform_refresh_materialized_view(
        &mut self,
        node: RefreshMaterializedViewNode,
    ) -> RefreshMaterializedViewNode {
        RefreshMaterializedViewNode {
            name: self.transform_schemable_identifier(node.name),
            concurrently: node.concurrently,
            with_no_data: node.with_no_data,
        }
    }

    /// Transforms a [`DropViewNode`] node.
    fn transform_drop_view(&mut self, node: DropViewNode) -> DropViewNode {
        self.default_transform_drop_view(node)
    }

    /// Default recursive transformation for [`DropViewNode`].
    fn default_transform_drop_view(&mut self, node: DropViewNode) -> DropViewNode {
        DropViewNode {
            name: self.transform_schemable_identifier(node.name),
            if_exists: node.if_exists,
            materialized: node.materialized,
            cascade: node.cascade,
        }
    }

    /// Transforms a [`GeneratedNode`] node.
    fn transform_generated(&mut self, node: GeneratedNode) -> GeneratedNode {
        self.default_transform_generated(node)
    }

    /// Default recursive transformation for [`GeneratedNode`].
    fn default_transform_generated(&mut self, node: GeneratedNode) -> GeneratedNode {
        GeneratedNode {
            by_default: node.by_default,
            always: node.always,
            identity: node.identity,
            stored: node.stored,
            expression: self.transform_opt_boxed_node(node.expression),
        }
    }

    /// Transforms a [`CreateTypeNode`] node.
    fn transform_create_type(&mut self, node: CreateTypeNode) -> CreateTypeNode {
        self.default_transform_create_type(node)
    }

    /// Default recursive transformation for [`CreateTypeNode`].
    fn default_transform_create_type(&mut self, node: CreateTypeNode) -> CreateTypeNode {
        CreateTypeNode {
            name: self.transform_schemable_identifier(node.name),
            enum_values: node
                .enum_values
                .map(|child| self.transform_value_list(child)),
        }
    }

    /// Transforms a [`DropTypeNode`] node.
    fn transform_drop_type(&mut self, node: DropTypeNode) -> DropTypeNode {
        self.default_transform_drop_type(node)
    }

    /// Default recursive transformation for [`DropTypeNode`].
    fn default_transform_drop_type(&mut self, node: DropTypeNode) -> DropTypeNode {
        DropTypeNode {
            name: self.transform_schemable_identifier(node.name),
            additional_names: node.additional_names.map(|children| {
                children
                    .into_iter()
                    .map(|child| self.transform_schemable_identifier(child))
                    .collect()
            }),
            if_exists: node.if_exists,
            cascade: node.cascade,
        }
    }

    /// Transforms a [`AlterTypeNode`] node.
    fn transform_alter_type(&mut self, node: AlterTypeNode) -> AlterTypeNode {
        self.default_transform_alter_type(node)
    }

    /// Default recursive transformation for [`AlterTypeNode`].
    fn default_transform_alter_type(&mut self, node: AlterTypeNode) -> AlterTypeNode {
        AlterTypeNode {
            name: self.transform_schemable_identifier(node.name),
            add_value: node.add_value.map(|child| self.transform_add_value(child)),
            rename_to: node.rename_to.map(|child| self.transform_identifier(child)),
            rename_value: node
                .rename_value
                .map(|child| self.transform_rename_value(child)),
            set_schema: node
                .set_schema
                .map(|child| self.transform_identifier(child)),
        }
    }

    /// Transforms a [`AddValueNode`] node.
    fn transform_add_value(&mut self, node: AddValueNode) -> AddValueNode {
        self.default_transform_add_value(node)
    }

    /// Default recursive transformation for [`AddValueNode`].
    fn default_transform_add_value(&mut self, node: AddValueNode) -> AddValueNode {
        AddValueNode {
            value: self.transform_value(node.value),
            if_not_exists: node.if_not_exists,
            neighbor_value: node.neighbor_value.map(|child| self.transform_value(child)),
            is_before: node.is_before,
        }
    }

    /// Transforms a [`RenameValueNode`] node.
    fn transform_rename_value(&mut self, node: RenameValueNode) -> RenameValueNode {
        self.default_transform_rename_value(node)
    }

    /// Default recursive transformation for [`RenameValueNode`].
    fn default_transform_rename_value(&mut self, node: RenameValueNode) -> RenameValueNode {
        RenameValueNode {
            old_value: self.transform_value(node.old_value),
            new_value: self.transform_value(node.new_value),
        }
    }
}
