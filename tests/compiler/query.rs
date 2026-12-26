//! The SQL, parameters and errors that query builders compile to.

use rusqlite::Connection;
use uniquery::{
    builder::*,
    compiler::{CompiledQueryTemplate, MysqlDialect, PostgresDialect, SqlCompiler, SqliteDialect},
    node::{ColumnDataType, ExplainFormat, OperationNode, SqlValue},
};

use crate::run;

// -------------------- Helpers --------------------

fn shop() -> Connection {
    let database = Connection::open_in_memory().unwrap();
    database
        .execute_batch(
            r#"
            CREATE TABLE customers (id INTEGER PRIMARY KEY, name TEXT, active INTEGER);
            CREATE TABLE orders (id INTEGER PRIMARY KEY, customer_id INTEGER, total INTEGER);
            CREATE TABLE stock (sku TEXT PRIMARY KEY, qty INTEGER);
            INSERT INTO customers VALUES (1, 'ada', 1), (2, 'bo', 1), (3, 'cy', 0);
            INSERT INTO orders VALUES (1, 1, 50), (2, 1, 200), (3, 2, 30), (4, 3, 500);
            INSERT INTO stock VALUES ('apple', 5), ('pear', 0);
            "#,
        )
        .unwrap();
    database
}

/// Compiles for SQLite and runs the statement on `database`.
fn on(database: &Connection, query: impl Into<OperationNode>) -> Vec<String> {
    let compiled = SqliteDialect::compile_query(&query.into()).unwrap();
    run(database, &compiled.sql, &compiled.parameters)
}

fn pg(query: impl Into<OperationNode>) -> String {
    PostgresDialect::compile_query(&query.into()).unwrap().sql
}

fn fails<D: SqlCompiler>(query: impl Into<OperationNode>) -> bool {
    D::compile_query(&query.into()).is_err()
}

fn ids(table: &str) -> Select {
    Select::from(table).select("id")
}

// -------------------- SELECT --------------------

#[test]
fn a_report_with_every_common_clause() {
    // ----- Setup
    let spending = Select::from("orders")
        .select(("customer_id", sum("total").as_("spent")))
        .group_by("customer_id");
    let report = Select::from("customers as c")
        .with("spending", spending)
        .select(("c.name", "s.spent", count_all().as_("orders")))
        .inner_join("spending as s", col("s.customer_id").eq(col("c.id")))
        .left_join("orders as o", col("o.customer_id").eq(col("c.id")))
        .where_(col("c.active").eq(true))
        .group_by(("c.name", "s.spent"))
        .having(Expr::from(count_all()).gte(1))
        .order_by(col("s.spent").desc())
        .limit(10)
        .offset(0);

    // ----- Verify
    assert_eq!(
        pg(report.clone()),
        r#"WITH "spending" AS (SELECT "customer_id", sum("total") AS "spent" FROM "orders" GROUP BY "customer_id") SELECT "c"."name", "s"."spent", count(*) AS "orders" FROM "customers" AS "c" INNER JOIN "spending" AS "s" ON "s"."customer_id" = "c"."id" LEFT JOIN "orders" AS "o" ON "o"."customer_id" = "c"."id" WHERE "c"."active" = $1 GROUP BY "c"."name", "s"."spent" HAVING count(*) >= $2 ORDER BY "s"."spent" DESC LIMIT $3 OFFSET $4"#
    );
    assert_eq!(on(&shop(), report), ["ada|250|2", "bo|30|1"]);
}

#[test]
fn parameters_are_numbered_in_reading_order() {
    let query = Select::from("t")
        .with("w", Select::from("u").select("a").where_(col("a").eq(1)))
        .select(col("a").add(2).as_("b"))
        .where_(col("c").eq(3))
        .limit(4);
    let compiled = query.compile::<PostgresDialect>().unwrap();
    assert_eq!(
        compiled.sql,
        r#"WITH "w" AS (SELECT "a" FROM "u" WHERE "a" = $1) SELECT "a" + $2 AS "b" FROM "t" WHERE "c" = $3 LIMIT $4"#
    );
    assert_eq!(compiled.parameters, [1, 2, 3, 4].map(SqlValue::Int));
    assert_eq!(
        query.compile::<MysqlDialect>().unwrap().sql,
        "WITH `w` AS (SELECT `a` FROM `u` WHERE `a` = ?) SELECT `a` + ? AS `b` FROM `t` WHERE `c` = ? LIMIT ?"
    );
}

