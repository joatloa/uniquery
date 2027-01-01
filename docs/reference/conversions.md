---
title: Conversions
description: What you can pass to the methods.
icon: arrow-right-left
---

The signatures in the API reference use these traits:

| Trait | Accepts | A plain string is |
|---|---|---|
| `IntoExpr` | A column or an expression | A name |
| `IntoValue` | A value or an expression | A value |
| `IntoSelection` | As `IntoExpr`, and `as_`, `all()` or `"name AS alias"` | A name |
| `IntoSortKey` | As `IntoExpr`, and `asc()` or `desc()` | A name |
| `IntoTable` | A table, or a subquery with a name | A name |

Each has a plural, such as `IntoExprs`, which takes one item, a tuple of up to 16, an array or a `Vec`.

## Values

| Rust | In SQL |
|---|---|
| `bool` | Boolean |
| `i8` to `i64`, `u16`, `u32` | Integer |
| `u64`, `usize` | Unsigned integer. Not every database can store the largest ones |
| `f32`, `f64` | Floating point |
| `&str`, `String` | Text |
| `Vec<u8>`, `&[u8]` | Bytes |
| `Option<T>` | The value, or `NULL` |
| The types of a [feature](./features.md) | Their own type |

Some special cases:

- **`u8`** isn't accepted, because a `Vec<u8>` is bytes and not a list. Write `SqlValue::from(1u8)`.
- **A bare `None`** has no type. Write `None::<i64>`, or use `null()`.
- **`u128` and `i128`** are not supported.
