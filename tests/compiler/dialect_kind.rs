//! Runtime dialect choice and `From` conversions into `SqlValue`.

use uniquery::{
    Column, CreateSchema, CreateTable, DropTable, Delete, Insert, Merge, Select, Update, col,
    compiler::{DialectKind, MysqlDialect, PostgresDialect, SqlCompiler, SqliteDialect},
    node::{ColumnDataType, OperationNode, PrimitiveValueListNode, SqlValue},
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
    assert_eq!(SqlValue::from(7u8), SqlValue::Int(7));
    assert_eq!(SqlValue::from(u64::MAX), SqlValue::UInt(u64::MAX));
    assert_eq!(SqlValue::from(7usize), SqlValue::UInt(7));
}

#[test]
fn unsigned_values_are_bound_and_inlined_without_truncation() {
    let query = Select::from("t").where_(col("n").in_([u64::MAX, 1]));
    let compiled = query.compile::<SqliteDialect>().unwrap();
    assert_eq!(
        compiled.parameters,
        [SqlValue::UInt(u64::MAX), SqlValue::UInt(1)]
    );

    let table =
        CreateTable::new("t").column(Column::new("n", ColumnDataType::BigInt).default(u64::MAX));
    let sql = table.compile::<MysqlDialect>().unwrap().sql;
    assert!(sql.contains("DEFAULT 18446744073709551615"), "{sql}");
}

#[test]
fn builders_compile_with_a_runtime_dialect() {
    let query = Select::from("users").select("id");
    let schema = DropTable::new("users");
    for kind in [
        DialectKind::Postgres,
        DialectKind::Mysql,
        DialectKind::Sqlite,
    ] {
        assert_eq!(
            query.compile_with(kind).unwrap(),
            kind.compile(&query.clone().build()).unwrap()
        );
        assert_eq!(
            schema.compile_with(kind).unwrap(),
            kind.compile(&schema.clone().build()).unwrap()
        );
    }
}

// -------------------- Owned Compilation --------------------

#[test]
fn owned_compilation_matches_the_borrowing_one() {
    for tree in crate::common::corpus() {
        for kind in [
            DialectKind::Postgres,
            DialectKind::Mysql,
            DialectKind::Sqlite,
        ] {
            assert_eq!(
                kind.compile_owned(tree.clone()),
                kind.compile(&tree),
                "{tree:?}"
            );
        }
    }
}

/// `WITH` is rendered first but is a late field, and `LIMIT` the reverse.
#[test]
fn moved_values_keep_placeholder_order() {
    let query = Select::from("t")
        .with("w", Select::from("u").where_(col("a").eq("with")))
        .where_(col("b").in_(["in 1", "in 2"]))
        .having(col("c").eq("having"))
        .order_by(col("d").eq("order"))
        .limit(5)
        .offset(6);
    let compiled = DialectKind::Postgres.compile_owned(query).unwrap();
    let mut expected: Vec<SqlValue> = ["with", "in 1", "in 2", "having", "order"]
        .map(SqlValue::from)
        .into();
    expected.extend([SqlValue::Int(5), SqlValue::Int(6)]);
    assert_eq!(compiled.parameters, expected);

    let list = PrimitiveValueListNode {
        values: vec!["a".into(), "b".into()],
    };
    let compiled = DialectKind::Sqlite.compile_owned(list).unwrap();
    assert_eq!(compiled.parameters, ["a", "b"].map(SqlValue::from));
}

// -------------------- Unsupported Clauses --------------------

#[test]
fn unsupported_clauses_are_rejected_by_name() {
    use DialectKind::{Mysql, Postgres, Sqlite};

    let insert = || Insert::into("t").columns("a").values(1);
    let merge = Merge::into("a")
        .using("b", col("a.id").eq(col("b.id")))
        .when_matched()
        .then_delete();
    let nested = Select::from(
        Select::from("t")
            .full_join("u", col("t.a").eq(col("u.a")))
            .as_("n"),
    );
    let cases: [(OperationNode, &str, &[DialectKind]); 9] = [
        (insert().returning("a").into(), "RETURNING", &[Mysql]),
        (
            Update::table("t").set("a", 1).returning("a").into(),
            "RETURNING",
            &[Mysql],
        ),
        (
            Delete::from("t").returning("a").into(),
            "RETURNING",
            &[Mysql],
        ),
        (
            insert().on_conflict("a").do_nothing().into(),
            "ON CONFLICT",
            &[Mysql],
        ),
        (
            insert().on_duplicate_key_update("a", 2).into(),
            "ON DUPLICATE KEY",
            &[Postgres, Sqlite],
        ),
        (
            Select::from("t").distinct_on("a").into(),
            "DISTINCT ON",
            &[Mysql, Sqlite],
        ),
        (merge.into(), "MERGE", &[Mysql, Sqlite]),
        (nested.into(), "FULL JOIN", &[Mysql]),
        (CreateSchema::new("s").into(), "CREATE SCHEMA", &[Sqlite]),
    ];

    for (tree, clause, rejected) in cases {
        for (kind, name) in [
            (Postgres, "PostgreSQL"),
            (Mysql, "MySQL"),
            (Sqlite, "SQLite"),
        ] {
            let unchecked = kind.compile_unchecked(&tree).unwrap();
            for compiled in [kind.compile(&tree), kind.compile_owned(tree.clone())] {
                if rejected.contains(&kind) {
                    assert_eq!(
                        compiled.unwrap_err().to_string(),
                        format!("{clause} is not supported by {name}")
                    );
                } else {
                    assert_eq!(compiled.unwrap(), unchecked);
                }
            }
        }
    }
}