#[test]
fn recursive_and_set_queries() {
    // ----- Recursive CTE
    let step = Select::from("n")
        .select(col("i").add(lit(1)))
        .where_(col("i").lt(lit(4)));
    let numbers = Select::from("n")
        .select("i")
        .with(
            ("n", ["i"]),
            Select::new().select(lit(1).as_("i")).union_all(step),
        )
        .with_recursive();
    assert_eq!(on(&shop(), numbers), ["1", "2", "3", "4"]);

    // ----- Nested EXCEPT
    let nested = ids("customers").except(ids("orders").except(ids("customers")));
    assert_eq!(
        pg(nested.clone()),
        r#"SELECT "id" FROM "customers" EXCEPT (SELECT "id" FROM "orders" EXCEPT SELECT "id" FROM "customers")"#
    );
    assert_eq!(on(&shop(), nested), ["1", "2", "3"]);

    // ----- Mixed operators and a limited operand
    let mixed = ids("a").union(ids("b")).intersect(ids("c"));
    assert_eq!(
        pg(mixed),
        r#"(SELECT "id" FROM "a" UNION SELECT "id" FROM "b") INTERSECT SELECT "id" FROM "c""#
    );
    let limited = ids("a").union(ids("b").order_by("id").limit(1));
    assert_eq!(
        pg(limited),
        r#"SELECT "id" FROM "a" UNION (SELECT "id" FROM "b" ORDER BY "id" LIMIT $1)"#
    );
}

#[test]
fn joins_subqueries_locks_and_modifiers() {
    // ----- Joins and row locks
    let latest = Select::from("orders").select("total").as_("latest");
    let query = Select::from(ids("customers").distinct().as_("c"))
        .select("c.id")
        .right_join("r", col("r.id").eq(col("c.id")))
        .full_join("f", col("f.id").eq(col("c.id")))
        .left_join_lateral(latest, lit(true))
        .for_no_key_update()
        .lock_of("c")
        .no_wait();
    assert_eq!(
        pg(query),
        r#"SELECT "c"."id" FROM (SELECT DISTINCT "id" FROM "customers") AS "c" RIGHT JOIN "r" ON "r"."id" = "c"."id" FULL JOIN "f" ON "f"."id" = "c"."id" LEFT JOIN LATERAL (SELECT "total" FROM "orders") AS "latest" ON TRUE FOR NO KEY UPDATE OF "c" NOWAIT"#
    );

    // ----- DISTINCT ON and FETCH
    assert_eq!(
        pg(Select::from("t")
            .select("a")
            .distinct_on("a")
            .fetch_first(3)),
        r#"SELECT DISTINCT ON ("a") "a" FROM "t" FETCH NEXT $1 ROWS ONLY"#
    );

    // ----- EXPLAIN
    assert_eq!(
        pg(Select::from("t")
            .select("a")
            .explain_analyze()
            .explain_format(ExplainFormat::Json)),
        r#"EXPLAIN (ANALYZE, FORMAT JSON) SELECT "a" FROM "t""#
    );
}

#[test]
fn shared_locks_lateral_joins_and_materialization() {
    assert_eq!(
        pg(Select::from("t").select("a").for_share()),
        r#"SELECT "a" FROM "t" FOR SHARE"#
    );
    assert_eq!(
        pg(Select::from("t").select("a").for_key_share()),
        r#"SELECT "a" FROM "t" FOR KEY SHARE"#
    );
    let query = Select::from("t")
        .with("w", ids("u").not_materialized())
        .select("a")
        .inner_join_lateral(ids("v").as_("l"), lit(true));
    assert_eq!(
        pg(query),
        r#"WITH "w" AS NOT MATERIALIZED (SELECT "id" FROM "u") SELECT "a" FROM "t" INNER JOIN LATERAL (SELECT "id" FROM "v") AS "l" ON TRUE"#
    );
}

// -------------------- INSERT --------------------

