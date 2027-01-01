---
title: Cargo features
description: Switch on support for more kinds of values.
icon: toggle-right
---

None is on by default.

| Feature | Accepts as a value |
|---|---|
| `chrono` | `NaiveDate`, `NaiveTime`, `NaiveDateTime`, `DateTime<Utc>` |
| `uuid` | `uuid::Uuid` |
| `decimal` | `rust_decimal::Decimal` |
| `json` | `serde_json::Value` |

The databases need no feature. All three dialects are always there.
