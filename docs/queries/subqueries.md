---
title: Subqueries and WITH
label: Subqueries
description: Use the result of one query inside another.
icon: layers
---

A `Select` can be used nearly everywhere that a value or table can.

## In a condition

```rust
use uniquery::{Select, col};

let vip = Select::from("customers").select("id").where_(col("vip").eq(true));
let query = Select::from("orders")
    .select("id")
    .where_(col("customer_id").in_(vip));
```

```sql
SELECT "id"
FROM "orders"
WHERE "customer_id" IN (SELECT "id" FROM "customers" WHERE "vip" = $1)
```

To only ask whether there is a row, use `exists` or `not_exists`:

```rust
use uniquery::{Select, col, not_exists};

let orders = Select::from("orders")
    .select("id")
    .where_(col("orders.customer_id").eq(col("customers.id")));
let query = Select::from("customers").select("name").where_(not_exists(orders));
```

```sql
SELECT "name"
FROM "customers"
WHERE NOT EXISTS (SELECT "id" FROM "orders" WHERE "orders"."customer_id" = "customers"."id")
```

## As a table

Give it a name with `as_`:

```rust
use uniquery::{Select, avg, count_all};

let per_user = Select::from("posts")
    .select(("author_id", count_all().as_("posts")))
    .group_by("author_id");
let query = Select::from(per_user.as_("per_user")).select(avg("posts"));
```

```sql
SELECT avg("posts")
FROM (SELECT "author_id", count(*) AS "posts" FROM "posts" GROUP BY "author_id") AS "per_user"
```

## WITH

`with` names a query at the start, which is easier to read if there are several:

```rust
use uniquery::{Select, col};

let recent = Select::from("posts").select(("id", "author_id")).where_(col("year").eq(2026));
let query = Select::from("recent")
    .with("recent", recent)
    .select("users.name")
    .inner_join("users", col("users.id").eq(col("recent.author_id")));
```

```sql
WITH "recent" AS (SELECT "id", "author_id" FROM "posts" WHERE "year" = $1)
SELECT "users"."name"
FROM "recent"
INNER JOIN "users" ON "users"."id" = "recent"."author_id"
```

- `Insert`, `Update`, `Delete` and `Merge` have `with` too.
- On PostgreSQL, the named query can be a change with `returning`, so you can move rows in one statement.
- With `with_recursive()`, a query can refer to itself, for example to follow a tree of categories.
