---
title: Indexes, views and types
label: Indexes, views, types
description: Everything else that a database can create.
icon: shapes
---

## Indexes

An index makes searching faster. A unique one also forbids duplicates:

```rust
use uniquery::{CreateIndex, col};

let query = CreateIndex::new("users_email")
    .on("users")
    .columns("email")
    .unique()
    .where_(col("deleted_at").is_null());
```

```sql
CREATE UNIQUE INDEX "users_email" ON "users" ("email")
WHERE "deleted_at" IS NULL
```

With a condition, only some rows are in the index. MySQL doesn't have this. Remove an index with `DropIndex`. MySQL also needs the table, which you name with `on`.

## Views

A view is a query with a name, which you read like a table:

```rust
use uniquery::{CreateView, Select, col, lit};

let query = CreateView::new("active_users")
    .as_select(
        Select::from("users")
            .select(("id", "name"))
            .where_(col("active").eq(lit(true))),
    );
```

```sql
CREATE VIEW "active_users" AS
SELECT "id", "name"
FROM "users"
WHERE "active" = TRUE
```

Databases accept no parameters in such a statement. So use `lit`, which writes the value into the SQL.

On PostgreSQL, `materialized()` stores the result. Update it with `RefreshMaterializedView`.

## Types and schemas

On PostgreSQL, a type can list the allowed values:

```rust
use uniquery::CreateType;

let query = CreateType::new("mood").as_enum(["happy", "sad"]);
```

```sql
CREATE TYPE "mood" AS ENUM ('happy', 'sad')
```

Use it for a column with `ColumnDataType::Custom("mood".into())`.

| To | Use |
|---|---|
| Add or rename a value | `AlterType` |
| Remove a type | `DropType` |
| Create or remove a schema | `CreateSchema`, `DropSchema`. Not on SQLite |
| Remove a view | `DropView` |
