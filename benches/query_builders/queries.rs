//! `SELECT`, `INSERT`, `UPDATE`, `DELETE` and `MERGE`.

use criterion::Criterion;
use sea_query::{
    CommonTableExpression, Expr, ExprTrait, Func, OnConflict, Order, PostgresQueryBuilder, Query,
    WindowStatement,
};
use uniquery::builder::{self as uq, col, count, row_number, sum, window};
use uniquery::node::OperationNode;

use crate::support::{compare, uniquery_only};

/// Compiles any SeaQuery query statement. A macro, because the statement types
/// share these methods without sharing an object-safe trait.
macro_rules! sea_compile {
    () => {
        |statement| {
            let (sql, values) = statement.build(PostgresQueryBuilder);
            (sql, values.0)
        }
    };
}

// -------------------- SELECT --------------------
// A CTE, two joins, a subquery, CASE, a window function, grouping and paging.

fn uniquery_select() -> OperationNode {
    let spending = uq::Select::from("orders")
        .select(("user_id", sum("total").as_("spent")))
        .where_(col("status").eq("paid"))
        .group_by("user_id");
    let subscribers = uq::Select::from("subscriptions")
        .select("user_id")
        .where_(col("plan").in_(["pro", "team"]));
    uq::Select::from("users as u")
        .with("spending", spending)
        .select((
            "u.id",
            "u.name",
            "s.spent",
            count(col("o.id")).as_("orders"),
            uq::case()
                .when(col("s.spent").gt(1000))
                .then("gold")
                .else_("standard")
                .end()
                .as_("tier"),
            row_number()
                .over(
                    window()
                        .partition_by("u.region")
                        .order_by(col("s.spent").desc()),
                )
                .as_("rank"),
        ))
        .inner_join("spending as s", col("s.user_id").eq(col("u.id")))
        .left_join("orders as o", col("o.user_id").eq(col("u.id")))
        .where_(col("u.active").eq(true))
        .where_(col("u.age").between(18, 65))
        .where_(col("u.id").in_(subscribers))
        .group_by(("u.id", "u.name", "u.region", "s.spent"))
        .having(uq::Expr::from(count(col("o.id"))).gt(2))
        .order_by((col("s.spent").desc(), col("u.id").asc()))
        .limit(20)
        .offset(40)
        .into()
}

fn sea_query_select() -> sea_query::SelectStatement {
    let spending = Query::select()
        .column("user_id")
        .expr_as(Func::sum(Expr::col("total")), "spent")
        .from("orders")
        .and_where(Expr::col("status").eq("paid"))
        .group_by_col("user_id")
        .to_owned();
    let subscribers = Query::select()
        .column("user_id")
        .from("subscriptions")
        .and_where(Expr::col("plan").is_in(["pro", "team"]))
        .to_owned();
    Query::select()
        .with_cte(
            CommonTableExpression::new()
                .query(spending)
                .table_name("spending")
                .to_owned(),
        )
        .columns([("u", "id"), ("u", "name"), ("s", "spent")])
        .expr_as(Func::count(Expr::col(("o", "id"))), "orders")
        .expr_as(
            Expr::case(Expr::col(("s", "spent")).gt(1000), "gold").finally("standard"),
            "tier",
        )
        .expr_window_as(
            Func::cust("row_number"),
            WindowStatement::partition_by(("u", "region"))
                .order_by(("s", "spent"), Order::Desc)
                .to_owned(),
            "rank",
        )
        .from_as("users", "u")
        .join_as(
            sea_query::JoinType::InnerJoin,
            "spending",
            "s",
            Expr::col(("s", "user_id")).equals(("u", "id")),
        )
        .join_as(
            sea_query::JoinType::LeftJoin,
            "orders",
            "o",
            Expr::col(("o", "user_id")).equals(("u", "id")),
        )
        .and_where(Expr::col(("u", "active")).eq(true))
        .and_where(Expr::col(("u", "age")).between(18, 65))
        .and_where(Expr::col(("u", "id")).in_subquery(subscribers))
        .group_by_columns([("u", "id"), ("u", "name"), ("u", "region"), ("s", "spent")])
        .and_having(Func::count(Expr::col(("o", "id"))).gt(2))
        .order_by(("s", "spent"), Order::Desc)
        .order_by(("u", "id"), Order::Asc)
        .limit(20)
        .offset(40)
        .to_owned()
}

// -------------------- INSERT --------------------
// Several rows, an upsert with a condition, and RETURNING.

const USERS: [(&str, &str, i32); 3] = [
    ("ada@example.com", "Ada", 36),
    ("linus@example.com", "Linus", 55),
    ("grace@example.com", "Grace", 45),
];

