# SQLx + SQLite example

This example uses the `SqliteDialect` compiler provided by the `uniquery` library
and executes its compiled SQL against an in-memory SQLite connection. The
example constructs INSERT and SELECT queries with the public query builders.

```sh
cargo run --manifest-path examples/sqlx-sqlite/Cargo.toml
```

The connection is deliberately a single `SqliteConnection`: each independent
SQLite `:memory:` connection gets a separate database.

## SQLite dialect behavior

- Bound parameters use `?` placeholders and are returned in
  `CompiledQuery::parameters`.
- Identifiers use double quotes, with embedded quotes escaped.
- `DefaultInsertValueNode` compiles to `null` for SQLite.
- SQLite `INSERT OR ...` actions use the SQLite-specific `or ` prefix.

The compiler implementation lives in `uniquery::compiler`; the example contains
no private SQL visitor or duplicate compiler implementation.
