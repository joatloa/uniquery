//! Query and expression builders for constructing Uniquery operation nodes.
//!
//! This module provides a fluent API for building SQL queries and expressions
//! without manually constructing operation nodes. Builders expose methods for
//! configuring query clauses, expressions, and nested operations, and can be
//! converted into [`OperationNode`] values for compilation.
//!
//! Builders are organized into three groups:
//! - [`common`]: Shared builders and utilities used across queries and expressions.
//! - [`expression`]: Builders for SQL expressions, such as functions, operators,
//!   and CASE expressions.
//! - [`query`]: Builders for SELECT, INSERT, UPDATE, DELETE, and other SQL statements.
//!
//! # Example
//! ```rust,ignore
//! let query: OperationNode = SelectQueryBuilder::new()
//!     .select_many(["id", "name"])
//!     .from("users")
//!     .where_(col("active").eq(true))
//!     .into();
//! ```

mod common;
mod expression;
mod query;

pub use common::*;
pub use expression::*;
pub use query::*;
