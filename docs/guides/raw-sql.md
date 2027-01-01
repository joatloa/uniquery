---
title: Raw SQL
description: Write a piece of SQL by hand where the builders don't reach.
icon: code
---

`sql` puts your own SQL into a query. Each `{}` is replaced by an argument:

```rust
use uniquery::{Select, col, sql};

let query = Select::from("articles")
    .select("title")
    .where_(sql("{} @@ plainto_tsquery({})", (col("body"), "rust")));
```

```sql
SELECT "title" FROM "articles" WHERE "body" @@ plainto_tsquery($1)
```

Arguments are treated as values. Use `col` for a column, and nothing for a value: `"rust"` became a parameter.

<Callout type="danger" title="Only fixed text">
The text goes into the SQL as it is. Never build it from something that a user typed. Pass that as an argument.
</Callout>

## At the end of a query

`modifier` adds SQL to the end, and `front_modifier` after the first word:

```rust
use uniquery::Select;

let query = Select::from("users").select("id").modifier("TABLESAMPLE SYSTEM (10)");
```

## Values without parameters

`lit` writes a value into the SQL instead of passing it separately. You need this where a database accepts no parameters, such as in a [view](../schema/indexes-views-types.md#views). Use it only for values of your own.
