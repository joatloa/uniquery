//! The SQL and errors that schema builders compile to.

use rusqlite::Connection;
use uniquery::{
    builder::*,
    compiler::{MysqlDialect, PostgresDialect, SqlCompiler, SqliteDialect},
    node::{
        AlterTableColumnAlterationNode, AlterTableNode, ColumnDataType as Type, OnCommitAction,
        OnModifyForeignAction, OperationNode,
    },
};

use crate::run;

// -------------------- Helpers --------------------

// Unchecked, so that every clause can be rendered in every dialect.

fn pg(statement: impl Into<OperationNode>) -> String {
    let compiled = PostgresDialect::compile_query_unchecked(&statement.into()).unwrap();
    assert!(compiled.parameters.is_empty(), "DDL cannot bind parameters");
    compiled.sql
}

fn mysql(statement: impl Into<OperationNode>) -> String {
    MysqlDialect::compile_query_unchecked(&statement.into())
        .unwrap()
        .sql
}

fn sqlite(statement: impl Into<OperationNode>) -> String {
    SqliteDialect::compile_query_unchecked(&statement.into())
        .unwrap()
        .sql
}

/// Compiles for SQLite and runs the statement on `database`.
fn apply(database: &Connection, statement: impl Into<OperationNode>) {
    let compiled = SqliteDialect::compile_query(&statement.into()).unwrap();
    assert!(compiled.parameters.is_empty(), "DDL cannot bind parameters");
    run(database, &compiled.sql, &[]);
}

fn fails<D: SqlCompiler>(statement: impl Into<OperationNode>) -> bool {
    D::compile_query(&statement.into()).is_err()
}

fn users() -> CreateTable {
    CreateTable::new("users")
        .column(Column::new("id", Type::Integer).primary_key())
        .column(Column::new("email", Type::Text).not_null().unique())
        .column(
            Column::new("org_id", Type::Integer)
                .references(Reference::to("orgs", "id").on_delete(OnModifyForeignAction::Cascade)),
        )
        .column(
            Column::new("age", Type::Integer)
                .default(18)
                .check(col("age").gte(0)),
        )
        .column(
            Column::new("handle", Type::Text)
                .generated_as(function("lower", "email"))
                .stored(),
        )
        .column(Column::new("created", Type::Text).default(function("datetime", val("now"))))
        .constraint(Constraint::unique(("org_id", "email")).name("users_org_email"))
}

// -------------------- Real Database --------------------

#[test]
fn a_schema_lives_in_a_real_database() {
    let database = Connection::open_in_memory().unwrap();
    database.execute_batch("PRAGMA foreign_keys = ON").unwrap();

    // ----- Create tables and an index
    let orgs = CreateTable::new("orgs")
        .if_not_exists()
        .column(
            Column::new("id", Type::Integer)
                .primary_key()
                .auto_increment(),
        )
        .column(Column::new("name", Type::Text).not_null());
    apply(&database, orgs);
    apply(&database, users());
    apply(
        &database,
        CreateIndex::new("users_adult")
            .on("users")
            .columns(("org_id", col("age").desc()))
            .unique()
            .where_(col("age").gte(18).and(col("email").ne("it's"))),
    );

    // ----- Constraints and generated columns are enforced
    database
        .execute_batch("INSERT INTO orgs (name) VALUES ('a'); INSERT INTO users (id, email, org_id) VALUES (1, 'Ada@X', 1)")
        .unwrap();
    assert_eq!(
        run(&database, "SELECT age, handle FROM users", &[]),
        ["18|ada@x"]
    );
    assert!(
        database
            .execute("INSERT INTO users (email, age) VALUES ('b', -1)", [])
            .is_err()
    );

    // ----- Views and CREATE TABLE AS
    apply(
        &database,
        CreateView::new("emails").as_select(
            Select::from("users")
                .select("email")
                .where_(col("age").gt(1)),
        ),
    );
    apply(
        &database,
        CreateTable::new("copy").as_select(Select::from("emails").select("email")),
    );
    assert_eq!(run(&database, "SELECT email FROM copy", &[]), ["Ada@X"]);

    // ----- Alter and drop
    apply(
        &database,
        AlterTable::new("copy").add_column(Column::new("n", Type::Integer).default(0)),
    );
    apply(
        &database,
        AlterTable::new("copy").rename_column("n", "count"),
    );
    apply(&database, AlterTable::new("copy").drop_column("count"));
    apply(&database, AlterTable::new("copy").rename_to("archive"));
    apply(&database, DropView::new("emails").if_exists());
    apply(&database, DropIndex::new("users_adult").if_exists());
    apply(&database, DropTable::new("archive"));
    apply(&database, DropTable::new("missing").if_exists());

    // ----- Verify what is left
    let left = run(
        &database,
        "SELECT name FROM sqlite_master WHERE type = 'table' AND name NOT LIKE 'sqlite_%' ORDER BY name",
        &[],
    );
    assert_eq!(left, ["orgs", "users"]);
}

