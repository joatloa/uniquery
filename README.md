# Uniquery

A type-safe SQL query builder and compiler for Rust.

Uniquery constructs SQL queries as inspectable operation nodes and compiles them to parameterized SQL for SQLite, MySQL, and PostgreSQL. Database connections and execution are handled by your database driver.

## Features

- Fluent query and schema-management builders, including `CreateTable`, `AlterTable`, and `DropTable`.
- A shared `Expr` type for values, references, comparisons, functions, and nested expressions.
- Typed conversions for columns, values, and lists, including mixed-type tuples.
- Parameterized SQL generation for SQLite, MySQL, and PostgreSQL.
- Reusable compiled query templates.
- Public operation-node visitor and transformer APIs.
- Optional `chrono`, `uuid`, `decimal`, and `json` value support.
- No database-driver dependency.

## Installation

```toml
[dependencies]
uniquery = "0.2"
```

Optional value integrations are enabled explicitly:

```toml
uniquery = { version = "0.2", features = ["chrono", "uuid", "decimal", "json"] }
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

    let compiled = PostgresDialect::compile_query(&query.into())?;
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

Schema builders produce inspectable operation nodes and use the same `build()`
and `Into<OperationNode>` patterns as query builders.

```rust
use uniquery::{CreateSchema, CreateTable, DropTable};
use uniquery::node::{ColumnDataType, OnCommitAction};

let schema = CreateSchema::new("app").if_not_exists().build();
let table = CreateTable::new("app.sessions")
    .temporary()
    .add_column("id", ColumnDataType::Integer)
    .on_commit(OnCommitAction::PreserveRows)
    .build();
let drop = DropTable::new("app.sessions").if_exists().cascade().build();
# let _ = (schema, table, drop);
```

The crate also provides `CreateIndex`, `DropIndex`, `CreateView`, `DropView`,
`RefreshMaterializedView`, `CreateType`, `DropType`, `AlterType`, and
`AlterTable` builders.

### Values versus column references

A bare string passed to a value position is bound as a parameter. Use `col()` when the string represents a column reference and `val()` to make a string value explicit.

```rust
use uniquery::{Select, col, val};

let query = Select::from("users")
    .select("id")
    .where_(col("name").eq(val("Ada")))
    .build();
```

For the complete API, see the Rust documentation, including the builder, expression, operation-node, visitor, transformer, and compiler modules.

## Performance and benchmarks

Criterion benchmarks compare query construction and SQL generation against SeaQuery for SELECT, INSERT, UPDATE, and DELETE using the MySQL dialect. They measure construction and compilation only, not database execution. Results depend on the machine and benchmark environment.

Run the benchmarks with:

```bash
cargo bench --bench query_builders
```

## Example

The repository includes a SQLx + SQLite example:

```bash
cargo run --manifest-path examples/sqlx-sqlite/Cargo.toml
```

## License

Uniquery is licensed under the MIT License. See [LICENSE](LICENSE).
