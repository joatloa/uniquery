---
title: Merge
description: Insert, update and delete in one statement. PostgreSQL only.
icon: combine
---

`Merge` compares a table with a source, and lets you decide what happens to each row:

```rust
use uniquery::{Merge, col};

let query = Merge::into("stock")
    .using("deliveries AS d", col("stock.sku").eq(col("d.sku")))
    .when_matched()
    .and(col("d.amount").eq(0))
    .then_delete()
    .when_matched()
    .then_update(|update| update.set("amount", col("d.amount")))
    .when_not_matched()
    .then_insert(("sku", "amount"), (col("d.sku"), col("d.amount")));
```

```sql
MERGE INTO "stock"
USING "deliveries" AS "d" ON "stock"."sku" = "d"."sku"
WHEN MATCHED AND "d"."amount" = $1 THEN DELETE
WHEN MATCHED THEN UPDATE
SET "amount" = "d"."amount"
WHEN NOT MATCHED THEN INSERT ("sku", "amount")
VALUES ("d"."sku", "d"."amount")
```

Read it aloud: if there is a match and the amount is 0, delete it. If there is a match otherwise, update it. If there is none, insert it. The first rule that fits is used.

| Start | Then |
|---|---|
| `when_matched()` | `then_update`, `then_delete`, `then_do_nothing` |
| `when_not_matched()` | `then_insert`, `then_do_nothing` |
| `when_not_matched_by_source()` | `then_update`, `then_delete`, `then_do_nothing` |

`MERGE` needs PostgreSQL 15 or newer. To only insert or update, [`on_conflict`](./insert.md#if-the-row-exists) is simpler, and also works on SQLite.
