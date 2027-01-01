---
title: Performance
description: How long it takes to build and compile a query.
icon: gauge
---

A query takes a few millionths of a second to build and compile. A database usually needs hundreds of times longer to answer, so you will rarely notice it.

Criterion benchmarks compare Uniquery with SeaQuery 1.0 on PostgreSQL, using one complex example per statement. Twelve statements are compared: `SELECT`, `INSERT`, `UPDATE`, `DELETE`, `CREATE TABLE`, `ALTER TABLE`, `DROP TABLE`, `CREATE INDEX`, `DROP INDEX`, `CREATE TYPE`, `ALTER TYPE` and `DROP TYPE`. `MERGE`, `CREATE VIEW`, `DROP VIEW`, `REFRESH MATERIALIZED VIEW`, `CREATE SCHEMA` and `DROP SCHEMA` are measured for Uniquery only, because SeaQuery has no builders for them.

Each statement is measured twice:

- `build`: constructing the statement.
- `build_and_compile`: constructing the statement and producing SQL.

Nothing is executed against a database. Results depend on the machine and should be treated as indicative rather than universal.

## Results

The following are Criterion's point estimates, rounded for readability.

| Statement | Uniquery build | SeaQuery build | Uniquery build + compile | SeaQuery build + compile |
|---|---:|---:|---:|---:|
| `SELECT` | 9.371 µs | 8.202 µs | 13.485 µs | 11.978 µs |
| `INSERT` | 1.773 µs | 1.728 µs | 3.140 µs | 2.711 µs |
| `UPDATE` | 2.261 µs | 1.339 µs | 3.193 µs | 2.256 µs |
| `DELETE` | 1.593 µs | 1.436 µs | 2.237 µs | 2.542 µs |
| `CREATE TABLE` | 1.864 µs | 2.538 µs | 2.942 µs | 3.159 µs |
| `ALTER TABLE` | 484 ns | 666 ns | 1.050 µs | 977 ns |
| `DROP TABLE` | 67 ns | 86 ns | 208 ns | 107 ns |
| `CREATE INDEX` | 752 ns | 461 ns | 1.329 µs | 922 ns |
| `DROP INDEX` | 70 ns | 94 ns | 208 ns | 106 ns |
| `CREATE TYPE` | 200 ns | 187 ns | 863 ns | 509 ns |
| `ALTER TYPE` | 113 ns | 146 ns | 438 ns | 268 ns |
| `DROP TYPE` | 149 ns | 133 ns | 336 ns | 177 ns |

Uniquery-only results:

| Statement | Build | Build + compile |
|---|---:|---:|
| `MERGE` | 3.770 µs | 4.654 µs |
| `CREATE VIEW` | 1.316 µs | 2.185 µs |
| `DROP VIEW` | 70 ns | 213 ns |
| `REFRESH MATERIALIZED VIEW` | 70 ns | 206 ns |
| `CREATE SCHEMA` | 24 ns | 132 ns |
| `DROP SCHEMA` | 24 ns | 106 ns |

Before measuring, each compared pair is checked to produce the same bound values and the same SQL, ignoring letter case, identifier quotes, parentheses, spacing and the order of a column's `DEFAULT` and `NOT NULL`. One difference in work remains: Uniquery parses dotted names such as `"u.id"` at run time, while SeaQuery is given `("u", "id")`.

Run the benchmarks yourself with `cargo bench`.
