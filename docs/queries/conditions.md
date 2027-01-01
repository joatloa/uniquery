---
title: Conditions
description: Compare values, and combine conditions with and, or and not.
icon: list-filter
---

A condition starts with a column and continues with a comparison:

```rust
use uniquery::{Select, col};

let query = Select::from("products")
    .select("name")
    .where_(col("price").between(10, 20))
    .where_(col("category").in_(["books", "games"]))
    .where_(col("deleted_at").is_null());
```

```sql
SELECT "name"
FROM "products"
WHERE "price" BETWEEN $1 AND $2 AND "category" IN ($3, $4) AND "deleted_at" IS NULL
```

| Method | SQL |
|---|---|
| `eq`, `ne` | `=`, `<>` |
| `gt`, `gte`, `lt`, `lte` | `>`, `>=`, `<`, `<=` |
| `between`, `not_between` | `BETWEEN a AND b` |
| `in_`, `not_in` | `IN (...)` |
| `is_null`, `is_not_null` | `IS NULL` |
| `like`, `not_like` | `LIKE` |
| `ilike`, `not_ilike` | `ILIKE`, which ignores capitals. PostgreSQL only |
| `is_distinct_from`, `is_not_distinct_from` | Like `ne` and `eq`, but they treat `NULL` as a value. Not on MySQL |

<Callout type="info">
An empty list is fine. `in_` is then never true, and `not_in` always. In plain SQL, `IN ()` is an error.
</Callout>

## And, or, not

Conditions are combined with methods, and brackets are added for you:

```rust
use uniquery::{Select, col};

let query = Select::from("users").select("id").where_(
    col("role")
        .eq("admin")
        .or(col("role").eq("editor").and(col("active").eq(true)))
        .and(col("banned").eq(true).not()),
);
```

```sql
SELECT "id"
FROM "users"
WHERE ("role" = $1 OR "role" = $2 AND "active" = $3) AND NOT "banned" = $4
```

They are read from left to right: `a.or(b).and(c)` means "(a or b) and c".

## Calculate

`add`, `sub`, `mul`, `div`, `rem` and `concat` work on columns and values. `concat` joins text:

```rust
use uniquery::{Select, col};

let query = Select::from("items")
    .select(col("price").mul(col("amount")).as_("total"))
    .where_(col("price").add(col("tax")).gt(100));
```

```sql
SELECT "price" * "amount" AS "total"
FROM "items"
WHERE "price" + "tax" > $1
```

## Missing values

`Some(x)` and `None::<T>` are accepted as values. But comparing with `= NULL` is never true in SQL, so use `is_null`. On PostgreSQL and SQLite, use `is_not_distinct_from` if the value may or may not be there:

```rust
use uniquery::{Select, col};

let manager: Option<i64> = None;
let query = Select::from("users")
    .select("id")
    .where_(col("manager_id").is_not_distinct_from(manager));
```

```sql
SELECT "id" FROM "users" WHERE "manager_id" IS NOT DISTINCT FROM $1
```
