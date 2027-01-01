---
title: JSON columns
label: JSON
description: Read single values out of a JSON column.
icon: braces
---

Start with a column, then name each step with `key` for objects, and `at` for lists:

```rust
use uniquery::{Select, col};

let query = Select::from("users").select((
    col("profile").json_get().key("address").key("city").as_("city_json"),
    col("profile").json_get_text().key("address").key("city").as_("city"),
    col("profile").json_get_text().key("tags").at(0).as_("first_tag"),
));
```

```sql
SELECT "profile"->'address'->'city' AS "city_json", "profile"->'address'->>'city' AS "city", "profile"->'tags'->>0 AS "first_tag"
FROM "users"
```

| Method | Result |
|---|---|
| `json_get` | JSON, so text is still in quotes |
| `json_get_text` | Plain text |
| `json_extract`, `json_extract_text` | The same, written with a path |

Databases spell this differently. `json_get` uses the operators `->` and `->>`, which suit PostgreSQL. `json_extract` uses a path such as `$.address.city`, which suits MySQL and SQLite:

```rust
use uniquery::{Select, col};

let query = Select::from("users")
    .select(col("profile").json_extract().key("address").key("city").as_("city"));
```

<Tabs>
  <Tab title="MySQL">

  ```sql
  SELECT `profile`->'$."address"."city"' AS `city` FROM `users`
  ```

  </Tab>
  <Tab title="SQLite">

  ```sql
  SELECT "profile"->'$."address"."city"' AS "city" FROM "users"
  ```

  </Tab>
</Tabs>

To store JSON, switch on the [feature](../reference/features.md) `json`, and pass a `serde_json::Value`.
