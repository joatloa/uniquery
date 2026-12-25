//! The syntax tree each schema builder produces.
//!
//! Nodes are destructured without `..`, so a field added to a schema node stops
//! this file from compiling until a test accounts for it.

use uniquery::{builder::*, node::*};

// -------------------- Helpers --------------------

fn column_name(column: &ColumnNode) -> &str {
    &column.column.name
}

fn schema_of(name: &SchemableIdentifierNode) -> Option<&str> {
    name.schema.as_ref().map(|schema| schema.name.as_str())
}

// -------------------- Columns --------------------

#[test]
fn a_column_fills_every_option() {
    // ----- Setup
    let column = Column::new("org_id", ColumnDataType::BigInt)
        .if_not_exists()
        .unsigned()
        .not_null()
        .unique()
        .nulls_not_distinct()
        .primary_key()
        .auto_increment()
        .default(0)
        .check(col("org_id").gt(0))
        .references(
            Reference::to("orgs", "id")
                .on_delete(OnModifyForeignAction::Cascade)
                .on_update(OnModifyForeignAction::SetNull),
        )
        .identity_always()
        .modifier("COLLATE nocase");

    // ----- Execute
    let ColumnDefinitionNode {
        column,
        data_type,
        references,
        primary_key,
        auto_increment,
        unique,
        not_null,
        default_to,
        check,
        generated,
        unsigned,
        front_modifiers,
        end_modifiers,
        nulls_not_distinct,
        identity,
        if_not_exists,
    } = column.into();

    // ----- Verify
    assert_eq!(column_name(&column), "org_id");
    assert!(matches!(*data_type, OperationNode::DataTypeNode(_)));
    let references = references.unwrap();
    assert_eq!(references.columns.len(), 1);
    assert_eq!(references.on_delete, Some(OnModifyForeignAction::Cascade));
    assert_eq!(references.on_update, Some(OnModifyForeignAction::SetNull));
    for flag in [
        primary_key,
        auto_increment,
        unique,
        not_null,
        unsigned,
        nulls_not_distinct,
        if_not_exists,
    ] {
        assert_eq!(flag, Some(true));
    }
    assert!(default_to.is_some() && check.is_some());
    let generated = generated.unwrap();
    assert_eq!(generated.always, Some(true));
    assert_eq!(generated.identity, Some(true));
    assert_eq!(end_modifiers.unwrap().len(), 1);
    // `identity` is the SQL Server spelling and has no builder method.
    assert!(front_modifiers.is_none() && identity.is_none());

    // ----- Generated column
    let computed: ColumnDefinitionNode = Column::new("total", ColumnDataType::Integer)
        .generated_as(col("price").mul(col("qty")))
        .stored()
        .into();
    let generated = computed.generated.unwrap();
    assert!(generated.expression.is_some());
    assert_eq!(generated.stored, Some(true));
}

// -------------------- Constraints --------------------

#[test]
fn every_kind_of_constraint() {
    // ----- Setup
    let constraints: Vec<ConstraintNode> = [
        Constraint::primary_key(("a", "b"))
            .name("pk")
            .deferrable(true)
            .initially_deferred(false),
        Constraint::unique("c").name("uq").nulls_not_distinct(),
        Constraint::check(col("a").gt(0)).name("ck"),
        Constraint::foreign_key(("a", "b"), Reference::to("other", ("x", "y")))
            .name("fk")
            .deferrable(false),
    ]
    .map(Into::into)
    .into();

    // ----- Verify
    match &constraints[..] {
        [
            ConstraintNode::PrimaryKey(primary),
            ConstraintNode::Unique(unique),
            ConstraintNode::Check(check),
            ConstraintNode::ForeignKey(foreign),
        ] => {
            assert_eq!(primary.columns.len(), 2);
            assert_eq!(primary.deferrable, Some(true));
            assert_eq!(primary.initially_deferred, Some(false));
            assert_eq!(unique.nulls_not_distinct, Some(true));
            assert_eq!(check.name.as_ref().unwrap().name, "ck");
            assert_eq!(foreign.columns.len(), 2);
            assert_eq!(foreign.references.columns.len(), 2);
            assert_eq!(foreign.deferrable, Some(false));
        }
        other => panic!("unexpected constraints {other:?}"),
    }
}

// -------------------- CREATE TABLE --------------------

