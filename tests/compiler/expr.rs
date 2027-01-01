//! The SQL, parameters and errors that expressions compile to.

use rusqlite::Connection;
use uniquery::{
    builder::*,
    compiler::{MysqlDialect, PostgresDialect, SqliteDialect},
    node::{ColumnDataType, FrameBound, SqlValue},
};

use crate::run;

// -------------------- Helpers --------------------

fn database() -> Connection {
    let database = Connection::open_in_memory().unwrap();
    database
        .execute_batch(
            r#"
            CREATE TABLE items (
                id INTEGER PRIMARY KEY, name TEXT, price INTEGER, qty INTEGER,
                tag TEXT, data TEXT
            );
            INSERT INTO items VALUES
                (1, 'apple', 3, 50, 'new', '{"color":"red","sizes":[1,2]}'),
                (2, 'pear', 4, 10, NULL, '{"color":"green","sizes":[3]}'),
                (3, 'plum', 9, 0, 'old', '{"color":"blue","sizes":[]}');
            "#,
        )
        .unwrap();
    database
}

/// Compiles for SQLite, runs the query and returns its rows.
fn rows(query: &Select) -> Vec<String> {
    let compiled = query.compile::<SqliteDialect>().unwrap();
    run(&database(), &compiled.sql, &compiled.parameters)
}

// -------------------- Operators and Conditions --------------------

#[test]
fn a_search_condition_in_every_dialect() {
    // ----- Setup
    let condition = col("price")
        .mul(col("qty"))
        .gte(40)
        .and(col("name").like("p%").or(col("tag").eq("new")))
        .and(col("tag").eq("old").not().or(col("tag").is_null()));
    let query = Select::from("items").select("name").where_(condition);

    // ----- Verify
    let postgres = query.compile::<PostgresDialect>().unwrap();
    assert_eq!(
        postgres.sql,
        r#"SELECT "name" FROM "items" WHERE "price" * "qty" >= $1 AND ("name" LIKE $2 OR "tag" = $3) AND (NOT "tag" = $4 OR "tag" IS NULL)"#
    );
    assert_eq!(
        postgres.parameters,
        [
            SqlValue::Int(40),
            SqlValue::Text("p%".into()),
            SqlValue::Text("new".into()),
            SqlValue::Text("old".into()),
        ]
    );
    assert_eq!(
        query.compile::<MysqlDialect>().unwrap().sql,
        "SELECT `name` FROM `items` WHERE `price` * `qty` >= ? AND (`name` LIKE ? OR `tag` = ?) AND (NOT `tag` = ? OR `tag` IS NULL)"
    );
    assert_eq!(rows(&query), ["apple", "pear"]);
}

#[test]
fn arithmetic_keeps_the_shape_of_the_tree() {
    let query = Select::new().select((
        lit(10).sub(lit(4).sub(lit(3))).as_("right_nested"),
        lit(10).sub(lit(4)).sub(lit(3)).as_("left_nested"),
        lit(2).add(lit(3)).mul(lit(4)).as_("grouped"),
        neg(lit(-5)).as_("double_negative"),
    ));
    assert_eq!(
        query.compile::<PostgresDialect>().unwrap().sql,
        r#"SELECT 10 - (4 - 3) AS "right_nested", 10 - 4 - 3 AS "left_nested", (2 + 3) * 4 AS "grouped", -(-5) AS "double_negative""#
    );
    assert_eq!(rows(&query), ["9|3|20|5"]);
}

#[test]
fn ranges_lists_tuples_and_subqueries() {
    // ----- Setup
    let expensive = Select::from("items")
        .select("id")
        .where_(col("price").gt(5));
    let query = Select::from("items")
        .select("id")
        .where_(
            col("price")
                .between(1, 5)
                .or(col("id").in_(expensive.clone())),
        )
        .where_(col("id").not_in([99, 100]))
        .where_(tuple((col("id"), col("name"))).ne(tuple((2, "pear"))))
        .where_(exists(expensive))
        .order_by("id");

    // ----- Verify
    assert_eq!(
        query.compile::<PostgresDialect>().unwrap().sql,
        r#"SELECT "id" FROM "items" WHERE ("price" BETWEEN $1 AND $2 OR "id" IN (SELECT "id" FROM "items" WHERE "price" > $3)) AND "id" NOT IN ($4, $5) AND ("id", "name") <> ($6, $7) AND EXISTS (SELECT "id" FROM "items" WHERE "price" > $8) ORDER BY "id""#
    );
    assert_eq!(rows(&query), ["1", "3"]);

    // ----- Empty list
    let nothing = Select::from("items")
        .select("id")
        .where_(col("id").in_(Vec::<i64>::new()));
    assert!(rows(&nothing).is_empty());
}