// -------------------- CREATE TABLE --------------------

#[test]
fn create_table_in_postgres() {
    // ----- Every table option
    let table = CreateTable::new("app.events")
        .front_modifier("UNLOGGED")
        .if_not_exists()
        .column(Column::new("id", Type::BigInt).identity_always())
        .column(Column::new("kind", Type::Custom("app.kind".into())).not_null())
        .column(Column::new("tags", Type::Custom("text[]".into())))
        .column(Column::new("at", Type::TimestampTz).default(function("now", ())))
        .constraint(Constraint::primary_key("id").name("events_pk"))
        .constraint(
            Constraint::foreign_key("id", Reference::to("app.sources", "id"))
                .deferrable(true)
                .initially_deferred(true),
        );
    assert_eq!(
        pg(table),
        r#"CREATE UNLOGGED TABLE IF NOT EXISTS "app"."events" ("id" bigint GENERATED ALWAYS AS IDENTITY, "kind" app.kind NOT NULL, "tags" text[], "at" timestamp with time zone DEFAULT now(), CONSTRAINT "events_pk" PRIMARY KEY ("id"), FOREIGN KEY ("id") REFERENCES "app"."sources" ("id") DEFERRABLE INITIALLY DEFERRED)"#
    );

    // ----- Temporary table
    let session = CreateTable::new("s")
        .temporary()
        .column(Column::new("id", Type::Uuid))
        .on_commit(OnCommitAction::Drop);
    assert_eq!(
        pg(session),
        r#"CREATE TEMPORARY TABLE "s" ("id" uuid) ON COMMIT DROP"#
    );
}

#[test]
fn create_and_alter_table_in_mysql() {
    // ----- CREATE TABLE
    let table = CreateTable::new("t")
        .column(
            Column::new("id", Type::Integer)
                .unsigned()
                .not_null()
                .primary_key()
                .auto_increment(),
        )
        .column(Column::new("name", Type::VarcharN(40)).default("x"))
        .index("by_name", "name")
        .modifier("ENGINE=InnoDB");
    assert_eq!(
        mysql(table),
        "CREATE TABLE `t` (`id` integer UNSIGNED NOT NULL PRIMARY KEY AUTO_INCREMENT, `name` varchar(40) DEFAULT 'x', INDEX `by_name` (`name`)) ENGINE=InnoDB"
    );

    // ----- ALTER TABLE
    let change = AlterTable::new("t")
        .modify_column(Column::new("name", Type::Text).not_null())
        .add_unique_index("u", "name")
        .drop_index("by_name");
    assert_eq!(
        mysql(change),
        "ALTER TABLE `t` MODIFY COLUMN `name` text NOT NULL, ADD UNIQUE INDEX `u` (`name`), DROP INDEX `by_name`"
    );
}

#[test]
fn identity_by_default() {
    let table = CreateTable::new("t").column(Column::new("id", Type::Integer).identity());
    assert_eq!(
        pg(table),
        r#"CREATE TABLE "t" ("id" integer GENERATED BY DEFAULT AS IDENTITY)"#
    );
}

