---
title: Your first query
label: First query
description: Build a query, turn it into SQL, and see its parameters.
icon: play
---

<Steps>
  <Step title="Build it">

  Start with the kind of statement, and add what you need. The order of most methods doesn't matter.

  ```rust
  use uniquery::{Select, col};

  let query = Select::from("users")
      .select(("id", "name"))
      .where_(col("age").gte(18));
  ```

  </Step>
  <Step title="Compile it">

  Choose the database, and get the SQL and its parameters:

  ```rust
  use uniquery::{Select, col, compiler::PostgresDialect};

  let query = Select::from("users")
      .select(("id", "name"))
      .where_(col("age").gte(18));
  let compiled = query.compile::<PostgresDialect>().unwrap();

  assert_eq!(compiled.sql, r#"SELECT "id", "name" FROM "users" WHERE "age" >= $1"#);
  assert_eq!(compiled.parameters, [18.into()]);
  ```

  </Step>
  <Step title="Run it">

  Hand both to your database driver. [Run queries](../guides/run-queries.md) has examples.

  </Step>
</Steps>

## Where did 18 go?

It became a **parameter**. The SQL only has a placeholder, `$1`, and the value travels next to it. The database never reads the value as SQL, so this is safe even for text that a user typed.

## Method names

Some SQL words can't be method names in Rust, because Rust uses them itself. These end with an underscore: `where_`, `as_`, `in_` and `else_`.

Next, learn the one rule that matters most: [names and values](./names-and-values.md).