fn uniquery_insert() -> OperationNode {
    uq::Insert::into("users")
        .columns(("email", "name", "age"))
        .rows(USERS)
        .on_conflict("email")
        .do_update(|update| {
            update
                .set("name", col("excluded.name"))
                .set("visits", col("users.visits").add(1))
                .where_(col("users.locked").eq(false))
        })
        .returning(("id", "email"))
        .into()
}

fn sea_query_insert() -> sea_query::InsertStatement {
    let mut insert = Query::insert();
    insert.into_table("users").columns(["email", "name", "age"]);
    for (email, name, age) in USERS {
        insert.values_panic([email.into(), name.into(), age.into()]);
    }
    insert
        .on_conflict(
            OnConflict::column("email")
                .value("name", Expr::col(("excluded", "name")))
                .value("visits", Expr::col(("users", "visits")).add(1))
                .action_and_where(Expr::col(("users", "locked")).eq(false))
                .to_owned(),
        )
        .returning(Query::returning().columns(["id", "email"]))
        .to_owned()
}

// -------------------- UPDATE --------------------
// Values computed from a joined table, several conditions, and RETURNING.

fn uniquery_update() -> OperationNode {
    uq::Update::table("accounts")
        .set(
            "balance",
            col("accounts.balance").add(col("payments.amount")),
        )
        .set("status", "settled")
        .from("payments")
        .where_(col("payments.account_id").eq(col("accounts.id")))
        .where_(col("payments.state").eq("cleared"))
        .where_(col("payments.amount").gt(0))
        .returning(("accounts.id", "accounts.balance"))
        .into()
}

fn sea_query_update() -> sea_query::UpdateStatement {
    Query::update()
        .table("accounts")
        .value(
            "balance",
            Expr::col(("accounts", "balance")).add(Expr::col(("payments", "amount"))),
        )
        .value("status", "settled")
        .from("payments")
        .and_where(Expr::col(("payments", "account_id")).equals(("accounts", "id")))
        .and_where(Expr::col(("payments", "state")).eq("cleared"))
        .and_where(Expr::col(("payments", "amount")).gt(0))
        .returning(Query::returning().columns([("accounts", "id"), ("accounts", "balance")]))
        .to_owned()
}

// -------------------- DELETE --------------------
// An OR group, a subquery, and RETURNING.

fn uniquery_delete() -> OperationNode {
    let banned = uq::Select::from("users")
        .select("id")
        .where_(col("banned").eq(true));
    uq::Delete::from("sessions")
        .where_(
            col("expires_at")
                .lt(1_700_000_000_i64)
                .or(col("revoked").eq(true)),
        )
        .where_(col("user_id").in_(banned))
        .returning(("id", "user_id"))
        .into()
}

fn sea_query_delete() -> sea_query::DeleteStatement {
    let banned = Query::select()
        .column("id")
        .from("users")
        .and_where(Expr::col("banned").eq(true))
        .to_owned();
    Query::delete()
        .from_table("sessions")
        .and_where(
            Expr::col("expires_at")
                .lt(1_700_000_000_i64)
                .or(Expr::col("revoked").eq(true)),
        )
        .and_where(Expr::col("user_id").in_subquery(banned))
        .returning(Query::returning().columns(["id", "user_id"]))
        .to_owned()
}

// -------------------- MERGE --------------------
// SeaQuery has no MERGE.

fn uniquery_merge() -> OperationNode {
    let incoming = uq::Select::from("deliveries")
        .select(("sku", sum("qty").as_("qty")))
        .group_by("sku");
    uq::Merge::into("stock")
        .using(incoming.as_("d"), col("stock.sku").eq(col("d.sku")))
        .when_matched()
        .and(col("d.qty").eq(0))
        .then_delete()
        .when_matched()
        .then_update(|update| update.set("qty", col("stock.qty").add(col("d.qty"))))
        .when_not_matched()
        .then_insert(("sku", "qty"), (col("d.sku"), col("d.qty")))
        .returning(("stock.sku", "stock.qty"))
        .into()
}

pub fn benches(c: &mut Criterion) {
    compare(
        c,
        "select",
        uniquery_select,
        sea_query_select,
        sea_compile!(),
    );
    compare(
        c,
        "insert",
        uniquery_insert,
        sea_query_insert,
        sea_compile!(),
    );
    compare(
        c,
        "update",
        uniquery_update,
        sea_query_update,
        sea_compile!(),
    );
    compare(
        c,
        "delete",
        uniquery_delete,
        sea_query_delete,
        sea_compile!(),
    );
    uniquery_only(c, "merge", uniquery_merge);
}