#[test]
fn create_table_fills_every_field() {
    // ----- Execute
    let CreateTableNode {
        table,
        columns,
        constraints,
        indexes,
        temporary,
        if_not_exists,
        on_commit,
        front_modifiers,
        end_modifiers,
        select_query,
    } = CreateTable::new("app.users")
        .temporary()
        .if_not_exists()
        .column(Column::new("id", ColumnDataType::Integer))
        .column(Column::new("email", ColumnDataType::Text))
        .constraint(Constraint::unique("email"))
        .index("by_email", "email")
        .unique_index("by_id", "id")
        .on_commit(OnCommitAction::DeleteRows)
        .front_modifier("UNLOGGED")
        .modifier("WITHOUT ROWID")
        .build();

    // ----- Verify
    assert_eq!(schema_of(&table.table), Some("app"));
    assert_eq!(columns.len(), 2);
    assert_eq!(constraints.unwrap().len(), 1);
    let indexes = indexes.unwrap();
    assert_eq!(indexes[0].unique, None);
    assert_eq!(indexes[1].unique, Some(true));
    assert_eq!((temporary, if_not_exists), (Some(true), Some(true)));
    assert_eq!(on_commit, Some(OnCommitAction::DeleteRows));
    assert_eq!(front_modifiers.unwrap().len(), 1);
    assert_eq!(end_modifiers.unwrap().len(), 1);
    assert!(select_query.is_none());

    // ----- CREATE TABLE AS
    let copy = CreateTable::new("copy")
        .as_select(Select::from("users").select("id"))
        .build();
    assert!(copy.select_query.is_some());
}

// -------------------- ALTER TABLE --------------------

#[test]
fn alter_table_keeps_changes_in_order() {
    // ----- Execute
    let AlterTableNode {
        table,
        rename_to,
        set_schema,
        column_alterations,
        rename_constraint,
    } = AlterTable::new("users")
        .add_column(Column::new("a", ColumnDataType::Integer))
        .modify_column(Column::new("b", ColumnDataType::Text))
        .alter_column("c", |column| {
            column
                .set_type(ColumnDataType::BigInt)
                .using(col("c"))
                .set_default(1)
                .drop_default()
                .set_not_null()
                .drop_not_null()
        })
        .drop_column("d")
        .drop_column_if_exists("e")
        .rename_column("f", "g")
        .add_constraint(Constraint::unique("a"))
        .drop_constraint("old")
        .add_index("i", "a")
        .add_unique_index("u", "b")
        .drop_index("j")
        .rename_constraint("x", "y")
        .rename_to("people")
        .set_schema("app")
        .build();

    // ----- Verify
    assert_eq!(table.table.identifier.name, "users");
    assert!(rename_to.is_some() && set_schema.is_some());
    assert_eq!(rename_constraint.unwrap().new_name.name, "y");

    use AlterTableColumnAlterationNode as Change;
    let changes = column_alterations.unwrap();
    assert!(matches!(
        &changes[..],
        [
            Change::AddColumn(_),
            Change::ModifyColumn(_),
            Change::AlterColumn(_),
            Change::DropColumn(_),
            Change::DropColumn(_),
            Change::RenameColumn(_),
            Change::AddConstraint(_),
            Change::DropConstraint(_),
            Change::AddIndex(_),
            Change::AddIndex(_),
            Change::DropIndex(_),
        ]
    ));
    match &changes[2] {
        Change::AlterColumn(alter) => {
            assert!(alter.data_type.is_some() && alter.data_type_expression.is_some());
            assert!(alter.set_default.is_some() && alter.drop_default);
            assert!(alter.set_not_null && alter.drop_not_null);
        }
        other => panic!("expected ALTER COLUMN, found {other:?}"),
    }

    // ----- Drop constraint options
    let dropped = AlterTable::new("t")
        .drop_constraint(DropConstraint::new("c").if_exists().restrict())
        .build();
    match &dropped.column_alterations.unwrap()[0] {
        Change::DropConstraint(node) => {
            assert_eq!(node.if_exists, Some(true));
            assert_eq!(node.modifier, Some(DropConstraintModifier::Restrict));
        }
        other => panic!("expected DROP CONSTRAINT, found {other:?}"),
    }
}

// -------------------- Indexes --------------------

#[test]
fn indexes() {
    // ----- CREATE INDEX
    let CreateIndexNode {
        name,
        table,
        columns,
        unique,
        using,
        if_not_exists,
        where_clause,
        nulls_not_distinct,
    } = CreateIndex::new("i")
        .on("app.users")
        .columns(("email", col("created").desc()))
        .unique()
        .using("btree")
        .if_not_exists()
        .where_(col("active").eq(true))
        .nulls_not_distinct()
        .build();
    assert_eq!(name.name, "i");
    assert!(table.is_some() && using.is_some() && where_clause.is_some());
    let columns = columns.unwrap();
    assert!(matches!(columns[0], OperationNode::ReferenceNode(_)));
    assert!(matches!(columns[1], OperationNode::OrderByItemNode(_)));
    for flag in [unique, if_not_exists, nulls_not_distinct] {
        assert_eq!(flag, Some(true));
    }

    // ----- DROP INDEX
    let DropIndexNode {
        name,
        table,
        if_exists,
        cascade,
    } = DropIndex::new("app.i")
        .on("users")
        .if_exists()
        .cascade()
        .build();
    assert_eq!(schema_of(&name), Some("app"));
    assert!(table.is_some());
    assert_eq!((if_exists, cascade), (Some(true), Some(true)));
}