// -------------------- ALTER TABLE --------------------

#[test]
fn alter_table_in_postgres() {
    // ----- Column and constraint changes
    let change = AlterTable::new("users")
        .drop_constraint(DropConstraint::new("old").if_exists().cascade())
        .add_column(Column::new("score", Type::Integer).if_not_exists())
        .alter_column("age", |c| {
            c.set_type(Type::BigInt).using(col("age").add(lit(0)))
        })
        .alter_column("name", |c| c.set_default("anon").set_not_null())
        .alter_column("nick", |c| c.drop_default().drop_not_null())
        .add_constraint(Constraint::check(col("score").gte(0)).name("score_ok"))
        .drop_column_if_exists("legacy");
    assert_eq!(
        pg(change),
        r#"ALTER TABLE "users" DROP CONSTRAINT IF EXISTS "old" CASCADE, ADD COLUMN IF NOT EXISTS "score" integer, ALTER COLUMN "age" TYPE bigint USING "age" + 0, ALTER COLUMN "name" SET DEFAULT 'anon', ALTER COLUMN "name" SET NOT NULL, ALTER COLUMN "nick" DROP DEFAULT, ALTER COLUMN "nick" DROP NOT NULL, ADD CONSTRAINT "score_ok" CHECK ("score" >= 0), DROP COLUMN IF EXISTS "legacy""#
    );

    // ----- Changes that stand alone
    assert_eq!(
        pg(AlterTable::new("a").rename_constraint("x", "y")),
        r#"ALTER TABLE "a" RENAME CONSTRAINT "x" TO "y""#
    );
    assert_eq!(
        pg(AlterTable::new("a").set_schema("app")),
        r#"ALTER TABLE "a" SET SCHEMA "app""#
    );
}

// -------------------- Indexes and Views --------------------

#[test]
fn indexes_and_views() {
    // ----- Indexes
    let index = CreateIndex::new("i")
        .on("t")
        .columns("a")
        .using("gin")
        .nulls_not_distinct();
    assert_eq!(
        pg(index),
        r#"CREATE INDEX "i" ON "t" USING gin ("a") NULLS NOT DISTINCT"#
    );
    assert_eq!(mysql(DropIndex::new("i").on("t")), "DROP INDEX `i` ON `t`");
    assert_eq!(
        pg(DropIndex::new("app.i").cascade()),
        r#"DROP INDEX "app"."i" CASCADE"#
    );

    // ----- Views
    let select = || Select::from("t").select("a").where_(col("b").eq("it's"));
    assert_eq!(
        pg(CreateView::new("v")
            .or_replace()
            .columns("x")
            .as_select(select())),
        r#"CREATE OR REPLACE VIEW "v" ("x") AS SELECT "a" FROM "t" WHERE "b" = 'it''s'"#
    );
    assert_eq!(
        pg(CreateView::new("v")
            .materialized()
            .if_not_exists()
            .as_select(select())),
        r#"CREATE MATERIALIZED VIEW IF NOT EXISTS "v" AS SELECT "a" FROM "t" WHERE "b" = 'it''s'"#
    );
    assert_eq!(
        pg(DropView::new("v").materialized().if_exists().cascade()),
        r#"DROP MATERIALIZED VIEW IF EXISTS "v" CASCADE"#
    );
    assert_eq!(
        pg(RefreshMaterializedView::new("v").concurrently()),
        r#"REFRESH MATERIALIZED VIEW CONCURRENTLY "v" WITH DATA"#
    );
    assert_eq!(
        pg(RefreshMaterializedView::new("v").with_no_data()),
        r#"REFRESH MATERIALIZED VIEW "v" WITH NO DATA"#
    );
}

// -------------------- Schemas and Types --------------------

