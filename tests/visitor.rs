//! What the visitor reaches, in which order, and how it can be steered.

mod common;

use std::collections::BTreeSet;

use common::corpus;
use uniquery::{
    builder::*,
    node::{
        visitor::{OperationNodeVisitor, OperationNodeWalk, VisitControl, walk_node_at},
        *,
    },
};

// -------------------- Recording Visitor --------------------

/// Records the kind of every node visited, and counts two of them.
#[derive(Default)]
struct Recorder {
    seen: BTreeSet<&'static str>,
    identifiers: usize,
    values: usize,
}

macro_rules! record {
    ($($method:ident: $node:ident,)+) => {
        /// Every node kind the visitor knows.
        const KINDS: &[&str] = &[$(stringify!($node)),+];

        impl OperationNodeVisitor for Recorder {
            $(
                fn $method(&mut self, _node: &$node) -> VisitControl {
                    self.seen.insert(stringify!($node));
                    self.identifiers += usize::from(stringify!($node) == "IdentifierNode");
                    self.values += usize::from(stringify!($node) == "ValueNode");
                    VisitControl::Continue
                }
            )+
        }
    };
}

record! {
    visit_identifier: IdentifierNode,
    visit_schemable_identifier: SchemableIdentifierNode,
    visit_raw: RawNode,
    visit_reference: ReferenceNode,
    visit_column: ColumnNode,
    visit_table: TableNode,
    visit_alias: AliasNode,
    visit_select_all: SelectAllNode,
    visit_value: ValueNode,
    visit_value_list: ValueListNode,
    visit_primitive_value_list: PrimitiveValueListNode,
    visit_list: ListNode,
    visit_default_value: DefaultValueNode,
    visit_default_insert_value: DefaultInsertValueNode,
    visit_and: AndNode,
    visit_or: OrNode,
    visit_parens: ParensNode,
    visit_operator: OperatorNode,
    visit_binary_operation: BinaryOperationNode,
    visit_unary_operation: UnaryOperationNode,
    visit_function: FunctionNode,
    visit_aggregate_function: AggregateFunctionNode,
    visit_over: OverNode,
    visit_partition_by: PartitionByNode,
    visit_partition_by_item: PartitionByItemNode,
    visit_case: CaseNode,
    visit_when: WhenNode,
    visit_cast: CastNode,
    visit_collate: CollateNode,
    visit_tuple: TupleNode,
    visit_json_reference: JSONReferenceNode,
    visit_json_path: JSONPathNode,
    visit_json_path_leg: JSONPathLegNode,
    visit_json_operator_chain: JSONOperatorChainNode,
    visit_select_query: SelectQueryNode,
    visit_insert_query: InsertQueryNode,
    visit_update_query: UpdateQueryNode,
    visit_delete_query: DeleteQueryNode,
    visit_merge_query: MergeQueryNode,
    visit_selection: SelectionNode,
    visit_from: FromNode,
    visit_join: JoinNode,
    visit_on: OnNode,
    visit_using: UsingNode,
    visit_where: WhereNode,
    visit_having: HavingNode,
    visit_group_by: GroupByNode,
    visit_group_by_item: GroupByItemNode,
    visit_order_by: OrderByNode,
    visit_order_by_item: OrderByItemNode,
    visit_limit: LimitNode,
    visit_offset: OffsetNode,
    visit_returning: ReturningNode,
    visit_output: OutputNode,
    visit_with: WithNode,
    visit_common_table_expression: CommonTableExpressionNode,
    visit_common_table_expression_name: CommonTableExpressionNameNode,
    visit_values: ValuesNode,
    visit_set_operation: SetOperationNode,
    visit_on_conflict: OnConflictNode,
    visit_on_duplicate_key: OnDuplicateKeyNode,
    visit_or_action: OrActionNode,
    visit_select_modifier: SelectModifierNode,
    visit_explain: ExplainNode,
    visit_top: TopNode,
    visit_fetch: FetchNode,
    visit_matched: MatchedNode,
    visit_column_update: ColumnUpdateNode,
    visit_create_table: CreateTableNode,
    visit_column_definition: ColumnDefinitionNode,
    visit_add_column: AddColumnNode,
    visit_drop_table: DropTableNode,
    visit_data_type: DataTypeNode,
    visit_create_index: CreateIndexNode,
    visit_drop_index: DropIndexNode,
    visit_add_index: AddIndexNode,
    visit_references: ReferencesNode,
    visit_primary_key_constraint: PrimaryKeyConstraintNode,
    visit_unique_constraint: UniqueConstraintNode,
    visit_check_constraint: CheckConstraintNode,
    visit_foreign_key_constraint: ForeignKeyConstraintNode,
    visit_create_schema: CreateSchemaNode,
    visit_drop_schema: DropSchemaNode,
    visit_alter_table: AlterTableNode,
    visit_modify_column: ModifyColumnNode,
    visit_drop_column: DropColumnNode,
    visit_rename_column: RenameColumnNode,
    visit_alter_column: AlterColumnNode,
    visit_add_constraint: AddConstraintNode,
    visit_drop_constraint: DropConstraintNode,
    visit_rename_constraint: RenameConstraintNode,
    visit_create_view: CreateViewNode,
    visit_refresh_materialized_view: RefreshMaterializedViewNode,
    visit_drop_view: DropViewNode,
    visit_generated: GeneratedNode,
    visit_create_type: CreateTypeNode,
    visit_drop_type: DropTypeNode,
    visit_alter_type: AlterTypeNode,
    visit_add_value: AddValueNode,
    visit_rename_value: RenameValueNode,
}

