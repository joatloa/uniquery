---
title: Joins
description: Read from several tables at once.
icon: git-merge
---

A join puts rows of two tables next to each other. Say which table, and how the rows belong together:

```rust
use uniquery::{Select, col};

let query = Select::from("posts AS p")
    .select(("p.title", col("u.name").as_("author")))
    .inner_join("users AS u", col("u.id").eq(col("p.author_id")));
```

```sql
SELECT "p"."title", "u"."name" AS "author"
FROM "posts" AS "p"
INNER JOIN "users" AS "u" ON "u"."id" = "p"."author_id"
```

Both sides of the condition are columns, so both need `col`.

| Method | Keeps |
|---|---|
| `inner_join` | Only rows that have a partner |
| `left_join` | Every row of the first table |
| `right_join` | Every row of the second table |
| `full_join` | Every row of both. Not on MySQL |
| `cross_join` | Every combination. It has no condition |

Where there is no partner, the columns are `NULL`.

## Build a join first

`Join` is a value of its own, which is useful if you decide later whether to add it:

```rust
use uniquery::{Join, Select, col};

let with_author = true;
let author = Join::left("users", col("users.id").eq(col("posts.author_id")));

let mut query = Select::from("posts").select("posts.title");
if with_author {
    query = query.join(author);
}
```

```sql
SELECT "posts"."title"
FROM "posts"
LEFT JOIN "users" ON "users"."id" = "posts"."author_id"
```

## Lateral joins

With `inner_join_lateral`, `left_join_lateral` and `cross_join_lateral`, a subquery can use columns of the tables before it. This finds the two latest posts of each user:

```rust
use uniquery::{Select, col, sql};

let latest = Select::from("posts")
    .select("title")
    .where_(col("posts.author_id").eq(col("users.id")))
    .order_by(col("posts.id").desc())
    .limit(2);
let query = Select::from("users")
    .select(("users.name", "latest.title"))
    .left_join_lateral(latest.as_("latest"), sql("TRUE", ()));
```

```sql
SELECT "users"."name", "latest"."title"
FROM "users"
LEFT JOIN LATERAL (SELECT "title" FROM "posts" WHERE "posts"."author_id" = "users"."id" ORDER BY "posts"."id" DESC LIMIT $1) AS "latest" ON TRUE
```

PostgreSQL and MySQL have them, but SQLite doesn't.
