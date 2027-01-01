---
title: Insert
description: Add rows, handle duplicates, and get new IDs back.
icon: plus
---

```rust
use uniquery::Insert;

let query = Insert::into("users")
    .columns(("email", "name"))
    .values(("ada@example.com", "Ada"))
    .values(("linus@example.com", "Linus"));
```

```sql
INSERT INTO "users" ("email", "name") VALUES ($1, $2), ($3, $4)
```

Each `values` adds a row. If you have a list already, pass it to `rows`:

```rust
use uniquery::Insert;

let people = vec![("Ada", 36), ("Linus", 55)];
let query = Insert::into("people").columns(("name", "age")).rows(people);
```

## Get something back

On PostgreSQL and SQLite, `returning` gives you columns of the new rows, such as an ID that the database created:

```rust
use uniquery::Insert;

let query = Insert::into("users").columns("name").values("Ada").returning("id");
```

```sql
INSERT INTO "users" ("name") VALUES ($1) RETURNING "id"
```

MySQL doesn't have this.

## If the row exists

### PostgreSQL and SQLite

Name the columns that have to be unique, and what to do if they aren't:

```rust
use uniquery::{Insert, col};

let query = Insert::into("users")
    .columns(("email", "name"))
    .values(("ada@example.com", "Ada"))
    .on_conflict("email")
    .do_update(|update| update.set("name", col("excluded.name")));
```

```sql
INSERT INTO "users" ("email", "name")
VALUES ($1, $2)
ON CONFLICT ("email") DO UPDATE
SET "name" = "excluded"."name"
```

`excluded` is the row that you tried to insert. To keep the old row instead, use `do_nothing()`.

### MySQL

MySQL finds the unique columns by itself:

```rust
use uniquery::Insert;

let query = Insert::into("users")
    .columns(("email", "visits"))
    .values(("ada@example.com", 1))
    .on_duplicate_key_update("visits", 2);
```

```sql
INSERT INTO `users` (`email`, `visits`)
VALUES (?, ?)
ON DUPLICATE KEY UPDATE `visits` = ?
```

## Copy from a query

```rust
use uniquery::{Insert, Select, col};

let query = Insert::into("archive")
    .columns(("id", "title"))
    .from_select(
        Select::from("posts")
            .select(("id", "title"))
            .where_(col("year").lt(2020)),
    );
```

```sql
INSERT INTO "archive" ("id", "title")
SELECT "id", "title"
FROM "posts"
WHERE "year" < $1
```

## Leave it to the database

`default_value()` uses a column's default for one value, and `default_values()` for the whole row.
