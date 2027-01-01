---
title: Change tables
description: Add, rename, change and remove columns and rules.
icon: wrench
---

```rust
use uniquery::{AlterTable, Column, Constraint, col};
use uniquery::node::ColumnDataType;

let query = AlterTable::new("users")
    .add_column(Column::new("age", ColumnDataType::Integer).default(0))
    .add_constraint(Constraint::check(col("age").gte(0)).name("age_ok"));
```

```sql
ALTER TABLE "users"
ADD COLUMN "age" integer DEFAULT 0,
ADD CONSTRAINT "age_ok" CHECK ("age" >= 0)
```

| Method | Does |
|---|---|
| `add_column`, `drop_column`, `drop_column_if_exists` | Adds or removes a column |
| `rename_column(from, to)` | Renames a column |
| `alter_column(name, ...)` | Changes a column, on PostgreSQL |
| `modify_column(column)` | Describes a column anew, on MySQL |
| `add_constraint`, `drop_constraint`, `rename_constraint` | Changes the rules |
| `add_index`, `add_unique_index`, `drop_index` | Changes indexes, on MySQL |
| `rename_to(name)`, `set_schema(name)` | Renames or moves the table |

## Change a column

<Tabs>
  <Tab title="PostgreSQL">

  ```rust
  use uniquery::{AlterTable, node::ColumnDataType};

  let query = AlterTable::new("users").alter_column("age", |column| {
      column.set_type(ColumnDataType::BigInt).set_not_null()
  });
  ```

  ```sql
  ALTER TABLE "users" ALTER COLUMN "age" TYPE bigint, ALTER COLUMN "age"
  SET NOT NULL
  ```

  </Tab>
  <Tab title="MySQL">

  ```rust
  use uniquery::{AlterTable, Column, node::ColumnDataType};

  let query = AlterTable::new("users")
      .modify_column(Column::new("age", ColumnDataType::BigInt).not_null());
  ```

  ```sql
  ALTER TABLE `users` MODIFY COLUMN `age` bigint NOT NULL
  ```

  </Tab>
</Tabs>

<Callout type="warning" title="SQLite can do very little here">
It can add, rename and drop columns, and rename a table. It takes one change per statement. For anything else, create a new table and copy the data.
</Callout>
