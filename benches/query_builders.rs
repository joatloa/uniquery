use std::hint::black_box;

use criterion::{Criterion, criterion_group, criterion_main};
use sea_query::{Expr, MysqlQueryBuilder, Query, QueryStatementBuilder, QueryStatementWriter};
use uniquery::{
    builder::{DeleteQueryBuilder, InsertQueryBuilder, SelectQueryBuilder, UpdateQueryBuilder},
    compiler::{MysqlDialect, SqlCompiler},
    node::{OperationNode, Operator},
};

// -------------------- Query Builders --------------------

// ----- Select
fn uniquery_select() -> OperationNode {
    SelectQueryBuilder::from("users")
        .select_many(["id", "name", "age"])
        .where_compare("age", Operator::Gt, 18_i64)
        .into()
}
fn sea_query_select() -> sea_query::SelectStatement {
    Query::select()
        .columns(["id", "name", "age"])
        .from("users")
        .and_where(Expr::col("age").gt(18))
        .to_owned()
}

// ----- Insert
fn uniquery_insert() -> OperationNode {
    InsertQueryBuilder::into("users")
        .columns(["id", "age", "score"])
        .values_row([1_i64, 32_i64, 7_i64])
        .into()
}
fn sea_query_insert() -> sea_query::InsertStatement {
    Query::insert()
        .into_table("users")
        .columns(["id", "age", "score"])
        .values_panic(vec![1_i64.into(), 32_i64.into(), 7_i64.into()])
        .to_owned()
}

// ----- Update
fn uniquery_update() -> OperationNode {
    UpdateQueryBuilder::table("users")
        .set_columns([("age", 33_i64), ("score", 9_i64)])
        .where_compare("id", Operator::Eq, 1_i64)
        .into()
}
fn sea_query_update() -> sea_query::UpdateStatement {
    Query::update()
        .table("users")
        .values([("age", 33_i64.into()), ("score", 9_i64.into())])
        .and_where(Expr::col("id").eq(1))
        .to_owned()
}

// ----- Delete
fn uniquery_delete() -> OperationNode {
    DeleteQueryBuilder::from("users")
        .where_compare("id", Operator::Eq, 1_i64)
        .into()
}
fn sea_query_delete() -> sea_query::DeleteStatement {
    Query::delete()
        .from_table("users")
        .and_where(Expr::col("id").eq(1))
        .to_owned()
}

// -------------------- Benchmark --------------------
fn bench_pair<TS>(
    c: &mut Criterion,
    query_name: &str,
    uniquery_build: impl Fn() -> OperationNode,
    sea_query_build: impl Fn() -> TS,
) where
    TS: QueryStatementBuilder + QueryStatementWriter + 'static,
{
    // ----- Build only
    let mut group = c.benchmark_group(format!("{query_name}/build_only"));

    group.bench_function("uniquery", |b| b.iter(|| black_box(uniquery_build())));
    group.bench_function("sea_query", |b| b.iter(|| black_box(sea_query_build())));

    group.finish();

    // ----- Build and Compile
    let mut group = c.benchmark_group(format!("{query_name}/build_and_compile"));

    group.bench_function("uniquery", |b| {
        b.iter(|| {
            let node = black_box(uniquery_build());
            let mut compiler = MysqlDialect::default();

            black_box(
                compiler
                    .compile_query(&node)
                    .expect("Uniquery compilation failed"),
            )
        })
    });
    group.bench_function("sea_query", |b| {
        b.iter(|| {
            let statement = black_box(sea_query_build());
            black_box(statement.build(MysqlQueryBuilder))
        })
    });

    group.finish();

    // ----- Compile Only
    let uniquery_node = uniquery_build();
    let sea_query_statement = sea_query_build();

    let mut group = c.benchmark_group(format!("{query_name}/compile_only"));

    group.bench_function("uniquery", |b| {
        let mut compiler = MysqlDialect::default();

        b.iter(|| {
            black_box(
                compiler
                    .compile_query(black_box(&uniquery_node))
                    .expect("Uniquery compilation failed"),
            )
        })
    });
    group.bench_function("sea_query", |b| {
        b.iter(|| black_box(sea_query_statement.build(MysqlQueryBuilder)))
    });

    group.finish();
}

fn query_builder_benchmarks(c: &mut Criterion) {
    bench_pair(c, "select", uniquery_select, sea_query_select);
    bench_pair(c, "insert", uniquery_insert, sea_query_insert);
    bench_pair(c, "update", uniquery_update, sea_query_update);
    bench_pair(c, "delete", uniquery_delete, sea_query_delete);
}

criterion_group!(benches, query_builder_benchmarks);
criterion_main!(benches);
