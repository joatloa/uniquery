//! SQL compilation tests for the shared dialect compilers.

mod common;

use common::{col, identifier, table, value};
use uniquery::{
    compiler::{MysqlDialect, PostgresDialect, SqlCompiler, SqliteDialect},
    node::*,
};

fn select_with_parameter() -> OperationNode {
    OperationNode::SelectQueryNode(SelectQueryNode {
        from: Some(FromNode {
            froms: vec![OperationNode::TableNode(table("users"))],
        }),
        selections: Some(vec![SelectionNode {
            selection: SelectionExpressionNode::Column(col("id")),
        }]),
        filter: Some(WhereNode {
            filter: Box::new(OperationNode::BinaryOperationNode(BinaryOperationNode {
                left_operand: Box::new(OperationNode::ColumnNode(col("age"))),
                operator: Box::new(OperationNode::OperatorNode(OperatorNode {
                    operator: Operator::Gt,
                })),
                right_operand: Box::new(OperationNode::ValueNode(value(SqlValue::Int(18)))),
            })),
        }),
        ..SelectQueryNode {
            from: None,
            selections: None,
            distinct_on: None,
            joins: None,
            group_by: None,
            order_by: None,
            filter: None,
            front_modifiers: None,
            end_modifiers: None,
            limit: None,
            offset: None,
            with: None,
            having: None,
            explain: None,
            set_operations: None,
            fetch: None,
            top: None,
        }
    })
}

#[test]
fn sqlite_compiles_query_and_uses_question_mark_parameters() {
    let mut compiler = SqliteDialect::default();
    let compiled = compiler.compile_query(&select_with_parameter()).unwrap();
    assert_eq!(
        compiled.sql,
        "select \"id\" from \"users\" where \"age\" > ?"
    );
    assert_eq!(compiled.parameters, vec![SqlValue::Int(18)]);
}

#[test]
fn mysql_uses_backticks_and_question_mark_parameters() {
    let mut compiler = MysqlDialect::default();
    let compiled = compiler.compile_query(&select_with_parameter()).unwrap();
    assert_eq!(compiled.sql, "select `id` from `users` where `age` > ?");
    assert_eq!(compiled.parameters, vec![SqlValue::Int(18)]);
}

#[test]
fn postgres_uses_numbered_parameters() {
    let mut compiler = PostgresDialect::default();
    let compiled = compiler.compile_query(&select_with_parameter()).unwrap();
    assert_eq!(
        compiled.sql,
        "select \"id\" from \"users\" where \"age\" > $1"
    );
    assert_eq!(compiled.parameters, vec![SqlValue::Int(18)]);
}

#[test]
fn compilation_resets_state_between_queries() {
    let mut compiler = PostgresDialect::default();
    let first = compiler.compile_query(&select_with_parameter()).unwrap();
    let second = compiler
        .compile_query(&OperationNode::IdentifierNode(identifier("plain")))
        .unwrap();
    assert_eq!(first.parameters, vec![SqlValue::Int(18)]);
    assert!(second.parameters.is_empty());
    assert_eq!(second.sql, "\"plain\"");
}

#[test]
fn sqlite_compiles_default_insert_value_as_null() {
    let mut compiler = SqliteDialect::default();
    let compiled = compiler
        .compile_query(&OperationNode::DefaultInsertValueNode(
            DefaultInsertValueNode,
        ))
        .unwrap();
    assert_eq!(compiled.sql, "null");
}

#[test]
fn postgres_numbers_multiple_parameters_in_order() {
    let mut compiler = PostgresDialect::default();
    let root = OperationNode::ValueListNode(ValueListNode {
        values: vec![
            OperationNode::ValueNode(value(SqlValue::Int(1))),
            OperationNode::ValueNode(value(SqlValue::Int(2))),
        ],
    });
    let compiled = compiler.compile_query(&root).unwrap();
    assert_eq!(compiled.sql, "($1, $2)");
    assert_eq!(
        compiled.parameters,
        vec![SqlValue::Int(1), SqlValue::Int(2)]
    );
}

#[test]
fn mysql_escapes_backslashes_and_quotes_in_immediate_strings() {
    let mut compiler = MysqlDialect::default();
    let root = OperationNode::ValueNode(ValueNode {
        value: SqlValue::String("a\\b'c".into()),
        immediate: Some(true),
    });
    let compiled = compiler.compile_query(&root).unwrap();
    assert_eq!(compiled.sql, "'a\\\\b''c'");
}

#[test]
fn compiled_query_template_reuses_sql_with_different_parameters() {
    let mut compiler = PostgresDialect::default();
    let template = compiler
        .compile_query_template(&select_with_parameter())
        .unwrap();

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
    let mut compiler = PostgresDialect::default();
    let template = compiler
        .compile_query_template(&select_with_parameter())
        .unwrap();

    let error = template.bind(vec![]).unwrap_err();
    assert_eq!(error.expected, 1);
    assert_eq!(error.actual, 0);
}

#[test]
fn compiled_query_template_is_send_and_sync() {
    fn assert_send_sync<T: Send + Sync>() {}
    assert_send_sync::<uniquery::compiler::CompiledQueryTemplate>();
}
