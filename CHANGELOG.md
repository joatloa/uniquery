# Changelog

## 0.3.0

### Added

- `DialectKind`, to choose the dialect at run time, and `compile_with` on every statement builder.
- `DialectKind::compile_strict`, which rejects clauses that the database does not have, such as `RETURNING` for MySQL. The error names the clause and the dialect.
- `DialectKind::compile_owned`, which moves the bound values out of the query instead of cloning them.
- `compile` and `compile_with` on the schema builders, such as `CreateTable` and `AlterTable`.
- Conversions into `SqlValue` for `u64`, `usize`, optional values and the types behind the features. `SqlValue::UInt` holds large unsigned numbers without truncating them. `u8` converts with `SqlValue::from`.

### Fixed

- `Merge::modifier` put no space before the first modifier, which made the SQL invalid.

### Performance

- Compiling allocates less: identifiers and placeholders are written directly into the output.