#[test]
fn insert_and_upsert() {
    // ----- Upsert with RETURNING
    let database = shop();
    let upsert = Insert::into("stock")
        .columns(("sku", "qty"))
        .rows([("apple", 2), ("plum", 7)])
        .on_conflict("sku")
        .do_update(|update| update.set("qty", col("stock.qty").add(col("excluded.qty"))))
        .returning(("sku", "qty"));
    assert_eq!(
        pg(upsert.clone()),
        r#"INSERT INTO "stock" ("sku", "qty") VALUES ($1, $2), ($3, $4) ON CONFLICT ("sku") DO UPDATE SET "qty" = "stock"."qty" + "excluded"."qty" RETURNING "sku", "qty""#
    );
    assert_eq!(on(&database, upsert), ["apple|7", "plum|7"]);

    // ----- Ignore on conflict
    let ignored = Insert::into("stock")
        .or_ignore()
        .columns(("sku", "qty"))
        .values(("apple", 100));
    assert!(on(&database, ignored).is_empty());

    // ----- Replace
    let replaced = Insert::into("stock")
        .replace()
        .columns(("sku", "qty"))
        .values(("pear", 9));
    on(&database, replaced);

    // ----- Insert from a query
    let copied = Insert::into("stock").columns(("sku", "qty")).from_select(
        Select::from("customers")
            .select(("name", "id"))
            .where_(col("active").eq(false)),
    );
    on(&database, copied);
    assert_eq!(
        on(
            &database,
            Select::from("stock").select(("sku", "qty")).order_by("sku")
        ),
        ["apple|7", "cy|3", "pear|9", "plum|7"]
    );
}

#[test]
fn mysql_and_postgres_insert_forms() {
    // ----- ON DUPLICATE KEY
    let duplicate = Insert::into("t")
        .columns(("a", "b"))
        .values((1, default_value()))
        .on_duplicate_key_update("b", 2);
    assert_eq!(
        duplicate.compile::<MysqlDialect>().unwrap().sql,
        "INSERT INTO `t` (`a`, `b`) VALUES (?, DEFAULT) ON DUPLICATE KEY UPDATE `b` = ?"
    );

    // ----- Named constraint
    let constraint = Insert::into("t")
        .values(val(1))
        .on_constraint("t_pkey")
        .do_nothing();
    assert_eq!(
        pg(constraint),
        r#"INSERT INTO "t" VALUES ($1) ON CONFLICT ON CONSTRAINT "t_pkey" DO NOTHING"#
    );

    // ----- Default values
    assert_eq!(
        pg(Insert::into("t").default_values()),
        r#"INSERT INTO "t" DEFAULT VALUES"#
    );

    // ----- Cast value
    let timestamp = cast(val("2026-01-02 03:04:05"), ColumnDataType::Timestamp);
    assert_eq!(
        pg(Insert::into("t").columns("at").values(timestamp)),
        r#"INSERT INTO "t" ("at") VALUES (CAST($1 AS timestamp))"#
    );
}

// -------------------- UPDATE and DELETE --------------------

#[test]
fn update_and_delete() {
    let database = shop();

    // ----- UPDATE with a joined table
    let update = Update::table("orders")
        .from("customers")
        .set("total", col("orders.total").mul(2))
        .where_(col("customers.id").eq(col("orders.customer_id")))
        .where_(col("customers.name").eq(val("bo")))
        .returning("total");
    assert_eq!(
        pg(update.clone()),
        r#"UPDATE "orders" SET "total" = "orders"."total" * $1 FROM "customers" WHERE "customers"."id" = "orders"."customer_id" AND "customers"."name" = $2 RETURNING "total""#
    );
    assert_eq!(on(&database, update), ["60"]);

    // ----- DELETE with a subquery
    let inactive = ids("customers").where_(col("active").eq(false));
    let delete = Delete::from("orders")
        .where_(col("customer_id").in_(inactive))
        .returning("id");
    assert_eq!(on(&database, delete), ["4"]);

    // ----- DELETE with USING
    let joined = Delete::from("a")
        .using(("a", "b"))
        .where_(col("a.id").eq(col("b.id")));
    assert_eq!(
        joined.compile::<MysqlDialect>().unwrap().sql,
        "DELETE FROM `a` USING `a`, `b` WHERE `a`.`id` = `b`.`id`"
    );

    // ----- DELETE with ORDER BY and LIMIT
    let oldest = Delete::from("a").order_by("id").limit(1);
    assert_eq!(
        oldest.compile::<MysqlDialect>().unwrap().sql,
        "DELETE FROM `a` ORDER BY `id` LIMIT ?"
    );
}

