//! SQL compilation tests for the shared dialect compilers.

mod common;
use common::test_value;
use uniquery::{
    builder::*,
    compiler::{MysqlDialect, PostgresDialect, SqlCompiler, SqliteDialect},
    node::*,
};

// -------------------- Query Helpers --------------------

fn select_with_parameter() -> OperationNode {
    SelectQueryBuilder::from("users")
        .select("id")
        .where_compare("age", Operator::Gt, 18)
        .into()
}

// -------------------- SQLite --------------------

#[test]
fn sqlite_compiles_query_and_uses_question_mark_parameters() {
    let compiled = SqliteDialect::compile_query(&select_with_parameter()).unwrap();

    assert_eq!(
        compiled.sql,
        "select \"id\" from \"users\" where \"age\" > ?"
    );
    assert_eq!(compiled.parameters, vec![SqlValue::Int(18)]);
}

#[test]
fn sqlite_compiles_default_insert_value_as_null() {
    let compiled = SqliteDialect::compile_query(&OperationNode::DefaultInsertValueNode(
        DefaultInsertValueNode,
    ))
    .unwrap();

    assert_eq!(compiled.sql, "null");
}

// -------------------- MySQL --------------------

#[test]
fn mysql_uses_backticks_and_question_mark_parameters() {
    let compiled = MysqlDialect::compile_query(&select_with_parameter()).unwrap();

    assert_eq!(compiled.sql, "select `id` from `users` where `age` > ?");
    assert_eq!(compiled.parameters, vec![SqlValue::Int(18)]);
}

#[test]
fn mysql_escapes_backslashes_and_quotes_in_immediate_strings() {
    let root = OperationNode::ValueNode(ValueNode {
        value: SqlValue::String("a\\b'c".into()),
        immediate: Some(true),
    });

    let compiled = MysqlDialect::compile_query(&root).unwrap();

    assert_eq!(compiled.sql, "'a\\\\b''c'");
}

// -------------------- PostgreSQL --------------------

#[test]
fn postgres_uses_numbered_parameters() {
    let compiled = PostgresDialect::compile_query(&select_with_parameter()).unwrap();

    assert_eq!(
        compiled.sql,
        "select \"id\" from \"users\" where \"age\" > $1"
    );
    assert_eq!(compiled.parameters, vec![SqlValue::Int(18)]);
}

#[test]
fn postgres_numbers_multiple_parameters_in_order() {
    let root = OperationNode::ValueListNode(ValueListNode {
        values: vec![
            OperationNode::ValueNode(test_value(SqlValue::Int(1))),
            OperationNode::ValueNode(test_value(SqlValue::Int(2))),
        ],
    });

    let compiled = PostgresDialect::compile_query(&root).unwrap();

    assert_eq!(compiled.sql, "($1, $2)");
    assert_eq!(
        compiled.parameters,
        vec![SqlValue::Int(1), SqlValue::Int(2)]
    );
}

// -------------------- Compiled Query Templates --------------------

#[test]
fn compiled_query_template_reuses_sql_with_different_parameters() {
    let template = PostgresDialect::compile_query_template(&select_with_parameter()).unwrap();

    assert_eq!(
        template.sql(),
        "select \"id\" from \"users\" where \"age\" > $1"
    );
    assert_eq!(template.parameter_count(), 1);

    let first = template.bind(vec![SqlValue::Int(18)]).unwrap();
    let second = template.bind(vec![SqlValue::Int(21)]).unwrap();

    assert_eq!(first.sql, second.sql);
    assert_eq!(first.parameters, vec![SqlValue::Int(18)]);
    assert_eq!(second.parameters, vec![SqlValue::Int(21)]);
}

#[test]
fn compiled_query_template_rejects_wrong_parameter_count() {
    let template = PostgresDialect::compile_query_template(&select_with_parameter()).unwrap();

    let error = template.bind(vec![]).unwrap_err();

    assert_eq!(error.expected, 1);
    assert_eq!(error.actual, 0);
}

#[test]
fn compiled_query_template_is_send_and_sync() {
    fn assert_send_sync<T: Send + Sync>() {}

    assert_send_sync::<uniquery::compiler::CompiledQueryTemplate>();
}

#[test]
fn casts_compile_in_insert_and_update_values() {
    let timestamp = || cast(val("2026-01-02 03:04:05"), ColumnDataType::Timestamp);
    let row: [OperationNode; 2] = [val("a").into(), timestamp().into()];
    let insert = InsertQueryBuilder::into("t")
        .columns(["n", "at"])
        .values_row_expressions(row);
    let compiled = PostgresDialect::compile_query(&insert.into()).unwrap();
    assert!(
        compiled.sql.contains("($1, cast($2 as timestamp))"),
        "{}",
        compiled.sql
    );
    assert_eq!(compiled.parameters.len(), 2);

    let update = UpdateQueryBuilder::table("t").set_expression("at", timestamp());
    let compiled = PostgresDialect::compile_query(&update.into()).unwrap();
    assert!(
        compiled.sql.contains("cast($1 as timestamp)"),
        "{}",
        compiled.sql
    );
}
