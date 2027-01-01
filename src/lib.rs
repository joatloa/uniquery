//! A SQL query builder and compiler for PostgreSQL, MySQL and SQLite.
//!
//! Statements are built with a fluent API, kept as an inspectable syntax tree,
//! and compiled to SQL with the values bound as parameters. Uniquery does not
//! connect to a database: pass the SQL and parameters to your driver.
//!
//! # Example
//!
//! ```
//! use uniquery::{Select, col, compiler::PostgresDialect};
//!
//! let query = Select::from("users")
//!     .select(("id", "email"))
//!     .where_(col("active").eq(true))
//!     .order_by("id")
//!     .limit(20);
//!
//! let compiled = query.compile::<PostgresDialect>()?;
//! assert_eq!(
//!     compiled.sql,
//!     r#"SELECT "id", "email" FROM "users" WHERE "active" = $1 ORDER BY "id" LIMIT $2"#,
//! );
//! assert_eq!(compiled.parameters.len(), 2);
//! # Ok::<(), uniquery::compiler::CompileError>(())
//! ```
//!
//! # Modules
//!
//! - [`builder`]: query, schema and expression builders, also re-exported here.
//! - [`node`]: the syntax tree, with its visitor and transformer.
//! - [`compiler`]: turns a tree into SQL for a dialect.
//!
//! # Optional features
//!
//! `chrono`, `uuid`, `decimal` and `json` allow values of those types to be
//! bound as parameters. None is enabled by default.

pub mod builder;
pub mod compiler;
pub mod node;

pub use builder::{
    Aliased, AlterColumn, AlterTable, AlterType, Column, Constraint, CreateIndex, CreateSchema,
    CreateTable, CreateType, CreateView, Delete, DropConstraint, DropIndex, DropSchema, DropTable,
    DropType, DropView, Expr, Insert, Join, Matched, Merge, NotMatched, Reference,
    RefreshMaterializedView, Select, SortKey, Star, Update, agg, all, any, avg, case, case_of,
    cast, coalesce, col, count, count_all, default_value, dense_rank, exists, function, json_agg,
    lit, max, min, neg, not_exists, null, rank, row_number, sql, sum, table, to_json, tuple, val,
    window,
};

/// Compiles the examples of the README and the documentation as part of `cargo test`.
#[cfg(doctest)]
#[allow(rustdoc::invalid_codeblock_attributes)] // Docweave shows `title="..."`.
mod doctests {
    macro_rules! pages {
        ($($name:ident $path:literal)+) => {$(
            #[doc = include_str!($path)]
            struct $name;
        )+};
    }

    pages! {
        Readme "../README.md"
        FirstQuery "../docs/getting-started/first-query.md"
        NamesAndValues "../docs/getting-started/names-and-values.md"
        Dialects "../docs/guides/dialects.md"
        InspectQueries "../docs/guides/inspect-queries.md"
        RawSql "../docs/guides/raw-sql.md"
        RunQueries "../docs/guides/run-queries.md"
        Index "../docs/index.md"
        Conditions "../docs/queries/conditions.md"
        Functions "../docs/queries/functions.md"
        Insert "../docs/queries/insert.md"
        Joins "../docs/queries/joins.md"
        Json "../docs/queries/json.md"
        Merge "../docs/queries/merge.md"
        Select "../docs/queries/select.md"
        Subqueries "../docs/queries/subqueries.md"
        UpdateAndDelete "../docs/queries/update-and-delete.md"
        AlterTable "../docs/schema/alter-table.md"
        CreateTable "../docs/schema/create-table.md"
        IndexesViewsTypes "../docs/schema/indexes-views-types.md"
    }
}
