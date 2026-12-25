//! The measurements and the same-work check shared by every benchmark.

use std::hint::black_box;

use criterion::Criterion;
use sea_query::Value;
use uniquery::{
    compiler::{CompiledQuery, PostgresDialect, SqlCompiler},
    node::{OperationNode, SqlValue},
};

// -------------------- Same-work Check --------------------

/// Removes what the two libraries are expected to disagree on: letter case,
/// identifier quotes, parentheses, spacing, and the order of a column's
/// `DEFAULT` and `NOT NULL`, which each library fixes for itself.
fn normalize(sql: &str) -> String {
    let mut words: Vec<String> = sql
        .to_lowercase()
        .replace(['"', '(', ')'], " ")
        .replace(',', " , ")
        .split_whitespace()
        .map(String::from)
        .collect();
    // `default <value> not null` becomes `not null default <value>`.
    for i in 0..words.len().saturating_sub(3) {
        if words[i] == "default" && words[i + 2] == "not" && words[i + 3] == "null" {
            words[i..i + 4].rotate_left(2);
        }
    }
    words.join(" ")
}

fn sea_value(value: &Value) -> SqlValue {
    match value {
        Value::Bool(Some(value)) => SqlValue::Bool(*value),
        Value::Int(Some(value)) => SqlValue::Int((*value).into()),
        Value::BigInt(Some(value)) => SqlValue::Int(*value),
        // SeaQuery binds LIMIT and OFFSET as unsigned.
        Value::BigUnsigned(Some(value)) => SqlValue::Int((*value).try_into().unwrap()),
        Value::String(Some(value)) => SqlValue::Text(value.clone()),
        other => panic!("add a conversion for {other:?}"),
    }
}

fn compile(node: &OperationNode) -> CompiledQuery {
    PostgresDialect::compile_query(node).expect("the benchmarked statement compiles")
}

#[track_caller]
fn assert_same_work(name: &str, ours: &OperationNode, theirs: (String, Vec<Value>)) {
    let ours = compile(ours);
    let (sql, values) = theirs;
    assert_eq!(
        normalize(&ours.sql),
        normalize(&sql),
        "{name}: different SQL"
    );
    let values: Vec<SqlValue> = values.iter().map(sea_value).collect();
    assert_eq!(ours.parameters, values, "{name}: different parameters");
}

// -------------------- Measurements --------------------

/// A statement both libraries can build.
pub fn compare<S>(
    c: &mut Criterion,
    name: &str,
    uniquery: impl Fn() -> OperationNode,
    sea_query: impl Fn() -> S,
    sea_compile: impl Fn(&S) -> (String, Vec<Value>),
) {
    assert_same_work(name, &uniquery(), sea_compile(&sea_query()));

    let mut group = c.benchmark_group(format!("{name}/build"));
    group.bench_function("uniquery", |b| b.iter(|| black_box(uniquery())));
    group.bench_function("sea_query", |b| b.iter(|| black_box(sea_query())));
    group.finish();

    let mut group = c.benchmark_group(format!("{name}/build_and_compile"));
    group.bench_function("uniquery", |b| {
        b.iter(|| black_box(compile(&uniquery())));
    });
    group.bench_function("sea_query", |b| {
        b.iter(|| black_box(sea_compile(&sea_query())));
    });
    group.finish();
}

/// A statement SeaQuery has no builder for.
pub fn uniquery_only(c: &mut Criterion, name: &str, uniquery: impl Fn() -> OperationNode) {
    compile(&uniquery());

    let mut group = c.benchmark_group(format!("{name}/build"));
    group.bench_function("uniquery", |b| b.iter(|| black_box(uniquery())));
    group.finish();

    let mut group = c.benchmark_group(format!("{name}/build_and_compile"));
    group.bench_function("uniquery", |b| {
        b.iter(|| black_box(compile(&uniquery())));
    });
    group.finish();
}
