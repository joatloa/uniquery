---
title: Functions
description: Count and sum rows, call any SQL function, and use windows and CASE.
icon: sigma
---

## Summarise rows

```rust
use uniquery::{Select, avg, count, count_all, max, sum};

let query = Select::from("orders").select((
    count_all().as_("orders"),
    count("customer_id").distinct().as_("customers"),
    sum("total").as_("revenue"),
    avg("total").as_("average"),
    max("created_at").as_("latest"),
));
```

```sql
SELECT count(*) AS "orders", count(DISTINCT "customer_id") AS "customers", sum("total") AS "revenue", avg("total") AS "average", max("created_at") AS "latest"
FROM "orders"
```

These functions take a column name, as `select` does. With `filter`, only some rows count:

```rust
use uniquery::{Select, col, count_all};

let query = Select::from("orders")
    .select(count_all().filter(col("status").eq("paid")).as_("paid"));
```

```sql
SELECT count(*) FILTER(WHERE "status" = $1) AS "paid" FROM "orders"
```

## Any other function

`function` calls a function by its name, and `agg` one that summarises rows:

```rust
use uniquery::{Select, agg, col, function, val};

let query = Select::from("users").select((
    function("lower", "email").as_("email"),
    function("concat", (col("first"), val(" "), col("last"))).as_("name"),
    agg("array_agg", "tag").order_by("tag").as_("tags"),
));
```

```sql
SELECT lower("email") AS "email", concat("first", $1, "last") AS "name", array_agg("tag" ORDER BY "tag") AS "tags"
FROM "users"
```

Plain strings are columns here, so wrap text in `val`. Uniquery doesn't check that your database has the function.

There are shortcuts for `coalesce`, `cast`, `to_json` and `json_agg`.

## Choose a value with CASE

```rust
use uniquery::{Select, case, col};

let size = case()
    .when(col("amount").lt(10))
    .then("small")
    .when(col("amount").lt(100))
    .then("medium")
    .else_("large")
    .end();
let query = Select::from("orders").select(("id", size.as_("size")));
```

```sql
SELECT "id", CASE WHEN "amount" < $1 THEN $2 WHEN "amount" < $3 THEN $4 ELSE $5 END AS "size"
FROM "orders"
```

To compare one thing with several values, start with `case_of(col("status"))`.

## Windows

A window function looks at other rows without grouping them. This numbers the posts of each user:

```rust
use uniquery::{Select, col, row_number, window};

let query = Select::from("posts").select((
    "title",
    row_number()
        .over(window().partition_by("author_id").order_by(col("id").desc()))
        .as_("position"),
));
```

```sql
SELECT "title", row_number() OVER(PARTITION BY "author_id" ORDER BY "id" DESC) AS "position"
FROM "posts"
```

`rank`, `dense_rank` and functions such as `sum` work the same way. To limit how far the window reaches, add `rows`, `range` or `groups`:

```rust
use uniquery::{Select, node::FrameBound, sum, window};

let running_total = sum("amount").over(
    window()
        .order_by("day")
        .rows(FrameBound::UnboundedPreceding, FrameBound::CurrentRow),
);
let query = Select::from("sales").select(("day", running_total.as_("total")));
```

```sql
SELECT "day", sum("amount") OVER(ORDER BY "day" ROWS BETWEEN UNBOUNDED PRECEDING AND CURRENT ROW) AS "total"
FROM "sales"
```
