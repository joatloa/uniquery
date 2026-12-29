//! The syntax tree that builders produce and compilers read.
//!
//! Every part of a statement is a node, and [`OperationNode`] is the enum over
//! all of them. The set of nodes mirrors Kysely 0.29.10.
//!
//! - [`visitor`]: walks a tree by reference, to inspect it.
//! - [`transformer`]: rebuilds an owned tree, to change it.
//!
//! ```
//! use uniquery::builder::Select;
//! use uniquery::node::{IdentifierNode, OperationNode, transformer::OperationNodeTransformer};
//!
//! /// Prefixes every name in a statement.
//! struct Prefix;
//!
//! impl OperationNodeTransformer for Prefix {
//!     fn transform_identifier(&mut self, mut node: IdentifierNode) -> IdentifierNode {
//!         node.name.insert_str(0, "app_");
//!         node
//!     }
//! }
//!
//! let tree: OperationNode = Select::from("users").select("id").into();
//! let renamed = Prefix.transform_operation_node(tree);
//! # use uniquery::compiler::{PostgresDialect, SqlCompiler};
//! # assert_eq!(
//! #     PostgresDialect::compile_query(&renamed)?.sql,
//! #     r#"SELECT "app_id" FROM "app_users""#,
//! # );
//! # Ok::<(), uniquery::compiler::CompileError>(())
//! ```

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
pub(crate) mod values_mut;
pub mod visitor;

pub use self::{
    common::*, expression::*, identifier::*, json::*, query::*, reference::*, schema::*, value::*,
};

// -------------------- Operation Node --------------------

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
