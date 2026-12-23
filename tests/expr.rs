//! The new expression type, used with the existing builders.

use uniquery::{
    builder::{
        Select,
        convert::{IntoValues, null},
        expr::{Expr, col},
    },
    compiler::{CompiledQuery, PostgresDialect, SqlCompiler},
    node::SqlValue,
};

fn compile(condition: Expr) -> CompiledQuery {
    let query = Select::from("t").select("id").where_(condition);
    PostgresDialect::compile_query(&query.build().into()).unwrap()
}

fn sql(condition: Expr) -> String {
    let sql = compile(condition).sql;
    sql.strip_prefix("SELECT \"id\" FROM \"t\" WHERE ")
        .unwrap()
        .to_owned()
}

#[test]
fn strings_bind_unless_wrapped_in_col() {
    assert_eq!(sql(col("a").eq("b")), "\"a\" = $1");
    assert_eq!(sql(col("a").eq(col("b"))), "\"a\" = \"b\"");
}

#[test]
fn or_is_parenthesized_and_ne_is_angle_brackets() {
    let e = col("a").ne(1).and(col("b").eq(2).or(col("c").is_null()));
    assert_eq!(sql(e), "\"a\" <> $1 AND (\"b\" = $2 OR \"c\" IS NULL)");
}

#[test]
fn not_parenthesizes_and() {
    let e = col("a").eq(1).and(col("b").eq(2)).not();
    assert_eq!(sql(e), "NOT (\"a\" = $1 AND \"b\" = $2)");
}

#[test]
fn empty_in_is_false() {
    assert_eq!(sql(col("a").in_(Vec::<i64>::new())), "FALSE");
    assert_eq!(sql(col("a").in_([1, 2])), "\"a\" IN ($1, $2)");
}

#[test]
fn null_none_and_bytes_are_single_parameters() {
    for e in [col("a").eq(null()), col("a").eq(None::<i64>)] {
        assert_eq!(compile(e).parameters, vec![SqlValue::Null]);
    }
    let compiled = compile(col("a").eq(vec![1u8, 2]));
    assert_eq!(compiled.parameters, vec![SqlValue::Bytes(vec![1, 2])]);
}

#[test]
fn lists_accept_mixed_tuples() {
    assert_eq!((1, "a", col("b"), Some(true)).into_values().len(), 4);
}

#[test]
fn empty_select_is_a_compile_error() {
    let query = Select::from("t");
    assert!(PostgresDialect::compile_query(&query.build().into()).is_err());
}

#[test]
fn free_functions_case_and_windows_compose_as_expressions() {
    use uniquery::{avg, builder::OverBuilder, case, count_all};

    let average = avg("score")
        .over(
            OverBuilder::default()
                .partition_by("team")
                .order_by(col("created_at").desc()),
        )
        .as_("team_average");
    let category = case()
        .when(col("age").gte(18))
        .then("adult")
        .else_("minor")
        .end()
        .as_("category");
    let query = Select::from("people")
        .select((count_all().as_("total"), average, category))
        .build();
    let compiled = PostgresDialect::compile_query(&query.into()).unwrap();
    assert!(compiled.sql.contains("count(*) AS \"total\""));
    assert!(
        compiled
            .sql
            .contains("avg(\"score\") OVER (PARTITION BY \"team\" ORDER BY \"created_at\" DESC)")
    );
    assert!(
        compiled
            .sql
            .contains("CASE WHEN \"age\" >= $1 THEN $2 ELSE $3 END AS \"category\"")
    );
}