#[test]
fn schemas_and_types() {
    // ----- Schemas
    assert_eq!(
        pg(CreateSchema::new("app").if_not_exists()),
        r#"CREATE SCHEMA IF NOT EXISTS "app""#
    );
    assert_eq!(
        pg(DropSchema::new("app").if_exists().cascade()),
        r#"DROP SCHEMA IF EXISTS "app" CASCADE"#
    );

    // ----- Types
    assert_eq!(
        pg(CreateType::new("app.mood").as_enum(["calm", "it's"])),
        r#"CREATE TYPE "app"."mood" AS ENUM ('calm', 'it''s')"#
    );
    assert_eq!(
        pg(DropType::new("a").and("b").if_exists().cascade()),
        r#"DROP TYPE IF EXISTS "a", "b" CASCADE"#
    );
    assert_eq!(
        pg(AlterType::new("m").add_value_after("x", "y")),
        r#"ALTER TYPE "m" ADD VALUE 'x' AFTER 'y'"#
    );
    assert_eq!(
        pg(AlterType::new("m")
            .add_value_before("x", "y")
            .if_not_exists()),
        r#"ALTER TYPE "m" ADD VALUE IF NOT EXISTS 'x' BEFORE 'y'"#
    );
    assert_eq!(
        pg(AlterType::new("m").rename_to("n")),
        r#"ALTER TYPE "m" RENAME TO "n""#
    );
    assert_eq!(
        pg(AlterType::new("m").rename_value("a", "b")),
        r#"ALTER TYPE "m" RENAME VALUE 'a' TO 'b'"#
    );
    assert_eq!(
        pg(AlterType::new("m").set_schema("s")),
        r#"ALTER TYPE "m" SET SCHEMA "s""#
    );
}

// -------------------- Errors --------------------

// Each of these breaks exactly one rule.
#[test]
fn invalid_definitions_do_not_compile() {
    let table = |column: Column| CreateTable::new("t").column(column);
    let text = || Column::new("a", Type::Text);
    assert!(fails::<PostgresDialect>(table(text().stored())));
    assert!(fails::<PostgresDialect>(table(Column::new(
        "a",
        Type::Custom("x;".into())
    ))));
    assert!(fails::<PostgresDialect>(
        table(text()).constraint(Constraint::check(col("a").gt(0)).deferrable(true))
    ));
    assert!(fails::<PostgresDialect>(
        AlterType::new("m").rename_to("n").if_not_exists()
    ));
    assert!(fails::<PostgresDialect>(
        CreateTable::new("a.b.c").column(text())
    ));
}

