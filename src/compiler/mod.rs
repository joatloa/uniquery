//! Turns a syntax tree into SQL for PostgreSQL, MySQL or SQLite.
//!
//! [`PostgresDialect`], [`MysqlDialect`] and [`SqliteDialect`] implement
//! [`SqlCompiler`]. The result is a [`CompiledQuery`]: the SQL text and its
//! parameters, in placeholder order. Statements are rendered for the selected
//! dialect and the database validates unsupported or invalid SQL. A
//! [`CompileError`] is reserved for safety checks, compiler limitations and
//! constructs that cannot be represented faithfully.
//!
//! Query builders have a `compile` method. Any tree can also be compiled
//! directly:
//!
//! ```
//! use uniquery::builder::{Select, col};
//! use uniquery::compiler::{MysqlDialect, SqlCompiler};
//! use uniquery::node::OperationNode;
//!
//! let tree: OperationNode = Select::from("users")
//!     .select("id")
//!     .where_(col("age").gte(18))
//!     .into();
//! let compiled = MysqlDialect::compile_query(&tree)?;
//! assert_eq!(compiled.sql, "SELECT `id` FROM `users` WHERE `age` >= ?");
//! # Ok::<(), uniquery::compiler::CompileError>(())
//! ```
//!
//! When the database is only known at run time, use [`DialectKind`].
//!
//! To add a dialect, implement [`Dialect`] and
//! [`OperationNodeVisitor`](crate::node::visitor::OperationNodeVisitor) for its
//! state type, then set [`SqlCompiler::State`] to that type in the
//! [`SqlCompiler`] implementation.
//!
//! The shared implementation follows the semantics of Kysely's
//! `DefaultQueryCompiler`.

pub mod dialects;
mod error;
mod kind;
mod shared;
mod sql;
mod strict;

pub use dialects::{MysqlDialect, PostgresDialect, SqliteDialect};
pub use error::{BindError, CompileError};
pub use kind::DialectKind;
pub use shared::{CompiledQuery, CompiledQueryTemplate, Dialect, SqlCompiler};
