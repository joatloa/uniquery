---
title: Select
description: Read rows, and filter, sort, group and limit them.
icon: search
---

```rust
use uniquery::{Select, col};

let query = Select::from("users")
    .select(("id", "name"))
    .where_(col("active").eq(true))
    .order_by("name")
    .limit(10)
    .offset(20);
```

```sql
SELECT "id", "name"
FROM "users"
WHERE "active" = $1
ORDER BY "name"
LIMIT $2 OFFSET $3
```

## Choose columns

```rust
use uniquery::{Select, all, col, table};

let query = Select::from("users AS u").select((
    table("u").all(),
    col("u.created_at").as_("joined"),
));
let everything = Select::from("users").select(all());
```

```sql
SELECT "u".*, "u"."created_at" AS "joined" FROM "users" AS "u"
```

`all()` is `*`. Give a column another name with `as_`.

## Filter

Call `where_` as often as you like. All conditions have to be true:

```rust
use uniquery::{Select, col};

let only_adults = true;

let mut query = Select::from("users").select("id").where_(col("active").eq(true));
if only_adults {
    query = query.where_(col("age").gte(18));
}
```

```sql
SELECT "id" FROM "users" WHERE "active" = $1 AND "age" >= $2
```

[Conditions](./conditions.md) has all the comparisons, and shows how to say "or".

## Sort

```rust
use uniquery::{Select, col};

let query = Select::from("posts")
    .select("title")
    .order_by((col("pinned").desc(), col("published_at").desc().nulls_last(), "title"));
```

```sql
SELECT "title"
FROM "posts"
ORDER BY "pinned" DESC, "published_at" DESC NULLS LAST, "title"
```

## Group

```rust
use uniquery::{Select, col, count_all};

let query = Select::from("orders")
    .select(("customer_id", count_all().as_("orders")))
    .group_by("customer_id")
    .having(col(count_all()).gt(5));
```

```sql
SELECT "customer_id", count(*) AS "orders"
FROM "orders"
GROUP BY "customer_id"
HAVING count(*) > $1
```

`where_` filters rows before they are grouped, and `having` filters the groups. To compare the result of a function such as `count_all`, put `col` around it.

## Remove duplicates

`distinct()` removes rows that are the same. On PostgreSQL, `distinct_on` keeps the first row for each value:

```rust
use uniquery::{Select, col};

let query = Select::from("logins")
    .select(("user_id", "at"))
    .distinct_on("user_id")
    .order_by(("user_id", col("at").desc()));
```

```sql
SELECT DISTINCT ON ("user_id") "user_id", "at"
FROM "logins"
ORDER BY "user_id", "at" DESC
```

## Combine queries

`union`, `union_all`, `intersect` and `except` take another `Select`:

```rust
use uniquery::Select;

let query = Select::from("customers")
    .select("email")
    .union(Select::from("newsletter").select("email"));
```

```sql
SELECT "email" FROM "customers" UNION SELECT "email" FROM "newsletter"
```

## Lock rows

Inside a transaction, `for_update` keeps others from changing the rows until you are done. With `skip_locked`, rows that somebody else has locked are left out, which is how job queues work:

```rust
use uniquery::{Select, col};

let query = Select::from("jobs")
    .select("id")
    .where_(col("status").eq("waiting"))
    .limit(1)
    .for_update()
    .skip_locked();
```

```sql
SELECT "id"
FROM "jobs"
WHERE "status" = $1
LIMIT $2
FOR UPDATE SKIP LOCKED
```

SQLite has no row locks, so this fails to compile for it.
