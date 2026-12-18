//! Operation-node AST mirroring Kysely 0.29.10.
//!
//! The AST is fully owned: no arena, node ids, or storage indirection.
//! Each concrete node lives in `common`, `identifier`, `reference`, `value`,
//! `expression`, `json`, `query`, or `schema`, and [`OperationNode`] is the
//! single flat enum over all 100 node types.

pub mod common;
pub mod expression;
pub mod identifier;
pub mod json;
pub mod query;
pub mod reference;
pub mod schema;
pub mod value;

pub mod root;
pub mod transformer;
pub mod visitor;

pub use self::common::*;
pub use self::expression::*;
pub use self::identifier::*;
pub use self::json::*;
pub use self::query::*;
pub use self::reference::*;
pub use self::schema::*;
pub use self::value::*;

/// The single flat enum containing all 100 Kysely operation-node variants.
#[derive(Debug, Clone, PartialEq)]
#[allow(clippy::enum_variant_names)]
pub enum OperationNode {
    IdentifierNode(IdentifierNode),
    SchemableIdentifierNode(SchemableIdentifierNode),
    RawNode(RawNode),
    SelectQueryNode(SelectQueryNode),
    SelectionNode(SelectionNode),
    ReferenceNode(ReferenceNode),
    ColumnNode(ColumnNode),
    TableNode(TableNode),
    AliasNode(AliasNode),
    FromNode(FromNode),
    SelectAllNode(SelectAllNode),
    AndNode(AndNode),
    OrNode(OrNode),
    ParensNode(ParensNode),
    ValueNode(ValueNode),
    ValueListNode(ValueListNode),
    PrimitiveValueListNode(PrimitiveValueListNode),
    JoinNode(JoinNode),
    OperatorNode(OperatorNode),
    WhereNode(WhereNode),
    InsertQueryNode(InsertQueryNode),
    DeleteQueryNode(DeleteQueryNode),
    ReturningNode(ReturningNode),
    CreateTableNode(CreateTableNode),
    ColumnDefinitionNode(ColumnDefinitionNode),
    AddColumnNode(AddColumnNode),
    DropTableNode(DropTableNode),
    DataTypeNode(DataTypeNode),
    OrderByNode(OrderByNode),
    OrderByItemNode(OrderByItemNode),
    GroupByNode(GroupByNode),
    GroupByItemNode(GroupByItemNode),
    UpdateQueryNode(UpdateQueryNode),
    ColumnUpdateNode(ColumnUpdateNode),
    LimitNode(LimitNode),
    OffsetNode(OffsetNode),
    OnConflictNode(OnConflictNode),
    OnDuplicateKeyNode(OnDuplicateKeyNode),
    CreateIndexNode(CreateIndexNode),
    DropIndexNode(DropIndexNode),
    ListNode(ListNode),
    ReferencesNode(ReferencesNode),
    PrimaryKeyConstraintNode(PrimaryKeyConstraintNode),
    UniqueConstraintNode(UniqueConstraintNode),
    CheckConstraintNode(CheckConstraintNode),
    ForeignKeyConstraintNode(ForeignKeyConstraintNode),
    WithNode(WithNode),
    CommonTableExpressionNode(CommonTableExpressionNode),
    HavingNode(HavingNode),
    CreateSchemaNode(CreateSchemaNode),
    DropSchemaNode(DropSchemaNode),
    AlterTableNode(AlterTableNode),
    ModifyColumnNode(ModifyColumnNode),
    DropColumnNode(DropColumnNode),
    RenameColumnNode(RenameColumnNode),
    AlterColumnNode(AlterColumnNode),
    AddConstraintNode(AddConstraintNode),
    DropConstraintNode(DropConstraintNode),
    CreateViewNode(CreateViewNode),
    RefreshMaterializedViewNode(RefreshMaterializedViewNode),
    DropViewNode(DropViewNode),
    GeneratedNode(GeneratedNode),
    DefaultValueNode(DefaultValueNode),
    OnNode(OnNode),
    ValuesNode(ValuesNode),
    CommonTableExpressionNameNode(CommonTableExpressionNameNode),
    SelectModifierNode(SelectModifierNode),
    CreateTypeNode(CreateTypeNode),
    DropTypeNode(DropTypeNode),
    ExplainNode(ExplainNode),
    DefaultInsertValueNode(DefaultInsertValueNode),
    AggregateFunctionNode(AggregateFunctionNode),
    OverNode(OverNode),
    PartitionByNode(PartitionByNode),
    PartitionByItemNode(PartitionByItemNode),
    SetOperationNode(SetOperationNode),
    BinaryOperationNode(BinaryOperationNode),
    UnaryOperationNode(UnaryOperationNode),
    UsingNode(UsingNode),
    FunctionNode(FunctionNode),
    CaseNode(CaseNode),
    WhenNode(WhenNode),
    JSONReferenceNode(JSONReferenceNode),
    JSONPathNode(JSONPathNode),
    JSONPathLegNode(JSONPathLegNode),
    JSONOperatorChainNode(JSONOperatorChainNode),
    TupleNode(TupleNode),
    MergeQueryNode(MergeQueryNode),
    MatchedNode(MatchedNode),
    AddIndexNode(AddIndexNode),
    CastNode(CastNode),
    FetchNode(FetchNode),
    TopNode(TopNode),
    OutputNode(OutputNode),
    OrActionNode(OrActionNode),
    CollateNode(CollateNode),
    RenameConstraintNode(RenameConstraintNode),
    AlterTypeNode(AlterTypeNode),
    AddValueNode(AddValueNode),
    RenameValueNode(RenameValueNode),
}