// -------------------- Views --------------------

#[test]
fn views() {
    // ----- CREATE VIEW
    let CreateViewNode {
        name,
        temporary,
        materialized,
        or_replace,
        if_not_exists,
        columns,
        as_query,
    } = CreateView::new("app.v")
        .temporary()
        .materialized()
        .or_replace()
        .if_not_exists()
        .columns(("a", "b"))
        .as_select(Select::from("t").select(("a", "b")))
        .build();
    assert_eq!(schema_of(&name), Some("app"));
    for flag in [temporary, materialized, or_replace, if_not_exists] {
        assert_eq!(flag, Some(true));
    }
    assert_eq!(columns.unwrap().len(), 2);
    assert!(matches!(as_query, Some(CreateViewAsNode::SelectQuery(_))));

    let raw = RawNode {
        sql_fragments: vec!["SELECT 1".into()],
        parameters: Vec::new(),
    };
    let view = CreateView::new("v").as_raw(raw).build();
    assert!(matches!(view.as_query, Some(CreateViewAsNode::Raw(_))));

    // ----- DROP VIEW
    let DropViewNode {
        name,
        if_exists,
        materialized,
        cascade,
    } = DropView::new("app.v")
        .if_exists()
        .materialized()
        .cascade()
        .build();
    assert_eq!(schema_of(&name), Some("app"));
    for flag in [if_exists, materialized, cascade] {
        assert_eq!(flag, Some(true));
    }

    // ----- REFRESH MATERIALIZED VIEW
    let RefreshMaterializedViewNode {
        name,
        concurrently,
        with_no_data,
    } = RefreshMaterializedView::new("v")
        .concurrently()
        .with_no_data()
        .build();
    assert_eq!(name.identifier.name, "v");
    assert_eq!((concurrently, with_no_data), (Some(true), Some(true)));
}

// -------------------- Tables and Schemas --------------------

#[test]
fn tables_and_schemas_are_created_and_dropped() {
    // ----- DROP TABLE
    let DropTableNode {
        table,
        if_exists,
        cascade,
        temporary,
    } = DropTable::new("app.t")
        .if_exists()
        .cascade()
        .temporary()
        .build();
    assert_eq!(schema_of(&table.table), Some("app"));
    for flag in [if_exists, cascade, temporary] {
        assert_eq!(flag, Some(true));
    }

    // ----- CREATE SCHEMA
    let CreateSchemaNode {
        schema,
        if_not_exists,
    } = CreateSchema::new("app").if_not_exists().build();
    assert_eq!((schema.name.as_str(), if_not_exists), ("app", Some(true)));

    // ----- DROP SCHEMA
    let DropSchemaNode {
        schema,
        if_exists,
        cascade,
    } = DropSchema::new("app").if_exists().cascade().build();
    assert_eq!(schema.name, "app");
    assert_eq!((if_exists, cascade), (Some(true), Some(true)));
}

// -------------------- Types --------------------

#[test]
fn types() {
    // ----- CREATE TYPE
    let CreateTypeNode { name, enum_values } = CreateType::new("app.mood")
        .as_enum(["calm", "busy"])
        .build();
    assert_eq!(schema_of(&name), Some("app"));
    assert_eq!(enum_values.unwrap().values.len(), 2);

    // ----- DROP TYPE
    let DropTypeNode {
        name,
        additional_names,
        if_exists,
        cascade,
    } = DropType::new("a").and("b").if_exists().cascade().build();
    assert_eq!(name.identifier.name, "a");
    assert_eq!(additional_names.unwrap().len(), 1);
    assert_eq!((if_exists, cascade), (Some(true), Some(true)));

    // ----- ALTER TYPE
    let AlterTypeNode {
        name,
        add_value,
        rename_to,
        rename_value,
        set_schema,
    } = AlterType::new("mood")
        .add_value_before("tired", "busy")
        .if_not_exists()
        .build();
    assert_eq!(name.identifier.name, "mood");
    let added = add_value.unwrap();
    assert_eq!(added.is_before, Some(true));
    assert_eq!(added.if_not_exists, Some(true));
    assert!(added.neighbor_value.is_some());
    assert!(rename_to.is_none() && rename_value.is_none() && set_schema.is_none());

    assert!(
        AlterType::new("m")
            .rename_to("n")
            .build()
            .rename_to
            .is_some()
    );
    assert!(
        AlterType::new("m")
            .rename_value("a", "b")
            .build()
            .rename_value
            .is_some()
    );
    assert!(
        AlterType::new("m")
            .set_schema("s")
            .build()
            .set_schema
            .is_some()
    );
}

// -------------------- Builder Re-entry --------------------

#[test]
fn a_built_node_reenters_its_builder() {
    let table = CreateTable::new("t").column(Column::new("a", ColumnDataType::Integer));
    let reentered: CreateTable = table.clone().build().into();
    assert_eq!(reentered, table);
}
