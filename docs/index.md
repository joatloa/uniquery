---
title: Uniquery
label: Introduction
template: landing
---

Uniquery builds SQL queries with ordinary Rust methods. It writes the SQL for your database, and keeps values apart from it, so that they can't be used for an attack.

```rust
use uniquery::{Select, col};

let query = Select::from("users")
    .select(("id", "email"))
    .where_(col("active").eq(true))
    .order_by(col("id").desc())
    .limit(20);
```

<Tabs>
  <Tab title="PostgreSQL">

  ```sql
  SELECT "id", "email"
  FROM "users"
  WHERE "active" = $1
  ORDER BY "id" DESC
  LIMIT $2
  ```

  </Tab>
  <Tab title="MySQL">

  ```sql
  SELECT `id`, `email`
  FROM `users`
  WHERE `active` = ?
  ORDER BY `id` DESC
  LIMIT ?
  ```

  </Tab>
  <Tab title="SQLite">

  ```sql
  SELECT "id", "email"
  FROM "users"
  WHERE "active" = ?
  ORDER BY "id" DESC
  LIMIT ?
  ```

  </Tab>
</Tabs>

The values `true` and `20` come separately, as a list of parameters.

## Why use it?

- **Queries that change.** Add a condition only if the user set a filter, without gluing strings together.
- **Several databases.** The same code works for all three, and a clause that one doesn't have is an error before anything is sent.
- **Your choice of driver.** Uniquery only makes SQL. Run it with SQLx, `rusqlite`, or anything else.

If all your queries are fixed and you use one database, plain SQL may be all you need.

## Find your way

<Cards>
  <Card title="Your first query" icon="rocket" href="./getting-started/first-query.md">From an empty project to SQL in two minutes.</Card>
  <Card title="Names and values" icon="quote" href="./getting-started/names-and-values.md">The one rule to know before you start.</Card>
  <Card title="Queries" icon="search" href="./queries/select.md">Select, insert, update, delete, joins, functions and more.</Card>
  <Card title="Tables" icon="table" href="./schema/create-table.md">Create and change tables, indexes, views and types.</Card>
  <Card title="Run queries" icon="play" href="./guides/run-queries.md">Connect Uniquery to your database driver.</Card>
  <Card title="Dialects" icon="database" href="./guides/dialects.md">What differs between the databases.</Card>
</Cards>
