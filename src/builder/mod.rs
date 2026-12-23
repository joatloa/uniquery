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

pub mod convert;
pub mod expr;
mod expression;
pub mod query;
pub mod schema;

pub use convert::{IntoColumn, IntoColumns, IntoTable, IntoTables, IntoValue, IntoValues, null};
pub use expr::{Expr, all, cast, col, table, val};
pub use expression::*;
pub use query::*;
pub use schema::*;
