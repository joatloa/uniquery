---
title: Names and values
description: When a string is a column, and when it is text.
icon: quote
---

In SQL, `name` is a column and `'name'` is text. In Rust, both are strings. Uniquery decides by **where** you write them:

| Place | A plain string is | Examples |
|---|---|---|
| Where SQL expects a column | A **name** | `select`, `order_by`, `group_by`, `columns`, the first argument of `set` |
| Where SQL expects a value | A **value** | `eq`, `gt`, `in_`, `values`, the second argument of `set` |

```rust
use uniquery::{Select, col};

let query = Select::from("users")
    .select("name")
    .where_(col("name").eq("name"));
```

```sql
SELECT "name" FROM "users" WHERE "name" = $1
```

The first two are columns. The last became a parameter.

## Say the opposite

`col` makes a column, and `val` makes a value, wherever you need one:

```rust
use uniquery::{Select, col, val};

let query = Select::from("orders")
    .select(("id", val("open").as_("status")))
    .where_(col("shipped_at").gt(col("paid_at")));
```

```sql
SELECT "id", $1 AS "status" FROM "orders" WHERE "shipped_at" > "paid_at"
```

Forgetting `col` on the right side is the most common mistake: `.gt("paid_at")` compares with the **text** "paid_at".

## Names with more parts

| You write | You get |
|---|---|
| `"users.id"` | A column of a table |
| `"app.users"` in `from` | A table in a schema |
| `"users AS u"` in `from` | A table with a short name |
| `"email AS contact"` in `select` | A column with another name |

Names are always quoted, so reserved words such as `order` are fine.

## Lists

Wherever several things are allowed, pass one, a tuple, an array or a `Vec`. Tuples can mix types, and have up to 16 items:

```rust
use uniquery::{Insert, Select};

let one = Select::from("users").select("id");
let several = Select::from("users").select(("id", "name"));
let chosen_later = Select::from("users").select(vec!["id", "name"]);
let mixed = Insert::into("users").columns(("name", "age")).values(("Ada", 36));
```

[Conversions](../reference/conversions.md) lists everything that is accepted.
