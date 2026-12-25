//! Tables, indexes, types, views and schemas.
//!
//! Schema statements carry no bound values: both libraries write literals.

use criterion::Criterion;
use sea_query::{
    ColumnDef, ConditionalStatement, Expr, ExprTrait, ForeignKey, ForeignKeyAction, Func, Index,
    PostgresQueryBuilder, Table, Value, extension::postgres::Type,
};
use uniquery::{
    builder::{
        AlterTable, AlterType, Column, Constraint, CreateIndex, CreateSchema, CreateTable,
        CreateType, CreateView, DropIndex, DropSchema, DropTable, DropType, DropView, Reference,
        RefreshMaterializedView, Select, col, count, function, sum,
    },
    node::{ColumnDataType, OnModifyForeignAction, OperationNode},
};

use crate::support::{compare, uniquery_only};

/// Compiles a SeaQuery table or index statement.
macro_rules! sea_schema {
    () => {
        |statement| (statement.build(PostgresQueryBuilder), Vec::<Value>::new())
    };
}

/// Compiles a SeaQuery type statement.
macro_rules! sea_type {
    () => {
        |statement| {
            (
                statement.to_string(PostgresQueryBuilder),
                Vec::<Value>::new(),
            )
        }
    };
}

// -------------------- CREATE TABLE --------------------
// Constraints and defaults on columns, a generated column, a foreign key and a
// composite unique constraint.

fn uniquery_create_table() -> OperationNode {
    CreateTable::new("invoices")
        .if_not_exists()
        .column(
            Column::new("id", ColumnDataType::BigInt)
                .not_null()
                .primary_key(),
        )
        .column(Column::new("account_id", ColumnDataType::BigInt).not_null())
        .column(
            Column::new("number", ColumnDataType::Text)
                .not_null()
                .unique(),
        )
        .column(
            Column::new("status", ColumnDataType::Text)
                .not_null()
                .default("draft"),
        )
        .column(
            Column::new("subtotal", ColumnDataType::Integer)
                .not_null()
                .check(col("subtotal").gte(0)),
        )
        .column(
            Column::new("tax", ColumnDataType::Integer)
                .not_null()
                .default(0),
        )
        .column(
            Column::new("total", ColumnDataType::Integer)
                .generated_as(col("subtotal").add(col("tax")))
                .stored(),
        )
        .column(
            Column::new("issued_at", ColumnDataType::TimestampTz)
                .not_null()
                .default(function("now", ())),
        )
        .constraint(Constraint::unique(("account_id", "number")).name("invoices_account_number"))
        .constraint(
            Constraint::foreign_key(
                "account_id",
                Reference::to("accounts", "id")
                    .on_delete(OnModifyForeignAction::Cascade)
                    .on_update(OnModifyForeignAction::Restrict),
            )
            .name("invoices_account_fk"),
        )
        .into()
}

fn sea_query_create_table() -> sea_query::TableCreateStatement {
    Table::create()
        .table("invoices")
        .if_not_exists()
        .col(ColumnDef::new("id").big_integer().not_null().primary_key())
        .col(ColumnDef::new("account_id").big_integer().not_null())
        .col(ColumnDef::new("number").text().not_null().unique_key())
        .col(ColumnDef::new("status").text().not_null().default("draft"))
        .col(
            ColumnDef::new("subtotal")
                .integer()
                .not_null()
                .check(Expr::col("subtotal").gte(0)),
        )
        .col(ColumnDef::new("tax").integer().not_null().default(0))
        .col(
            ColumnDef::new("total")
                .integer()
                .generated(Expr::col("subtotal").add(Expr::col("tax")), true),
        )
        .col(
            ColumnDef::new("issued_at")
                .timestamp_with_time_zone()
                .not_null()
                .default(Func::cust("now")),
        )
        .foreign_key(
            ForeignKey::create()
                .name("invoices_account_fk")
                .from("invoices", "account_id")
                .to("accounts", "id")
                .on_delete(ForeignKeyAction::Cascade)
                .on_update(ForeignKeyAction::Restrict),
        )
        .index(
            Index::create()
                .unique()
                .name("invoices_account_number")
                .col("account_id")
                .col("number"),
        )
        .to_owned()
}

// -------------------- ALTER TABLE --------------------
// Several actions in one statement. PostgreSQL does not allow a rename to be
// combined with them.

fn uniquery_alter_table() -> OperationNode {
    AlterTable::new("invoices")
        .add_column(
            Column::new("currency", ColumnDataType::Text)
                .not_null()
                .default("EUR"),
        )
        .add_column(Column::new("paid_at", ColumnDataType::TimestampTz).if_not_exists())
        .alter_column("number", |column| {
            column.set_type(ColumnDataType::VarcharN(64))
        })
        .drop_column("tax_code")
        .drop_column_if_exists("legacy_id")
        .drop_constraint("invoices_old_check")
        .into()
}

fn sea_query_alter_table() -> sea_query::TableAlterStatement {
    Table::alter()
        .table("invoices")
        .add_column(ColumnDef::new("currency").text().not_null().default("EUR"))
        .add_column_if_not_exists(ColumnDef::new("paid_at").timestamp_with_time_zone())
        .modify_column(ColumnDef::new("number").string_len(64))
        .drop_column("tax_code")
        .drop_column_if_exists("legacy_id")
        .drop_constraint("invoices_old_check")
        .to_owned()
}

// -------------------- DROP TABLE --------------------

