# Uniquery

A query builder and compiler for Rust.

Uniquery provides a fluent API for constructing SQL queries, an inspectable operation-node representation, and a compiler that generates SQL and parameter values for SQLite, MySQL, and PostgreSQL.

It focuses on query construction and compilation. Database connections and execution are handled by your database driver.

## Contents

- [Why Uniquery?](#why-uniquery)
- [Features](#features)
- [Architecture](#architecture)
- [Installation](#installation)
- [Quick start](#quick-start)
- [Query examples](#query-examples)
- [Performance and benchmarks](#performance-and-benchmarks)
- [Examples and documentation](#examples-and-documentation)
- [License](#license)

## Why Uniquery?

Uniquery separates query construction from SQL generation.

Queries are represented as structured operation nodes rather than SQL strings. This makes them inspectable and transformable before compilation, while allowing the same query representation to be compiled for different SQL dialects.

Uniquery is neither an ORM nor a database client. It can be integrated with any driver that accepts the generated SQL and parameters.

## Features

- Fluent builders for SELECT, INSERT, UPDATE, DELETE, and MERGE.
- Shared operation-node representation for queries and expressions.
- Parameterized SQL generation.
- SQLite, MySQL, and PostgreSQL dialects.
- Reusable compiled query templates.
- Public visitor and transformer APIs.
- No database-driver dependency.

## Architecture

Uniquery follows a simple pipeline:

1. **Builders** construct queries through a fluent API.
2. **Operation nodes** represent query structure independently of SQL syntax.
3. **Visitors and transformers** allow nodes to be inspected and modified.
4. **Compilers** generate dialect-specific SQL and ordered parameter values.

This keeps query construction independent of database-specific SQL formatting.

## Quick start

Build a SELECT query and compile it for PostgreSQL:

```rust
use uniquery::{
    builder::SelectQueryBuilder,
    compiler::{PostgresDialect, SqlCompiler},
    node::{OperationNode, Operator},
};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let query: OperationNode = SelectQueryBuilder::from("users")
        .select_many(["id", "email"])
        .where_compare("active", Operator::Eq, true)
        .into();

    let mut compiler = PostgresDialect::default();
    let compiled = compiler.compile_query(&query)?;

    println!("{}", compiled.sql);
    println!("{:?}", compiled.parameters);

    Ok(())
}
```

The compiler generates SQL with numbered placeholders and returns the parameter values separately.

## Query examples

### SELECT

```rust
let query = SelectQueryBuilder::from("users")
    .select_many(["id", "name"])
    .where_compare("active", Operator::Eq, true)
    .order_by(OrderByItemBuilder::new("id").desc())
    .limit(20);
```

### INSERT

```rust
let query = InsertQueryBuilder::into("users")
    .columns(["email", "name"])
    .values_rows([
        [val("ada@example.com"), val("Ada")],
        [val("linus@example.com"), val("Linus")],
    ]);
```

### UPDATE and DELETE

```rust
let update = UpdateQueryBuilder::table("users")
    .set(("active", false))
    .where_compare("id", Operator::Eq, 42);

let delete = DeleteQueryBuilder::from("sessions")
    .where_compare("expired", Operator::Eq, true);
```

For the complete API, including joins, CTEs, MERGE statements, expressions, and schema operations, see the API documentation.

## Performance and benchmarks

Uniquery is benchmarked against SeaQuery using Criterion. The benchmarks compare query construction and SQL generation for SELECT, INSERT, UPDATE, and DELETE statements using the MySQL dialect.

| Query | Build only | Build + compile | Compile only |
|---|---:|---:|---:|
| SELECT | 20.9% faster | 6.4% slower | 2.1% slower |
| INSERT | 26.0% faster | 8.1% faster | 20.7% faster |
| UPDATE | 11.0% faster | 6.5% slower | 6.0% faster |
| DELETE | 17.2% faster | 7.0% slower | 4.2% faster |

Percentages show Uniquery's relative performance compared with SeaQuery; positive values indicate Uniquery is faster.

These benchmarks measure query construction and SQL generation only, not database execution. Results depend on the machine and benchmark environment.

Run the benchmarks with:

```bash
cargo bench --bench query_builders
```

## Examples and documentation

The repository includes a SQLx + SQLite example:

```bash
cargo run --manifest-path examples/sqlx-sqlite/Cargo.toml
```

See the API documentation for the complete builder, node, visitor, transformer, and compiler APIs.

## License

Uniquery is licensed under the MIT License. See [LICENSE](LICENSE).
