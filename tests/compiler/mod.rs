//! Which SQL, parameters or errors come out. SQLite output is also run
//! against an in-memory database; PostgreSQL and MySQL are compared as text.

#[path = "../common/mod.rs"]
mod common;
mod dialect_kind;
mod docs;
mod expr;
mod query;
mod schema;

use rusqlite::{Connection, params_from_iter, types::Value};
use uniquery::node::SqlValue;

/// A SQLite value for a bound parameter.
fn bind(value: &SqlValue) -> Value {
    match value {
        SqlValue::Null => Value::Null,
        SqlValue::Bool(value) => Value::Integer((*value).into()),
        SqlValue::Int(value) => Value::Integer(*value),
        SqlValue::UInt(value) => Value::Integer((*value).try_into().unwrap()),
        SqlValue::Float(value) => Value::Real(*value),
        SqlValue::Text(value) => Value::Text(value.clone()),
        SqlValue::Bytes(value) => Value::Blob(value.clone()),
        #[allow(unreachable_patterns)]
        other => panic!("no SQLite binding in this helper for {other:?}"),
    }
}

/// Runs a statement and returns its rows as text, columns joined with `|`.
fn run(database: &Connection, sql: &str, parameters: &[SqlValue]) -> Vec<String> {
    let mut statement = database
        .prepare(sql)
        .unwrap_or_else(|error| panic!("SQLite rejected `{sql}`: {error}"));
    let width = statement.column_count();
    let rows = statement
        .query_map(params_from_iter(parameters.iter().map(bind)), |row| {
            (0..width)
                .map(|index| {
                    Ok(match row.get::<_, Value>(index)? {
                        Value::Null => "null".to_owned(),
                        Value::Integer(value) => value.to_string(),
                        Value::Real(value) => value.to_string(),
                        Value::Text(value) => value,
                        Value::Blob(value) => format!("{value:?}"),
                    })
                })
                .collect::<rusqlite::Result<Vec<_>>>()
                .map(|columns| columns.join("|"))
        })
        .and_then(|rows| rows.collect());
    rows.unwrap_or_else(|error| panic!("SQLite failed to run `{sql}`: {error}"))
}
