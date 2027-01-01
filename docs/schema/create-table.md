---
title: Create tables
description: Describe columns, keys and rules.
icon: table
---

```rust
use uniquery::{Column, CreateTable, Reference};
use uniquery::node::{ColumnDataType, OnModifyForeignAction};

let query = CreateTable::new("posts")
    .if_not_exists()
    .column(Column::new("id", ColumnDataType::Integer).primary_key())
    .column(Column::new("title", ColumnDataType::VarcharN(200)).not_null())
    .column(Column::new("slug", ColumnDataType::Text).not_null().unique())
    .column(Column::new("published", ColumnDataType::Boolean).not_null().default(false))
    .column(
        Column::new("author_id", ColumnDataType::Integer)
            .references(Reference::to("users", "id").on_delete(OnModifyForeignAction::Cascade)),
    );
```

```sql
CREATE TABLE IF NOT EXISTS "posts" (
  "id" integer PRIMARY KEY,
  "title" varchar(200) NOT NULL,
  "slug" text NOT NULL UNIQUE,
  "published" boolean DEFAULT FALSE NOT NULL,
  "author_id" integer REFERENCES "users" ("id") ON DELETE CASCADE
)
```

[Data types](../reference/data-types.md) lists what a column can hold.

## Columns

| Method | Effect |
|---|---|
| `primary_key()` | Identifies the row |
| `not_null()` | A value is required |
| `unique()` | No two rows can have the same value |
| `default(value)` | Used if no value is given |
| `check(condition)` | Only accepts values for which this is true |
| `references(...)` | Has to exist in another table |
| `auto_increment()` | Counts up. For MySQL and SQLite |
| `identity()`, `identity_always()` | Counts up. For PostgreSQL |
| `generated_as(expression)`, `stored()` | Calculated from other columns |

## Rules for several columns

Use a `Constraint`. A name helps you to recognise it in errors, and to remove it later:

```rust
use uniquery::{Column, Constraint, CreateTable, col};
use uniquery::node::ColumnDataType;

let query = CreateTable::new("bookings")
    .column(Column::new("room", ColumnDataType::Integer))
    .column(Column::new("starts", ColumnDataType::Date))
    .column(Column::new("ends", ColumnDataType::Date))
    .constraint(Constraint::primary_key(("room", "starts")))
    .constraint(Constraint::check(col("ends").gt(col("starts"))).name("ends_after_start"));
```

```sql
CREATE TABLE "bookings" (
  "room" integer,
  "starts" date,
  "ends" date,
  PRIMARY KEY ("room", "starts"),
  CONSTRAINT "ends_after_start" CHECK ("ends" > "starts")
)
```

There are also `Constraint::unique` and `Constraint::foreign_key`.

## Other tables

| Method | Creates |
|---|---|
| `temporary()` | A table that disappears with the connection |
| `as_select(query)` | A table filled by a query |

## Remove a table

```rust
use uniquery::DropTable;

let query = DropTable::new("posts").if_exists().cascade();
```

```sql
DROP TABLE IF EXISTS "posts" CASCADE
```

`cascade` also removes what depends on it.
