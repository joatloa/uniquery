//! Mutable access to the values of a tree, so that a compiler that owns the
//! tree can move them out instead of cloning them.

use super::*;

/// Calls `visit` with every [`SqlValue`] below this node.
///
/// The order is that of the fields, which can differ from the order in which a
/// statement is rendered.
pub(crate) trait ValuesMut {
    fn values_mut(&mut self, visit: &mut dyn FnMut(&mut SqlValue));
}

// -------------------- Containers --------------------

impl<T: ValuesMut> ValuesMut for Option<T> {
    fn values_mut(&mut self, visit: &mut dyn FnMut(&mut SqlValue)) {
        if let Some(node) = self {
            node.values_mut(visit);
        }
    }
}

impl<T: ValuesMut> ValuesMut for Vec<T> {
    fn values_mut(&mut self, visit: &mut dyn FnMut(&mut SqlValue)) {
        for node in self {
            node.values_mut(visit);
        }
    }
}

impl<T: ValuesMut> ValuesMut for Box<T> {
    fn values_mut(&mut self, visit: &mut dyn FnMut(&mut SqlValue)) {
        (**self).values_mut(visit);
    }
}

// -------------------- Values --------------------

impl ValuesMut for ValueNode {
    fn values_mut(&mut self, visit: &mut dyn FnMut(&mut SqlValue)) {
        visit(&mut self.value);
    }
}

impl ValuesMut for PrimitiveValueListNode {
    fn values_mut(&mut self, visit: &mut dyn FnMut(&mut SqlValue)) {
        self.values.iter_mut().for_each(visit);
    }
}

// -------------------- Nodes --------------------

/// Nodes with children, and the fields that hold them.
macro_rules! nodes {
    ($($node:ident { $($field:ident),+ $(,)? })+) => {$(
        impl ValuesMut for $node {
            fn values_mut(&mut self, visit: &mut dyn FnMut(&mut SqlValue)) {
                $(self.$field.values_mut(visit);)+
            }
        }
    )+};
}

/// Nodes without children.
macro_rules! leaves {
    ($($node:ident),+ $(,)?) => {$(
        impl ValuesMut for $node {
            fn values_mut(&mut self, _visit: &mut dyn FnMut(&mut SqlValue)) {}
        }
    )+};
}

/// Unions of nodes. The match is exhaustive, so a new variant has to be added.
macro_rules! unions {
    ($($union:ident { $($variant:ident),+ $(,)? })+) => {$(
        impl ValuesMut for $union {
            fn values_mut(&mut self, visit: &mut dyn FnMut(&mut SqlValue)) {
                match self {
                    $(Self::$variant(node) => node.values_mut(visit),)+
                }
            }
        }
    )+};
}

nodes! {
    AliasNode { node, alias }
    ListNode { items }
    RawNode { parameters }
    AggregateFunctionNode { aggregated, order_by, within_group, filter, over }
    AndNode { left, right }
    BinaryOperationNode { left_operand, operator, right_operand }
    CaseNode { value, when, else_result }
    CastNode { expression, data_type }
    CollateNode { collation }
    FunctionNode { arguments }
    OrNode { left, right }
    OverNode { order_by, partition_by }
    ParensNode { node }
    PartitionByItemNode { partition_by }
    PartitionByNode { items }
    TupleNode { values }
    UnaryOperationNode { operator, operand }
    WhenNode { condition, result }
    SchemableIdentifierNode { schema, identifier }
    JSONOperatorChainNode { operator, values }
    JSONPathNode { in_operator, path_legs }
    JSONReferenceNode { reference, traversal }
    ColumnUpdateNode { column, value }
    CommonTableExpressionNameNode { table, columns }
    CommonTableExpressionNode { name, expression }
    DeleteQueryNode {
        from, using, joins, filter, returning, with, order_by, limit, explain, end_modifiers,
        top, output,
    }
    ExplainNode { options }
    FetchNode { row_count }
    FromNode { froms }
    GroupByItemNode { group_by }
    GroupByNode { items }
    HavingNode { having }
    InsertQueryNode {
        into, columns, values, returning, on_conflict, on_duplicate_key, with, or_action,
        explain, end_modifiers, top, output,
    }
    JoinNode { table, on }
    LimitNode { limit }
    MergeQueryNode { into, using, whens, with, top, returning, output, explain, end_modifiers }
    OffsetNode { offset }
    OnConflictNode { columns, constraint, index_expression, index_where, updates, update_where }
    OnDuplicateKeyNode { updates }
    OnNode { on }
    OrderByItemNode { order_by, direction, collation }
    OrderByNode { items }
    OutputNode { selections }
    ReturningNode { selections }
    SelectModifierNode { raw_modifier, of }
    SelectQueryNode {
        from, selections, distinct_on, joins, group_by, order_by, filter, front_modifiers,
        end_modifiers, limit, offset, with, having, explain, set_operations, fetch, top,
    }
    SelectionNode { selection }
    SetOperationNode { expression }
    UpdateQueryNode {
        table, from, joins, filter, updates, returning, with, explain, end_modifiers, limit,
        top, output, order_by,
    }
    UsingNode { tables }
    ValuesNode { values }
    WhereNode { filter }
    WithNode { expressions }
    ColumnNode { column }
    ReferenceNode { column, table }
    TableNode { table }
    AddColumnNode { column }
    AddConstraintNode { constraint }
    AddIndexNode { name, columns, using }
    AddValueNode { value, neighbor_value }
    AlterColumnNode { column, data_type, data_type_expression, set_default }
    AlterTableNode { table, rename_to, set_schema, column_alterations, rename_constraint }
    AlterTypeNode { name, add_value, rename_to, rename_value, set_schema }
    CheckConstraintNode { expression, name }
    ColumnDefinitionNode {
        column, data_type, references, default_to, check, generated, front_modifiers,
        end_modifiers,
    }
    CreateIndexNode { name, table, columns, using, where_clause }
    CreateSchemaNode { schema }
    CreateTableNode {
        table, columns, constraints, indexes, front_modifiers, end_modifiers, select_query,
    }
    CreateTypeNode { name, enum_values }
    CreateViewNode { name, columns, as_query }
    DropColumnNode { column }
    DropConstraintNode { constraint_name }
    DropIndexNode { name, table }
    DropSchemaNode { schema }
    DropTableNode { table }
    DropTypeNode { name, additional_names }
    DropViewNode { name }
    ForeignKeyConstraintNode { columns, references, name }
    GeneratedNode { expression }
    ModifyColumnNode { column }
    PrimaryKeyConstraintNode { columns, name }
    ReferencesNode { table, columns }
    RefreshMaterializedViewNode { name }
    RenameColumnNode { column, rename_to }
    RenameConstraintNode { old_name, new_name }
    RenameValueNode { old_value, new_value }
    UniqueConstraintNode { columns, name }
    DefaultValueNode { default_value }
    ValueListNode { values }
}

