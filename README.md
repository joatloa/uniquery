# Uniquery

A type-safe SQL query builder and compiler for Rust.

Uniquery constructs SQL queries as inspectable operation nodes and compiles them to parameterized SQL for SQLite, MySQL, and PostgreSQL. Database connections and execution are handled by your database driver.

## Table of contents

- [Features](#features)
- [Installation](#installation)
- [Quick start](#quick-start)
- [Query examples](#query-examples)
  - [SELECT](#select)
  - [INSERT](#insert)
  - [UPDATE and DELETE](#update-and-delete)
  - [Schema management](#schema-management)
  - [Joins, windows and compiling](#joins-windows-and-compiling)
  - [Changing tables](#changing-tables)
  - [Dialect differences](#dialect-differences)
  - [Values versus column references](#values-versus-column-references)
- [Performance and benchmarks](#performance-and-benchmarks)
  - [Results](#results)
- [License](#license)

## Features

- Fluent query and schema-management builders, including `CreateTable`, `AlterTable`, and `DropTable`.
- A shared `Expr` type for values, references, comparisons, functions, and nested expressions.
- Joins, upserts, merges, window functions, JSON access, and full table definitions.
- Compile-time safety checks instead of silently dropping unsafe or unrepresentable query parts.
- Typed conversions for columns, values, and lists, including mixed-type tuples.
- Parameterized SQL generation for SQLite, MySQL, and PostgreSQL.
- Reusable compiled query templates.
- Public operation-node visitor and transformer APIs.
- Optional `chrono`, `uuid`, `decimal`, and `json` value support.
- No database-driver dependency.

## Installation

```toml
[dependencies]
uniquery = "0.3.0"
```

Optional value integrations are enabled explicitly:

```toml
uniquery = { version = "0.3.0", features = ["chrono", "uuid", "decimal", "json"] }
```

## Quick start

```rust
use uniquery::{
    Select, col,
    compiler::{PostgresDialect, SqlCompiler},
};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let query = Select::from("users")
        .select(("id", "email"))
        .where_(col("active").eq(true))
        .order_by(col("id").desc())
        .limit(20)
        .build();

    let compiled = PostgresDialect::compile_query(&query)?;
    println!("{}", compiled.sql);
    println!("{:?}", compiled.parameters);
    Ok(())
}
```

The generated SQL uses numbered placeholders, with bound values returned separately.

## Query examples

### SELECT

```rust
use uniquery::{Select, col};

let query = Select::from("users")
    .select(("id", "name"))
    .where_(col("active").eq(true))
    .order_by(col("id").desc())
    .limit(20)
    .build();
```

### INSERT

```rust
use uniquery::Insert;

let query = Insert::into("users")
    .columns(("email", "name"))
    .values(("ada@example.com", "Ada"))
    .values(("linus@example.com", "Linus"))
    .build();
```

### UPDATE and DELETE

```rust
use uniquery::{Delete, Update, col};

let update = Update::table("users")
    .set("active", false)
    .where_(col("id").eq(42))
    .build();

let delete = Delete::from("sessions")
    .where_(col("expired").eq(true))
    .build();
```

### Schema management

Schema builders produce inspectable operation nodes and use the same `build()`,
`compile()` and `Into<OperationNode>` patterns as query builders.

```rust
use uniquery::{Column, CreateSchema, CreateTable, DropTable};
use uniquery::node::{ColumnDataType, OnCommitAction};

let schema = CreateSchema::new("app").if_not_exists().build();
let table = CreateTable::new("app.sessions")
    .temporary()
    .column(Column::new("id", ColumnDataType::Integer).primary_key())
    .on_commit(OnCommitAction::PreserveRows)
    .build();
let drop = DropTable::new("app.sessions").if_exists().cascade().build();
```

The crate also provides `CreateIndex`, `DropIndex`, `CreateView`, `DropView`,
`RefreshMaterializedView`, `CreateType`, `DropType`, `AlterType`, and
`AlterTable` builders.

### Joins, windows and compiling

```rust
use uniquery::{Join, Select, col, row_number, window};
use uniquery::compiler::PostgresDialect;

let authors = Join::left("users", col("users.id").eq(col("posts.user_id")));
let query = Select::from("posts")
    .select((
        "posts.id",
        row_number()
            .over(window().partition_by("posts.user_id").order_by("posts.id"))
            .as_("n"),
    ))
    .join(authors);
let compiled = query.compile::<PostgresDialect>();
```

### Changing tables

```rust
use uniquery::{AlterTable, Column, Constraint, col};
use uniquery::node::ColumnDataType;

let query = AlterTable::new("users")
    .add_column(Column::new("age", ColumnDataType::Integer).default(0))
    .add_constraint(Constraint::check(col("age").gte(0)).name("age_ok"));
```

### Dialect differences

Compiling emits SQL for the chosen dialect, with differences in identifier
quoting, placeholders and syntax handled by the compiler. It does not reject
features the chosen engine lacks: for example, `or_ignore()` on PostgreSQL or
`for_update()` on SQLite is emitted for the database to validate. `CompileError`
is reserved for safety checks, compiler limitations and constructs that cannot be
represented faithfully. Test your queries against the database you use.

When the dialect is only known at run time, use `DialectKind`, or `compile_with`
on any statement builder. `DialectKind::compile_strict` does reject clauses the
dialect lacks, such as `RETURNING` on MySQL, which is useful in tests of queries
that have to run on several databases:

```rust
use uniquery::{Insert, compiler::DialectKind};

let query = Insert::into("users").columns("name").values("Ada").returning("id").build();
let error = DialectKind::Mysql.compile_strict(&query).unwrap_err();
assert_eq!(error.to_string(), "RETURNING is not supported by MySQL");
```

### Values versus column references

A bare string passed to a value position is bound as a parameter. Use `col()` 
when the string represents a column reference and `val()` to make a string value explicit.

```rust
use uniquery::{Select, col, val};

let query = Select::from("users")
    .select("id")
    .where_(col("name").eq(val("Ada")))
    .build();
```

For the complete API, see the Rust documentation, including the builder, expression, operation-node, visitor, transformer, and compiler modules.

## Performance and benchmarks

Criterion benchmarks compare Uniquery with SeaQuery 1.0 on PostgreSQL, using one complex example per statement. Twelve statements are compared: `SELECT`, `INSERT`, `UPDATE`, `DELETE`, `CREATE TABLE`, `ALTER TABLE`, `DROP TABLE`, `CREATE INDEX`, `DROP INDEX`, `CREATE TYPE`, `ALTER TYPE` and `DROP TYPE`. `MERGE`, `CREATE VIEW`, `DROP VIEW`, `REFRESH MATERIALIZED VIEW`, `CREATE SCHEMA` and `DROP SCHEMA` are measured for Uniquery only, because SeaQuery has no builders for them.

Each statement is measured twice:

- `build`: constructing the statement.
- `build_and_compile`: constructing the statement and producing SQL.

Nothing is executed against a database. Results depend on the machine and should be treated as indicative rather than universal.

### Results

The following are Criterion's point estimates, rounded for readability.

| Statement | Uniquery build | SeaQuery build | Uniquery build + compile | SeaQuery build + compile |
|---|---:|---:|---:|---:|
| `SELECT` | 9.371 µs | 8.202 µs | 13.485 µs | 11.978 µs |
| `INSERT` | 1.773 µs | 1.728 µs | 3.140 µs | 2.711 µs |
| `UPDATE` | 2.261 µs | 1.339 µs | 3.193 µs | 2.256 µs |
| `DELETE` | 1.593 µs | 1.436 µs | 2.237 µs | 2.542 µs |
| `CREATE TABLE` | 1.864 µs | 2.538 µs | 2.942 µs | 3.159 µs |
| `ALTER TABLE` | 484 ns | 666 ns | 1.050 µs | 977 ns |
| `DROP TABLE` | 67 ns | 86 ns | 208 ns | 107 ns |
| `CREATE INDEX` | 752 ns | 461 ns | 1.329 µs | 922 ns |
| `DROP INDEX` | 70 ns | 94 ns | 208 ns | 106 ns |
| `CREATE TYPE` | 200 ns | 187 ns | 863 ns | 509 ns |
| `ALTER TYPE` | 113 ns | 146 ns | 438 ns | 268 ns |
| `DROP TYPE` | 149 ns | 133 ns | 336 ns | 177 ns |

Uniquery-only results:

| Statement | Build | Build + compile |
|---|---:|---:|
| `MERGE` | 3.770 µs | 4.654 µs |
| `CREATE VIEW` | 1.316 µs | 2.185 µs |
| `DROP VIEW` | 70 ns | 213 ns |
| `REFRESH MATERIALIZED VIEW` | 70 ns | 206 ns |
| `CREATE SCHEMA` | 24 ns | 132 ns |
| `DROP SCHEMA` | 24 ns | 106 ns |

Before measuring, each compared pair is checked to produce the same bound values and the same SQL, ignoring letter case, identifier quotes, parentheses, spacing and the order of a column's `DEFAULT` and `NOT NULL`. One difference in work remains: Uniquery parses dotted names such as `"u.id"` at run time, while SeaQuery is given `("u", "id")`.

## License

Uniquery is licensed under the MIT License. See [LICENSE](LICENSE).
