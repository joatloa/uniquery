---
title: Update and delete
description: Change rows, or remove them.
icon: pencil
---

## Update

```rust
use uniquery::{Update, col};

let query = Update::table("users")
    .set("active", false)
    .set("visits", col("visits").add(1))
    .where_(col("id").eq(42));
```

```sql
UPDATE "users"
SET "active" = $1, "visits" = "visits" + $2
WHERE "id" = $3
```

In `set`, the first argument is the column, and the second is its new value.

## Delete

```rust
use uniquery::{Delete, col};

let query = Delete::from("sessions").where_(col("expired").eq(true));
```

```sql
DELETE FROM "sessions" WHERE "expired" = $1
```

<Callout type="danger" title="Don't forget the condition">
Without `where_`, both change **every** row in the table, just like in SQL.
</Callout>

## Use another table

On PostgreSQL and SQLite, an update can look at other tables with `from`. On PostgreSQL, a delete does the same with `using`:

```rust
use uniquery::{Update, col};

let query = Update::table("orders")
    .from("customers")
    .set("discount", 10)
    .where_(col("customers.id").eq(col("orders.customer_id")))
    .where_(col("customers.vip").eq(true));
```

```sql
UPDATE "orders"
SET "discount" = $1
FROM "customers"
WHERE "customers"."id" = "orders"."customer_id" AND "customers"."vip" = $2
```

If you aren't sure that your database has such a clause, use a [subquery](./subqueries.md). Every database has those.

## See what changed

On PostgreSQL and SQLite, `returning` gives you the changed or deleted rows:

```rust
use uniquery::{Delete, col};

let query = Delete::from("sessions")
    .where_(col("user_id").eq(7))
    .returning(("id", "device"));
```

```sql
DELETE FROM "sessions" WHERE "user_id" = $1 RETURNING "id", "device"
```
