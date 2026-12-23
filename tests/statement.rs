//! The new statement builders.

use uniquery::{
    builder::{
        Delete, Insert, Merge, Select, Update,
        convert::null,
        expr::{all, col, val},
    },
    compiler::{CompiledQuery, PostgresDialect, SqlCompiler},
    node::{OperationNode, SqlValue},
};

fn compile(query: impl Into<OperationNode>) -> CompiledQuery {
    PostgresDialect::compile_query(&query.into()).unwrap()
}

fn sql(query: impl Into<OperationNode>) -> String {
    compile(query).sql
}

fn fails(query: impl Into<OperationNode>) -> bool {
    PostgresDialect::compile_query(&query.into()).is_err()
}

#[test]
fn select_clauses_compile_in_order() {
    let query = Select::from("t")
        .select(("a", col("b").as_("c")))
        .distinct()
        .distinct()
        .left_join("u", col("t.id").eq(col("u.id")))
        .where_(col("a").gt(1))
        .where_(col("a").lt(5))
        .group_by("a")
        .having(col("a").ne(3))
        .order_by(col("a").desc())
        .limit(10)
        .offset(2)
        .for_update()
        .skip_locked();
    assert_eq!(
        sql(query),
        "SELECT DISTINCT \"a\", \"b\" AS \"c\" FROM \"t\" \
         LEFT JOIN \"u\" ON \"t\".\"id\" = \"u\".\"id\" WHERE \"a\" > $1 AND \"a\" < $2 \
         GROUP BY \"a\" HAVING \"a\" <> $3 ORDER BY \"a\" DESC LIMIT $4 OFFSET $5 \
         FOR UPDATE SKIP LOCKED"
    );
}

#[test]
fn subqueries_are_parenthesized() {
    let inner = || Select::from("u").select("id");
    assert_eq!(
        sql(Select::from("t")
            .select(all())
            .where_(col("id").in_(inner()))),
        "SELECT * FROM \"t\" WHERE \"id\" IN (SELECT \"id\" FROM \"u\")"
    );
    assert_eq!(
        sql(Select::from(inner().as_("s")).select("s.id")),
        "SELECT \"s\".\"id\" FROM (SELECT \"id\" FROM \"u\") AS \"s\""
    );
}

#[test]
fn cte_and_union() {
    let query = Select::from("c")
        .select("id")
        .with(("c", ["id"]), Select::from("u").select("id").materialized())
        .union_all(Select::from("v").select("id"));
    assert_eq!(
        sql(query),
        "WITH \"c\"(\"id\") AS MATERIALIZED (SELECT \"id\" FROM \"u\") \
         SELECT \"id\" FROM \"c\" UNION ALL SELECT \"id\" FROM \"v\""
    );
}

#[test]
fn insert_rows_and_parameters() {
    let compiled = compile(
        Insert::into("t")
            .columns(("a", "b"))
            .values((1, null()))
            .values((2, val("x")))
            .returning("a"),
    );
    assert_eq!(
        compiled.sql,
        "INSERT INTO \"t\" (\"a\", \"b\") VALUES ($1, $2), ($3, $4) RETURNING \"a\""
    );
    assert_eq!(compiled.parameters[1], SqlValue::Null);
}

#[test]
fn insert_from_select_and_conflict() {
    let query = Insert::into("t")
        .columns("a")
        .from_select(Select::from("u").select("a"))
        .on_conflict("a")
        .do_update(|u| u.set("a", col("excluded.a")).where_(col("t.a").ne(1)));
    assert_eq!(
        sql(query),
        "INSERT INTO \"t\" (\"a\") SELECT \"a\" FROM \"u\" ON CONFLICT (\"a\") \
         DO UPDATE SET \"a\" = \"excluded\".\"a\" WHERE \"t\".\"a\" <> $1"
    );
}

#[test]
fn update_from_and_delete_using() {
    let update = Update::table("person")
        .from("pet")
        .set("first_name", col("pet.name"))
        .where_(col("pet.owner_id").eq(col("person.id")));
    assert_eq!(
        sql(update),
        "UPDATE \"person\" SET \"first_name\" = \"pet\".\"name\" FROM \"pet\" \
         WHERE \"pet\".\"owner_id\" = \"person\".\"id\""
    );
    let delete = Delete::from("a")
        .using("b")
        .where_(col("a.id").eq(col("b.id")));
    assert_eq!(
        sql(delete),
        "DELETE FROM \"a\" USING \"b\" WHERE \"a\".\"id\" = \"b\".\"id\""
    );
}

#[test]
fn merge_branches_bind_values_in_order() {
    let compiled = compile(
        Merge::into("a")
            .using("b", col("a.id").eq(col("b.id")))
            .when_matched()
            .and(col("b.n").gt(1))
            .then_update(|u| u.set("n", 2).set("m", col("b.m")))
            .when_matched()
            .then_delete()
            .when_not_matched()
            .then_insert(("id", "n"), (col("b.id"), 3)),
    );
    assert_eq!(
        compiled.sql,
        "MERGE INTO \"a\" USING \"b\" ON \"a\".\"id\" = \"b\".\"id\" \
         WHEN MATCHED AND \"b\".\"n\" > $1 THEN UPDATE SET \"n\" = $2, \"m\" = \"b\".\"m\" \
         WHEN MATCHED THEN DELETE \
         WHEN NOT MATCHED THEN INSERT (\"id\", \"n\") VALUES (\"b\".\"id\", $3)"
    );
    assert_eq!(compiled.parameters.len(), 3);
}

#[test]
fn explain_analyze() {
    assert_eq!(
        sql(Select::from("t").select("a").explain_analyze()),
        "EXPLAIN (ANALYZE) SELECT \"a\" FROM \"t\""
    );
}

#[test]
fn empty_and_invalid_lists_fail_to_compile() {
    let none = Vec::<&str>::new;
    assert!(fails(Select::from("t")));
    assert!(fails(Insert::into("t").columns(none()).values(1)));
    assert!(fails(Insert::into("t").values(Vec::<i64>::new())));
    assert!(fails(Delete::from("t").returning(none())));
    assert!(fails(Insert::into("t").columns("t.a").values(1)));
}
