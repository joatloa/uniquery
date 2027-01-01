---
title: Dialects
description: How the databases differ, and which clauses each of them has.
icon: database
---

A dialect is the kind of SQL that a database speaks.

## Choose one

If you know the database when you write the code, name it as a type. Otherwise, pass it as a value:

```rust
use uniquery::{Select, compiler::{DialectKind, MysqlDialect}};

let query = Select::from("users").select("id");

let fixed = query.compile::<MysqlDialect>().unwrap();
let chosen = query.compile_with(DialectKind::Mysql).unwrap();
assert_eq!(fixed, chosen);
```

## What changes by itself

| | PostgreSQL | MySQL | SQLite |
|---|---|---|---|
| Names | `"name"` | `` `name` `` | `"name"` |
| Placeholders | `$1`, `$2` | `?` | `?` |

## What a database doesn't have

Uniquery refuses to compile a clause that the database doesn't know, and tells you which:

```rust
use uniquery::{Insert, compiler::DialectKind};

let query = Insert::into("users").columns("name").values("Ada").returning("id");
let error = query.compile_with(DialectKind::Mysql).unwrap_err();
assert_eq!(error.to_string(), "RETURNING is not supported by MySQL");
```

| Clause | PostgreSQL | MySQL | SQLite |
|---|:---:|:---:|:---:|
| `RETURNING` | Yes | No | Yes |
| `ON CONFLICT` | Yes | No | Yes |
| `ON DUPLICATE KEY UPDATE` | No | Yes | No |
| `REPLACE` | No | Yes | Yes |
| `MERGE` | Yes | No | No |
| `DISTINCT ON` | Yes | No | No |
| `FULL JOIN` | Yes | No | Yes |
| `LATERAL` joins | Yes | Yes | No |
| `FOR UPDATE`, `FOR SHARE`, `SKIP LOCKED`, `NOWAIT` | Yes | Yes | No |
| `FOR KEY SHARE`, `FOR NO KEY UPDATE` | Yes | No | No |
| `FETCH FIRST` | Yes | No | No |
| Schemas | Yes | Yes | No |
| Types, materialized views | Yes | No | No |

<Callout type="warning" title="What isn't checked">
Functions, operators, data types, raw SQL and the version of your database. Test your queries on the database that you use.
</Callout>

## MariaDB and others

Some databases speak a dialect and know a little more. MariaDB, for example, is like MySQL but has `RETURNING`. Skip the check for them:

```rust
use uniquery::{Insert, compiler::DialectKind};

let query = Insert::into("users").columns("name").values("Ada").returning("id").build();
let compiled = DialectKind::Mysql.compile_unchecked(&query).unwrap();
assert_eq!(compiled.sql, "INSERT INTO `users` (`name`) VALUES (?) RETURNING `id`");
```