// -------------------- CASE, CAST and Raw SQL --------------------

#[test]
fn case_cast_raw_sql_and_null() {
    let query = Select::from("items")
        .select((
            case()
                .when(col("qty").eq(0))
                .then("sold out")
                .when(col("qty").lt(20))
                .then("low")
                .else_("ok")
                .end()
                .as_("stock"),
            case_of(col("name"))
                .when(val("plum"))
                .then(1)
                .end()
                .as_("is_plum"),
            cast(col("price"), ColumnDataType::Text)
                .concat("$")
                .as_("label"),
            sql("coalesce({}, {})", (col("tag"), "none")).as_("tag"),
            val(null()).as_("nothing"),
        ))
        .order_by("id");
    assert_eq!(
        rows(&query),
        [
            "ok|null|3$|new|null",
            "low|null|4$|none|null",
            "sold out|1|9$|old|null",
        ]
    );
}

#[test]
fn concat_joins_text_on_every_dialect() {
    let query = Select::from("users").select(
        col("first")
            .concat(" ")
            .concat(col("last"))
            .concat(Select::from("titles").select("name"))
            .as_("name"),
    );

    let sql = query.compile::<PostgresDialect>().unwrap().sql;
    assert_eq!(
        sql,
        r#"SELECT (("first" || $1) || "last") || (SELECT "name" FROM "titles") AS "name" FROM "users""#
    );

    // `||` means `OR` there.
    let compiled = query.compile::<MysqlDialect>().unwrap();
    assert_eq!(
        compiled.sql,
        "SELECT concat(concat(concat(`first`, ?), `last`), (SELECT `name` FROM `titles`)) AS `name` FROM `users`"
    );
    assert_eq!(compiled.parameters, [SqlValue::Text(" ".to_owned())]);
}

// -------------------- Aggregates and Windows --------------------

#[test]
fn aggregates_and_window_functions() {
    // ----- Aggregates
    let totals = Select::from("items").select((
        count_all().as_("rows"),
        count(col("tag")).distinct().as_("tags"),
        sum(col("qty")).filter(col("price").lt(9)).as_("cheap_qty"),
        agg("group_concat", col("name"))
            .filter(col("qty").gt(0))
            .as_("names"),
    ));
    assert_eq!(rows(&totals), ["3|2|60|apple,pear"]);

    // ----- Window functions
    let windows = Select::from("items")
        .select((
            row_number()
                .over(window().order_by(col("price").desc()))
                .as_("rank"),
            sum("qty")
                .over(
                    window()
                        .order_by("id")
                        .rows(FrameBound::Preceding(1), FrameBound::CurrentRow),
                )
                .as_("recent"),
            function("lag", "name")
                .over(window().order_by("id"))
                .as_("previous"),
        ))
        .order_by("id");
    assert_eq!(
        windows.compile::<PostgresDialect>().unwrap().sql,
        r#"SELECT row_number() OVER(ORDER BY "price" DESC) AS "rank", sum("qty") OVER(ORDER BY "id" ROWS BETWEEN 1 PRECEDING AND CURRENT ROW) AS "recent", lag("name") OVER(ORDER BY "id") AS "previous" FROM "items" ORDER BY "id""#
    );
    assert_eq!(rows(&windows), ["3|50|null", "2|60|apple", "1|10|pear"]);
}

// -------------------- JSON --------------------

#[test]
fn json_access() {
    let query = Select::from("items")
        .select((
            col("data").json_get_text().key("color").as_("color"),
            col("data")
                .json_extract_text()
                .key("sizes")
                .at(0)
                .as_("first"),
        ))
        .order_by("id");
    assert_eq!(rows(&query), ["red|1", "green|3", "blue|null"]);
    assert_eq!(
        query.compile::<MysqlDialect>().unwrap().sql,
        r#"SELECT `data`->>'color' AS `color`, `data`->>'$."sizes"[0]' AS `first` FROM `items` ORDER BY `id`"#
    );
}

// -------------------- Safety and Errors --------------------

#[test]
fn hostile_text_stays_data() {
    let hostile = "x'); DROP TABLE items; --";
    let query = Select::new().select((val(hostile).as_("bound"), lit(hostile).as_("inline")));
    assert_eq!(rows(&query), [format!("{hostile}|{hostile}")]);
}