// -------------------- MERGE --------------------

#[test]
fn merge() {
    let query = Merge::into("a")
        .using("b", col("a.id").eq(col("b.id")))
        .when_matched()
        .and(col("b.n").gt(1))
        .then_update(|update| update.set("n", 2).set("m", col("b.m")))
        .when_matched()
        .then_delete()
        .when_not_matched()
        .then_insert(("id", "n"), (col("b.id"), 3))
        .when_not_matched_by_source()
        .then_do_nothing();
    let compiled = query.compile::<PostgresDialect>().unwrap();
    assert_eq!(
        compiled.sql,
        r#"MERGE INTO "a" USING "b" ON "a"."id" = "b"."id" WHEN MATCHED AND "b"."n" > $1 THEN UPDATE SET "n" = $2, "m" = "b"."m" WHEN MATCHED THEN DELETE WHEN NOT MATCHED THEN INSERT ("id", "n") VALUES ("b"."id", $3) WHEN NOT MATCHED BY SOURCE THEN DO NOTHING"#
    );
    assert_eq!(compiled.parameters, [1, 2, 3].map(SqlValue::Int));
}

// -------------------- Templates --------------------

#[test]
fn a_template_is_reused_with_new_parameters() {
    let query = ids("customers").where_(col("id").gt(1));
    let template = PostgresDialect::compile_query_template(&query.into()).unwrap();
    assert_eq!(template.parameter_count(), 1);
    let bound = template.bind(vec![SqlValue::Int(2)]).unwrap();
    assert_eq!(bound.sql, template.sql());
    assert_eq!(bound.parameters, [SqlValue::Int(2)]);
    let error = template.bind(Vec::new()).unwrap_err();
    assert_eq!((error.expected, error.actual), (1, 0));

    fn assert_send_sync<T: Send + Sync>() {}
    assert_send_sync::<CompiledQueryTemplate>();
}

// -------------------- Errors --------------------

#[test]
fn names_are_quoted_and_never_dropped() {
    assert_eq!(
        pg(Select::from("s.t").select(("t.*", "s.t.c", col("we\"ird")))),
        r#"SELECT "t".*, "s"."t"."c", "we""ird" FROM "s"."t""#
    );
    assert!(fails::<PostgresDialect>(Select::from("a.b.c").select("id")));
    assert!(fails::<PostgresDialect>(
        Select::from("t").select("a.b.c.d")
    ));
}

// Each of these breaks exactly one rule.
#[test]
fn incomplete_statements_do_not_compile() {
    let none = Vec::<&str>::new;
    let matched = || {
        Merge::into("a")
            .using("b", col("a.i").eq(col("b.i")))
            .when_matched()
    };
    assert!(fails::<PostgresDialect>(Select::from("t")));
    assert!(fails::<PostgresDialect>(Insert::into("a")));
    assert!(fails::<PostgresDialect>(Update::table("a")));
    assert!(fails::<PostgresDialect>(
        Insert::into("t").columns(none()).values(val(1))
    ));
    assert!(fails::<PostgresDialect>(
        Insert::into("t").values(Vec::<i64>::new())
    ));
    assert!(fails::<PostgresDialect>(
        Insert::into("t").columns("t.a").values(val(1))
    ));
    assert!(fails::<PostgresDialect>(
        Insert::into("t").columns(("a", "b")).values(val(1))
    ));
    assert!(fails::<PostgresDialect>(
        Delete::from("t").returning(none())
    ));
    assert!(fails::<PostgresDialect>(
        Select::from("t").select("a").lock_of("t")
    ));
    assert!(fails::<PostgresDialect>(
        Merge::into("a").when_matched().then_delete()
    ));
    assert!(fails::<PostgresDialect>(
        matched().then_update(|update| update)
    ));
    assert!(fails::<PostgresDialect>(
        Merge::into(ids("a")).when_matched().then_delete()
    ));
}

