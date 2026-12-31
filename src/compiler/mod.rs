//! Turns a syntax tree into SQL for PostgreSQL, MySQL or SQLite.
//!
//! [`PostgresDialect`], [`MysqlDialect`] and [`SqliteDialect`] implement
//! [`SqlCompiler`]. The result is a [`CompiledQuery`]: the SQL text and its
//! parameters, in placeholder order. A [`CompileError`] means that the dialect
//! does not have a clause, or that the tree is malformed or cannot be
//! represented. Everything else is validated by the database.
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
mod support;

pub use dialects::{MysqlDialect, PostgresDialect, SqliteDialect};
pub use error::{BindError, CompileError};
pub use kind::DialectKind;
pub use shared::{CompiledQuery, CompiledQueryTemplate, Dialect, SqlCompiler};