// Each of these breaks exactly one rule.
#[test]
fn misuse_does_not_compile() {
    let rejected = |expression: Expr| {
        let query = Select::new().select(expression.as_("x"));
        query.compile::<PostgresDialect>().is_err()
    };
    assert!(rejected(col("a").over(window())), "a window on a column");
    assert!(rejected(sql("{} + {}", val(1))), "a missing argument");
    assert!(
        rejected(lit(1).json_get().key("a").into()),
        "JSON from a literal"
    );
    assert!(rejected(cast(
        col("a"),
        ColumnDataType::Custom("int;".into())
    )));
}

#[cfg(all(
    feature = "uuid",
    feature = "chrono",
    feature = "decimal",
    feature = "json"
))]
// -------------------- Optional Value Types --------------------
#[test]
fn optional_value_types_are_bound_as_parameters() {
    let id = uuid::Uuid::nil();
    let day = chrono::NaiveDate::from_ymd_opt(2026, 1, 2).unwrap();
    let amount = rust_decimal::Decimal::new(125, 2);
    let document = serde_json::json!({ "a": 1 });
    let compiled = Select::from("t")
        .select("id")
        .where_(col("id").eq(id))
        .where_(col("day").eq(day))
        .where_(col("amount").eq(amount))
        .where_(col("document").eq(document.clone()))
        .compile::<PostgresDialect>()
        .unwrap();
    assert_eq!(
        compiled.sql,
        r#"SELECT "id" FROM "t" WHERE "id" = $1 AND "day" = $2 AND "amount" = $3 AND "document" = $4"#
    );
    assert_eq!(
        compiled.parameters,
        [
            SqlValue::Uuid(id),
            SqlValue::Date(day),
            SqlValue::Decimal(amount),
            SqlValue::Json(document),
        ]
    );
}

// -------------------- Remaining Operators and Functions --------------------

#[test]
fn every_remaining_operator() {
    // ----- Arithmetic, comparisons and NULL
    let query = Select::new().select((
        lit(7).div(lit(2)),
        lit(7).rem(lit(2)),
        lit(2).lte(lit(2)),
        lit(5).not_between(1, 4),
        lit("pear").not_like("p%"),
        lit(1).is_distinct_from(null()),
        lit(1).is_not_distinct_from(lit(1)),
        lit(3).op(uniquery::node::Operator::BitAnd, lit(1)),
        not_exists(Select::from("items").select("id").where_(col("qty").gt(99))),
    ));
    assert_eq!(rows(&query), ["3|1|1|1|0|1|1|1|1"]);

    // ----- NULL ordering
    let sorted = Select::from("items")
        .select("id")
        .order_by((col("tag").nulls_first(), col("id").asc()));
    assert_eq!(rows(&sorted), ["2", "1", "3"]);

    // ----- Negated ILIKE
    let ilike = Select::from("t")
        .select("a")
        .where_(col("a").not_ilike("x%"));
    assert_eq!(
        ilike.compile::<PostgresDialect>().unwrap().sql,
        r#"SELECT "a" FROM "t" WHERE "a" NOT ILIKE $1"#
    );
}

#[test]
fn every_remaining_function_and_frame() {
    // ----- Aggregates
    let totals = Select::from("items").select((max("price"), min("price"), avg("qty")));
    assert_eq!(rows(&totals), ["9|3|20"]);

    // ----- Window frames
    let ranked = Select::from("items")
        .select((
            rank().over(window().order_by("tag")),
            dense_rank().over(window().order_by("tag")),
            sum("qty").over(
                window()
                    .order_by("id")
                    .range(FrameBound::UnboundedPreceding, FrameBound::CurrentRow),
            ),
            sum("qty").over(
                window()
                    .order_by("id")
                    .groups(FrameBound::CurrentRow, FrameBound::UnboundedFollowing),
            ),
        ))
        .order_by("id");
    assert_eq!(rows(&ranked), ["2|2|50|60", "1|1|60|10", "3|3|60|0"]);

    // ----- PostgreSQL functions
    let postgres = Select::from("t").select((json_agg("a"), to_json("a"), any("b")));
    assert_eq!(
        postgres.compile::<PostgresDialect>().unwrap().sql,
        r#"SELECT json_agg("a"), to_json("a"), any("b") FROM "t""#
    );
}
