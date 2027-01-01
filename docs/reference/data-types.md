---
title: Data types
description: The types for columns and casts.
icon: shapes
---

Use `ColumnDataType` in [tables](../schema/create-table.md) and in `cast`. Types with a size end in `N`.

| Kind | Types |
|---|---|
| Text | `Text`, `Varchar`, `VarcharN(255)`, `Char`, `CharN(2)` |
| Whole numbers | `SmallInt`, `Integer`, `BigInt`, `Int2`, `Int4`, `Int8` |
| Counting up (PostgreSQL) | `Serial`, `BigSerial` |
| Exact numbers | `Decimal`, `DecimalN(10, 2)`, `Numeric`, `NumericN(10, 2)` |
| Floating point | `Real`, `DoublePrecision`, `Float4`, `Float8` |
| Dates and times | `Date`, `Time`, `TimeTz`, `DateTime`, `DateTime2`, `Timestamp`, `TimestampTz`, and forms with a precision, such as `TimestampN(6)` |
| Bytes | `Blob`, `Bytea`, `Binary`, `BinaryN(16)`, `VarBinary`, `VarBinaryN(64)` |
| Other | `Boolean`, `Uuid`, `Json`, `Jsonb` |
| Ranges (PostgreSQL) | `Int4Range`, `DateRange`, `TsTzRange` and more |
| Anything else | `Custom("citext".into())` |

The type is written as it is. **Uniquery doesn't check that your database has it:** `Bytea`, for example, only exists in PostgreSQL.

`Custom` allows letters, digits, spaces and `_ . , ( ) [ ]`, so that nobody can hide other SQL in it.
