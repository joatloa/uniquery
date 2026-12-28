//! Runtime dialect choice and `From` conversions into `SqlValue`.

use uniquery::{
    Select, col,
    compiler::{DialectKind, MysqlDialect, PostgresDialect, SqlCompiler, SqliteDialect},
    node::{OperationNode, SqlValue},
};

#[test]
fn runtime_dialect_matches_the_static_one() {
    let tree: OperationNode = Select::from("users")
        .select("id")
        .where_(col("age").gte(18))
        .into();

    for (kind, expected) in [
        (DialectKind::Postgres, PostgresDialect::compile_query(&tree)),
        (DialectKind::Mysql, MysqlDialect::compile_query(&tree)),
        (DialectKind::Sqlite, SqliteDialect::compile_query(&tree)),
    ] {
        let actual = kind.compile(&tree).unwrap();
        let expected = expected.unwrap();
        assert_eq!(actual.sql, expected.sql);
        assert_eq!(actual.parameters, expected.parameters);
    }
}

#[test]
fn rust_values_convert_into_sql_values() {
    assert_eq!(SqlValue::from(true), SqlValue::Bool(true));
    assert_eq!(SqlValue::from(7u32), SqlValue::Int(7));
    assert_eq!(SqlValue::from(1.5f32), SqlValue::Float(1.5));
    assert_eq!(SqlValue::from("a"), SqlValue::Text("a".into()));
    assert_eq!(
        SqlValue::from(&String::from("a")),
        SqlValue::Text("a".into())
    );
    assert_eq!(SqlValue::from(&b"a"[..]), SqlValue::Bytes(b"a".to_vec()));
    assert_eq!(SqlValue::from(Some(2i64)), SqlValue::Int(2));
    assert_eq!(SqlValue::from(None::<String>), SqlValue::Null);
}
