---
title: Run queries
description: Pass the SQL and its parameters to your database driver.
icon: play
---

Compiling gives you a `CompiledQuery`, with the text in `sql` and the values in `parameters`. What is left is to hand them to a driver.

## With Unidatabase

[Unidatabase](https://joatloa.github.io/unidatabase/) does everything for you, with SQLx or Diesel. Each query gets an `execute` method that chooses the right SQL by itself:

```rust,ignore
let users: Vec<(i64, String)> = Select::from("users")
    .select(("id", "name"))
    .execute(&mut pool)
    .await?;
```

## With SQLx

Turn each `SqlValue` into an argument of SQLx. You write this function once. Here it is for SQLite:

```rust,ignore
use sqlx::{Arguments, error::BoxDynError, sqlite::SqliteArguments};
use uniquery::{Select, col, compiler::SqliteDialect, node::SqlValue};

fn arguments(parameters: &[SqlValue]) -> Result<SqliteArguments<'static>, BoxDynError> {
    let mut arguments = SqliteArguments::default();
    for value in parameters {
        match value {
            SqlValue::Null => arguments.add(None::<String>)?,
            SqlValue::Bool(value) => arguments.add(*value)?,
            SqlValue::Int(value) => arguments.add(*value)?,
            SqlValue::Float(value) => arguments.add(*value)?,
            SqlValue::Text(value) => arguments.add(value.clone())?,
            SqlValue::Bytes(value) => arguments.add(value.clone())?,
            _ => return Err("this value is not supported".into()),
        }
    }
    Ok(arguments)
}

let compiled = Select::from("people")
    .select(("id", "name"))
    .where_(col("age").gt(40))
    .compile::<SqliteDialect>()?;

let rows = sqlx::query_with(&compiled.sql, arguments(&compiled.parameters)?)
    .fetch_all(&mut connection)
    .await?;
```

The full program is in [`examples/sqlx-sqlite`](https://github.com/joatloa/uniquery/tree/main/examples/sqlx-sqlite).

## With another driver

It works the same way: write one function that turns a `SqlValue` into what your driver expects. New kinds of values can be added, so keep a `_` arm.

## Run the same query often

A template is compiled once, and then gets new values each time:

```rust
use uniquery::{Select, col};
use uniquery::compiler::{PostgresDialect, SqlCompiler};
use uniquery::node::SqlValue;

let query = Select::from("people").select("name").where_(col("age").gt(0)).build();
let template = PostgresDialect::compile_query_template(&query).unwrap();

for age in [40, 50] {
    let compiled = template.bind(vec![SqlValue::Int(age)]).unwrap();
    assert_eq!(compiled.sql, r#"SELECT "name" FROM "people" WHERE "age" > $1"#);
}
```

The `0` in the query only holds the place. `bind` fails if you pass the wrong number of values.