leaves! {
    OperatorNode, IdentifierNode, JSONPathLegNode, MatchedNode, OrActionNode, SelectAllNode,
    TopNode, DataTypeNode, DefaultInsertValueNode,
}

unions! {
    JsonTraversalNode { Path, OperatorChain }
    MergeTargetNode { Table, Alias }
    SelectionExpressionNode { Column, Reference, Alias, SelectAll, Expression }
    ValuesItemNode { ValueList, PrimitiveValueList }
    ReferenceColumnNode { Column, SelectAll }
    SimpleReferenceExpressionNode { Column, Reference, Expression }
    AlterTableColumnAlterationNode {
        RenameColumn, AddColumn, DropColumn, AlterColumn, ModifyColumn, AddConstraint,
        DropConstraint, AddIndex, DropIndex,
    }
    ConstraintNode { PrimaryKey, Unique, Check, ForeignKey }
    CreateViewAsNode { SelectQuery, Raw }
    OperationNode {
        IdentifierNode, SchemableIdentifierNode, RawNode, SelectQueryNode, SelectionNode,
        ReferenceNode, ColumnNode, TableNode, AliasNode, FromNode, SelectAllNode, AndNode,
        OrNode, ParensNode, ValueNode, ValueListNode, PrimitiveValueListNode, JoinNode,
        OperatorNode, WhereNode, InsertQueryNode, DeleteQueryNode, ReturningNode,
        CreateTableNode, ColumnDefinitionNode, AddColumnNode, DropTableNode, DataTypeNode,
        OrderByNode, OrderByItemNode, GroupByNode, GroupByItemNode, UpdateQueryNode,
        ColumnUpdateNode, LimitNode, OffsetNode, OnConflictNode, OnDuplicateKeyNode,
        CreateIndexNode, DropIndexNode, ListNode, ReferencesNode, PrimaryKeyConstraintNode,
        UniqueConstraintNode, CheckConstraintNode, ForeignKeyConstraintNode, WithNode,
        CommonTableExpressionNode, HavingNode, CreateSchemaNode, DropSchemaNode,
        AlterTableNode, ModifyColumnNode, DropColumnNode, RenameColumnNode, AlterColumnNode,
        AddConstraintNode, DropConstraintNode, CreateViewNode, RefreshMaterializedViewNode,
        DropViewNode, GeneratedNode, DefaultValueNode, OnNode, ValuesNode,
        CommonTableExpressionNameNode, SelectModifierNode, CreateTypeNode, DropTypeNode,
        ExplainNode, DefaultInsertValueNode, AggregateFunctionNode, OverNode, PartitionByNode,
        PartitionByItemNode, SetOperationNode, BinaryOperationNode, UnaryOperationNode,
        UsingNode, FunctionNode, CaseNode, WhenNode, JSONReferenceNode, JSONPathNode,
        JSONPathLegNode, JSONOperatorChainNode, TupleNode, MergeQueryNode, MatchedNode,
        AddIndexNode, CastNode, FetchNode, TopNode, OutputNode, OrActionNode, CollateNode,
        RenameConstraintNode, AlterTypeNode, AddValueNode, RenameValueNode,
    }
}
