//! Fluent builders for queries, schema statements and expressions.
//!
//! - Queries: [`Select`], [`Insert`], [`Update`], [`Delete`] and [`Merge`].
//! - Schema: [`CreateTable`], [`AlterTable`], [`DropTable`], and builders for
//!   indexes, views, types and schemas.
//! - Expressions: [`Expr`], started with [`col`] for a column, [`val`] for a
//!   bound value, or a function such as [`count`] or [`case`].
//!
//! Builder methods take and return the builder, so calls chain. A finished
//! builder converts into an [`OperationNode`](crate::node::OperationNode), and
//! a [`Select`] can be used wherever an expression or a table is expected.
//!
//! ```
//! use uniquery::builder::*;
//!
//! let banned = Select::from("bans").select("user_id");
//! let query = Delete::from("sessions")
//!     .where_(col("user_id").in_(banned))
//!     .returning("id");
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
