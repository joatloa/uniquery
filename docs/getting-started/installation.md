---
title: Installation
description: Add Uniquery to your project.
icon: download
---

You need Rust 1.100 or newer.

```toml title="Cargo.toml"
[dependencies]
uniquery = "0.3"
```

To use dates, UUIDs, decimals or JSON as values, switch on their [features](../reference/features.md):

```toml title="Cargo.toml"
uniquery = { version = "0.3", features = ["chrono", "uuid", "decimal", "json"] }
```

Uniquery doesn't connect to a database. [Run queries](../guides/run-queries.md) shows how to add a driver.
