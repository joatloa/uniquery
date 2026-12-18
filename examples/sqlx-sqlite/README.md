# SQLx + SQLite example

This example compiles Authr (`uniquery`) AST query nodes to SQLite SQL and runs
those statements against a single in-memory SQLite connection. The runnable
example constructs its INSERT and SELECT with `InsertQueryBuilder` and
`SelectQueryBuilder`; it only creates the leaf expression/value nodes directly,
since `uniquery` builders accept AST nodes rather than parsing SQL strings.

```sh
cargo run --manifest-path examples/sqlx-sqlite/Cargo.toml
```

The connection is deliberately a single `SqliteConnection`: each independent
SQLite `:memory:` connection gets a separate database.

## SQLite-specific behavior

- Bound parameters use `?` placeholders and are returned separately in
  `CompiledQuery::parameters`.
- Identifiers use double quotes; embedded quotes are doubled.
- `DefaultInsertValueNode` becomes `null` because SQLite does not accept the
  `default` keyword in an individual `VALUES` slot.
- SQLite `INSERT OR ...` actions are emitted by the insert root renderer.

The sample demonstrates SELECT, INSERT, UPDATE, and DELETE root compilation;
its runnable `main` exercises INSERT and SELECT. This is an example compiler,
not a complete SQLite dialect implementation: dialect-specific constructs
that are not implemented return `CompileError::Unsupported` rather than
silently producing SQL. The AST remains compiler- and database-agnostic.