#[test]
fn features_an_engine_lacks_are_errors() {
    let one = || Insert::into("t").columns("a").values(val(1));
    let select = || Select::from("t").select("a");

    assert!(fails::<PostgresDialect>(one().or_ignore()));
    assert!(fails::<PostgresDialect>(one().replace()));
    assert!(fails::<PostgresDialect>(
        one().on_duplicate_key_update("a", 1)
    ));
    assert!(fails::<MysqlDialect>(one().or_replace()));
    assert!(fails::<MysqlDialect>(one().on_conflict("a").do_nothing()));
    assert!(fails::<MysqlDialect>(one().returning("a")));
    assert!(fails::<MysqlDialect>(select().full_join("u", lit(true))));
    assert!(fails::<SqliteDialect>(select().for_update()));
    assert!(fails::<SqliteDialect>(select().distinct_on("a")));
    assert!(fails::<SqliteDialect>(select().cross_join_lateral("u")));
    assert!(fails::<SqliteDialect>(
        select().where_(col("a").ilike("x%"))
    ));
    assert!(fails::<PostgresDialect>(
        select().join(Join::cross_apply("u"))
    ));
    assert!(fails::<PostgresDialect>(
        Update::table("t").set("a", 1).limit(1)
    ));
}

// Known gaps: each asserts what should happen and fails today.
// Run them with `cargo test -- --ignored`.

// -------------------- Dialect Checks --------------------

#[test]
fn rejects_sqlite_delete_using() {
    assert!(fails::<SqliteDialect>(Delete::from("a").using("b")));
}

#[test]
fn rejects_sqlite_explain_analyze() {
    let query = Select::from("t").select("a").explain_analyze();
    assert!(fails::<SqliteDialect>(query));
}

#[test]
fn rejects_fetch_first() {
    let query = || Select::from("t").select("a").fetch_first(1);
    assert!(fails::<SqliteDialect>(query()));
    assert!(fails::<MysqlDialect>(query()));
}

#[test]
fn rejects_offset_without_limit() {
    let query = || Select::from("t").select("a").offset(1);
    assert!(fails::<SqliteDialect>(query()));
    assert!(fails::<MysqlDialect>(query()));
}

#[test]
fn rejects_mysql_default_values() {
    assert!(fails::<MysqlDialect>(Insert::into("t").default_values()));
}

#[test]
fn rejects_mysql_update_from_and_full_table_delete_using() {
    let update = Update::table("a").from("b").set("n", 1);
    assert!(fails::<MysqlDialect>(update));
    assert!(fails::<MysqlDialect>(Delete::from("a").using("b")));
    assert!(!fails::<MysqlDialect>(Delete::from("a").using(("a", "b"))));
    assert!(fails::<PostgresDialect>(
        Delete::from("a").and_from("b").using("c")
    ));
}

#[test]
fn rejects_data_changes_inside_with() {
    let query = || Select::from("t").select("a").with("w", Delete::from("u"));
    assert!(fails::<MysqlDialect>(query()));
    assert!(fails::<SqliteDialect>(query()));
    assert!(!fails::<PostgresDialect>(query()));
}

#[test]
fn rejects_statements_that_contradict_themselves() {
    let select = || Select::from("t").select("a");
    assert!(fails::<PostgresDialect>(select().skip_locked()));
    assert!(fails::<PostgresDialect>(select().limit(1).fetch_first(1)));
    assert!(fails::<PostgresDialect>(select().distinct().for_update()));
    let merge = Merge::into("a")
        .using("b", col("a.id").eq(col("b.id")))
        .when_matched()
        .then_delete()
        .with("w", select())
        .with_recursive();
    assert!(fails::<PostgresDialect>(merge));
}

#[test]
fn rejects_mysql_expressions_it_cannot_run() {
    let select = |expression: Expr| Select::from("t").select(expression.as_("x"));
    assert!(fails::<MysqlDialect>(select(col("a").is_distinct_from(1))));
    assert!(fails::<MysqlDialect>(select(cast(
        col("a"),
        ColumnDataType::Text
    ))));
    assert!(fails::<MysqlDialect>(
        Select::from("t")
            .select("a")
            .order_by(col("a").nulls_last())
    ));
    let ids = Select::from("u").select("id").limit(1);
    assert!(fails::<MysqlDialect>(select(col("a").in_(ids))));
}