#[test]
fn incomplete_definitions_compile_as_written() {
    let text = || Column::new("a", Type::Text);
    assert_eq!(
        pg(CreateTable::new("t")
            .column(text())
            .as_select(Select::from("u").select("a"))),
        r#"CREATE TABLE "t" ("a" text) AS SELECT "a" FROM "u""#
    );
    let ctas = CreateTable::new("copy")
        .column(Column::new("id", Type::Integer))
        .constraint(Constraint::unique("id"))
        .index("ix", "id")
        .as_select(Select::from("emails").select("email"));
    assert_eq!(
        pg(ctas),
        r#"CREATE TABLE "copy" ("id" integer, UNIQUE ("id"), INDEX "ix" ("id")) AS SELECT "email" FROM "emails""#
    );
    assert_eq!(pg(AlterTable::new("t")), r#"ALTER TABLE "t" "#);
    assert_eq!(
        pg(AlterTable::new("t").rename_to("u").drop_column("a")),
        r#"ALTER TABLE "t" RENAME TO "u", DROP COLUMN "a""#
    );
    assert_eq!(
        pg(AlterTable::new("t").alter_column("a", |c| c)),
        r#"ALTER TABLE "t" ALTER COLUMN "a""#
    );
    let node = AlterTableNode {
        column_alterations: Some(vec![AlterTableColumnAlterationNode::DropIndex(
            DropIndex::new("i").if_exists().on("t").cascade().build(),
        )]),
        ..AlterTable::new("t").build()
    };
    assert_eq!(
        pg(node),
        r#"ALTER TABLE "t" DROP INDEX IF EXISTS "i" ON "t" CASCADE"#
    );
}

#[test]
fn statements_an_engine_lacks_compile_to_sql() {
    assert_eq!(sqlite(CreateSchema::new("s")), r#"CREATE SCHEMA "s""#);
    assert_eq!(
        sqlite(CreateType::new("m").as_enum(["a"])),
        r#"CREATE TYPE "m" AS ENUM ('a')"#
    );
    assert_eq!(mysql(DropType::new("m")), "DROP TYPE `m`");
    assert_eq!(
        sqlite(RefreshMaterializedView::new("v")),
        r#"REFRESH MATERIALIZED VIEW "v" WITH DATA"#
    );
    assert_eq!(
        mysql(DropView::new("v").materialized()),
        "DROP MATERIALIZED VIEW `v`"
    );
    assert_eq!(
        sqlite(AlterTable::new("t").alter_column("a", |c| c.set_not_null())),
        r#"ALTER TABLE "t" ALTER COLUMN "a" SET NOT NULL"#
    );
    assert_eq!(
        pg(AlterTable::new("t").modify_column(Column::new("a", Type::Text))),
        r#"ALTER TABLE "t" MODIFY COLUMN "a" text"#
    );
    assert_eq!(
        pg(CreateTable::new("t").index("i", "a")),
        r#"CREATE TABLE "t" (INDEX "i" ("a"))"#
    );
}

// -------------------- Dialect Differences --------------------

#[test]
fn sqlite_many_alterations_compile() {
    let change = AlterTable::new("t").drop_column("a").drop_column("b");
    assert_eq!(
        sqlite(change),
        r#"ALTER TABLE "t" DROP COLUMN "a", DROP COLUMN "b""#
    );
}

#[test]
fn sqlite_drop_cascade_compiles() {
    assert_eq!(
        sqlite(DropTable::new("t").cascade()),
        r#"DROP TABLE "t" CASCADE"#
    );
}

#[test]
fn sqlite_replace_view_compiles() {
    let view = CreateView::new("v")
        .or_replace()
        .as_select(Select::from("t").select("a"));
    assert_eq!(
        sqlite(view),
        r#"CREATE OR REPLACE VIEW "v" AS SELECT "a" FROM "t""#
    );
}

#[test]
fn mysql_partial_index_compiles() {
    let index = CreateIndex::new("i")
        .on("t")
        .columns("a")
        .where_(col("a").gt(0));
    assert_eq!(mysql(index), "CREATE INDEX `i` ON `t` (`a`) WHERE `a` > 0");
}

#[test]
fn column_types_compile_for_every_engine() {
    let table = |kind| CreateTable::new("t").column(Column::new("a", kind));
    assert_eq!(pg(table(Type::Blob)), r#"CREATE TABLE "t" ("a" blob)"#);
    assert_eq!(mysql(table(Type::Jsonb)), "CREATE TABLE `t` (`a` jsonb)");
    assert_eq!(sqlite(table(Type::Blob)), r#"CREATE TABLE "t" ("a" blob)"#);
}

#[test]
fn incomplete_indexes_compile_as_written() {
    assert_eq!(
        pg(CreateIndex::new("i").on("t")),
        r#"CREATE INDEX "i" ON "t""#
    );
    assert_eq!(
        pg(CreateIndex::new("i").columns("a")),
        r#"CREATE INDEX "i" ("a")"#
    );
}

#[test]
fn mysql_parenthesizes_indexed_expressions() {
    let index = CreateIndex::new("i")
        .on("t")
        .columns(function("lower", "name"));
    assert_eq!(mysql(index), "CREATE INDEX `i` ON `t` ((lower(`name`)))");
}

#[test]
fn mysql_parenthesizes_indexed_order_by_expressions() {
    let index = CreateIndex::new("i").on("t").columns((
        "a",
        col("age").desc(),
        function("lower", "name").asc(),
    ));
    assert_eq!(
        mysql(index),
        "CREATE INDEX `i` ON `t` (`a`, `age` DESC, (lower(`name`)) ASC)"
    );
}
