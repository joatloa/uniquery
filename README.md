# Uniquery

**Build SQL in Rust, and get the right SQL for PostgreSQL, MySQL or SQLite.**

**[Read the documentation](https://joatloa.github.io/uniquery/)**

## Features

- **Queries:** select, insert, update, delete and merge, with joins, subqueries, upserts, window functions and JSON.
- **Schema:** create and change tables, indexes, views and types.
- **Three dialects:** the same query compiles for each database. A clause that one does not have is an error before anything is sent.
- **Safe values:** every value is passed as a parameter, apart from the SQL.
- **Any driver:** Uniquery only writes SQL. Run it with SQLx, `rusqlite`, [Unidatabase](https://github.com/joatloa/unidatabase) or another driver.
- **Queries as data:** inspect and change a finished query with visitors and transformers.
- **Optional types:** `chrono`, `uuid`, `decimal` and `json`.

## Example

```toml
[dependencies]
uniquery = "0.3"
```

```rust
use uniquery::{Select, col, compiler::PostgresDialect};

let query = Select::from("users")
    .select(("id", "email"))
    .where_(col("active").eq(true))
    .limit(20);
let compiled = query.compile::<PostgresDialect>().unwrap();

assert_eq!(
    compiled.sql,
    r#"SELECT "id", "email" FROM "users" WHERE "active" = $1 LIMIT $2"#,
);
assert_eq!(compiled.parameters, [true.into(), 20.into()]);
```

Rust 1.100 or newer is required.

## License

[MIT](LICENSE)
