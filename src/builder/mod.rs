//! Fluent SQL query and expression builders.
//!
//! Query builders ([`Select`], [`Insert`], [`Update`], [`Delete`],
//! and [`Merge`]) and schema builders produce operation nodes through
//! `build()`. Expressions use the shared [`Expr`] type, with [`col`]
//! for column references and [`val`] for bound values.
//!
//! ```
//! use uniquery::{Select, col};
//! let query = Select::from("users")
//!     .select(("id", "email"))
//!     .where_(col("active").eq(true))
//!     .build();
//! # let _ = query;
//! ```

#[macro_use]
pub mod expr;
#[macro_use]
pub mod convert;
mod expression;
pub mod query;
pub mod schema;

pub use convert::{IntoExpr, IntoExprs, IntoTable, IntoTables, IntoValue, IntoValues, null};
pub use expr::{
    Aliased, Expr, SortKey, Star, all, cast, col, exists, lit, neg, not_exists, sql, table, tuple,
    val,
};
pub use expression::*;
pub use query::*;
pub use schema::*;