fn uniquery_drop_table() -> OperationNode {
    DropTable::new("billing.invoices")
        .if_exists()
        .cascade()
        .into()
}

fn sea_query_drop_table() -> sea_query::TableDropStatement {
    Table::drop()
        .table(("billing", "invoices"))
        .if_exists()
        .cascade()
        .to_owned()
}

// -------------------- CREATE INDEX --------------------
// A unique, partial, multi-column index with a sort direction.

fn uniquery_create_index() -> OperationNode {
    CreateIndex::new("invoices_open")
        .if_not_exists()
        .unique()
        .on("invoices")
        .using("btree")
        .columns(("account_id", col("issued_at").desc()))
        .where_(col("status").ne("paid").and(col("subtotal").gt(0)))
        .into()
}

fn sea_query_create_index() -> sea_query::IndexCreateStatement {
    Index::create()
        .if_not_exists()
        .unique()
        .name("invoices_open")
        .table("invoices")
        .index_type(sea_query::IndexType::BTree)
        .col("account_id")
        .col(("issued_at", sea_query::IndexOrder::Desc))
        .and_where(
            Expr::col("status")
                .ne("paid")
                .and(Expr::col("subtotal").gt(0)),
        )
        .to_owned()
}

// -------------------- DROP INDEX --------------------

fn uniquery_drop_index() -> OperationNode {
    DropIndex::new("billing.invoices_open").if_exists().into()
}

fn sea_query_drop_index() -> sea_query::IndexDropStatement {
    Index::drop()
        .name("invoices_open")
        .table(("billing", "invoices"))
        .if_exists()
        .to_owned()
}

// -------------------- TYPES --------------------

const STATES: [&str; 5] = ["draft", "open", "paid", "void", "uncollectible"];

fn uniquery_create_type() -> OperationNode {
    CreateType::new("billing.invoice_state")
        .as_enum(STATES)
        .build()
        .into()
}

fn sea_query_create_type() -> sea_query::extension::postgres::TypeCreateStatement {
    Type::create()
        .as_enum(("billing", "invoice_state"))
        .values(STATES)
        .to_owned()
}

fn uniquery_alter_type() -> OperationNode {
    AlterType::new("billing.invoice_state")
        .add_value_after("overdue", "open")
        .if_not_exists()
        .build()
        .into()
}

fn sea_query_alter_type() -> sea_query::extension::postgres::TypeAlterStatement {
    Type::alter()
        .name(("billing", "invoice_state"))
        .add_value("overdue")
        .if_not_exists()
        .after("open")
}

fn uniquery_drop_type() -> OperationNode {
    DropType::new("billing.invoice_state")
        .and("billing.payment_state")
        .if_exists()
        .cascade()
        .build()
        .into()
}

fn sea_query_drop_type() -> sea_query::extension::postgres::TypeDropStatement {
    Type::drop()
        .names([("billing", "invoice_state"), ("billing", "payment_state")])
        .if_exists()
        .cascade()
        .to_owned()
}

// -------------------- UNIQUERY ONLY --------------------
// SeaQuery has no builders for views or schemas.

fn uniquery_create_view() -> OperationNode {
    CreateView::new("billing.open_totals")
        .materialized()
        .if_not_exists()
        .columns(("account_id", "invoices", "outstanding"))
        .as_select(
            Select::from("invoices")
                .select((
                    "account_id",
                    count("id").as_("invoices"),
                    sum("total").as_("outstanding"),
                ))
                .where_(col("status").in_(["open", "overdue"]))
                .group_by("account_id"),
        )
        .into()
}

fn uniquery_drop_view() -> OperationNode {
    DropView::new("billing.open_totals")
        .materialized()
        .if_exists()
        .cascade()
        .into()
}

fn uniquery_refresh() -> OperationNode {
    RefreshMaterializedView::new("billing.open_totals")
        .concurrently()
        .into()
}

fn uniquery_create_schema() -> OperationNode {
    CreateSchema::new("billing").if_not_exists().into()
}

fn uniquery_drop_schema() -> OperationNode {
    DropSchema::new("billing").if_exists().cascade().into()
}

pub fn benches(c: &mut Criterion) {
    compare(
        c,
        "create_table",
        uniquery_create_table,
        sea_query_create_table,
        sea_schema!(),
    );
    compare(
        c,
        "alter_table",
        uniquery_alter_table,
        sea_query_alter_table,
        sea_schema!(),
    );
    compare(
        c,
        "drop_table",
        uniquery_drop_table,
        sea_query_drop_table,
        sea_schema!(),
    );
    compare(
        c,
        "create_index",
        uniquery_create_index,
        sea_query_create_index,
        sea_schema!(),
    );
    compare(
        c,
        "drop_index",
        uniquery_drop_index,
        sea_query_drop_index,
        sea_schema!(),
    );
    compare(
        c,
        "create_type",
        uniquery_create_type,
        sea_query_create_type,
        sea_type!(),
    );
    compare(
        c,
        "alter_type",
        uniquery_alter_type,
        sea_query_alter_type,
        sea_type!(),
    );
    compare(
        c,
        "drop_type",
        uniquery_drop_type,
        sea_query_drop_type,
        sea_type!(),
    );
    uniquery_only(c, "create_view", uniquery_create_view);
    uniquery_only(c, "drop_view", uniquery_drop_view);
    uniquery_only(c, "refresh_materialized_view", uniquery_refresh);
    uniquery_only(c, "create_schema", uniquery_create_schema);
    uniquery_only(c, "drop_schema", uniquery_drop_schema);
}