// -------------------- Coverage --------------------

fn walk(recorder: &mut Recorder, tree: &OperationNode) {
    assert_eq!(walk_node_at(recorder, tree), VisitControl::Continue);
}

#[test]
fn every_kind_of_node_is_reached() {
    let mut recorder = Recorder::default();
    for tree in corpus() {
        walk(&mut recorder, &tree);
    }
    let missed: Vec<_> = KINDS
        .iter()
        .filter(|kind| !recorder.seen.contains(*kind))
        .collect();
    assert!(missed.is_empty(), "never visited: {missed:?}");
}

#[test]
fn no_identifier_or_value_is_skipped() {
    for tree in corpus() {
        let mut recorder = Recorder::default();
        walk(&mut recorder, &tree);
        // The `Debug` output names every node the tree holds.
        let debug = format!("{tree:?}");
        // Skips longer names that end the same way, such as `AddValueNode`.
        let held = |start: &str| {
            debug
                .match_indices(start)
                .filter(|(at, _)| !debug[..*at].ends_with(|c: char| c.is_alphabetic()))
                .count()
        };
        assert_eq!(
            recorder.identifiers,
            held("IdentifierNode { name: \""),
            "{debug}"
        );
        assert_eq!(recorder.values, held("ValueNode { value: "), "{debug}");
    }
}

// -------------------- Traversal Control --------------------

/// Logs a few node kinds, and answers one of them with a chosen control.
struct Steered {
    events: Vec<String>,
    on_where: VisitControl,
}

impl OperationNodeVisitor for Steered {
    fn visit_identifier(&mut self, node: &IdentifierNode) -> VisitControl {
        self.events.push(node.name.clone());
        VisitControl::Continue
    }

    fn visit_where(&mut self, _node: &WhereNode) -> VisitControl {
        self.events.push("WHERE".into());
        self.on_where
    }

    fn visit_order_by(&mut self, _node: &OrderByNode) -> VisitControl {
        self.events.push("ORDER BY".into());
        VisitControl::Continue
    }
}

#[test]
fn borrowed_concrete_nodes_walk_like_the_node_enum() {
    let query = Select::from("t")
        .select(("a", "b"))
        .where_(col("c").eq(col("d")))
        .order_by("e");
    let tree: OperationNode = query.clone().into();

    let mut direct = Steered {
        events: Vec::new(),
        on_where: VisitControl::Continue,
    };
    let direct_outcome = query.build().walk(&mut direct);
    let mut via_enum = Steered {
        events: Vec::new(),
        on_where: VisitControl::Continue,
    };
    let enum_outcome = walk_node_at(&mut via_enum, &tree);

    assert_eq!(direct_outcome, enum_outcome);
    assert_eq!(direct.events, via_enum.events);
    assert_eq!(direct.events.join(" "), "t a b ORDER BY e WHERE c d");
}

// Traversal follows the order of the node's fields, not of the SQL.
#[test]
fn traversal_order_skipping_and_stopping() {
    let tree: OperationNode = Select::from("t")
        .select(("a", "b"))
        .where_(col("c").eq(col("d")))
        .order_by("e")
        .into();
    let visit = |on_where| {
        let mut steered = Steered {
            events: Vec::new(),
            on_where,
        };
        let outcome = walk_node_at(&mut steered, &tree);
        (outcome, steered.events.join(" "))
    };

    assert_eq!(
        visit(VisitControl::Continue),
        (VisitControl::Continue, "t a b ORDER BY e WHERE c d".into())
    );
    assert_eq!(
        visit(VisitControl::SkipChildren),
        (VisitControl::Continue, "t a b ORDER BY e WHERE".into())
    );
    assert_eq!(
        visit(VisitControl::Break),
        (VisitControl::Break, "t a b ORDER BY e WHERE".into())
    );
}
