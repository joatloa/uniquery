//! A dialect chosen at run time.

use super::{
    CompileError, CompiledQuery, MysqlDialect, PostgresDialect, SqlCompiler, SqliteDialect, strict,
};
use crate::node::{OperationNode, visitor::OperationNodeWalk};

// -------------------- Dialect Kind --------------------

/// One of the built-in dialects, as a value.
///
/// Use it when the database is only known at run time, such as from a
/// connection URL. When it is known at compile time, `compile::<D>()` is
/// simpler.
///
/// ```
/// use uniquery::{Select, compiler::DialectKind, node::OperationNode};
///
/// let tree: OperationNode = Select::from("users").select("id").into();
/// let compiled = DialectKind::Mysql.compile(&tree)?;
/// assert_eq!(compiled.sql, "SELECT `id` FROM `users`");
/// # Ok::<(), uniquery::compiler::CompileError>(())
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum DialectKind {
    /// [`PostgresDialect`].
    Postgres,
    /// [`MysqlDialect`].
    Mysql,
    /// [`SqliteDialect`].
    Sqlite,
}

impl DialectKind {
    /// Compiles a tree with this dialect.
    ///
    /// # Errors
    ///
    /// As [`SqlCompiler::compile_query`].
    pub fn compile(self, root: &impl OperationNodeWalk) -> Result<CompiledQuery, CompileError> {
        match self {
            Self::Postgres => PostgresDialect::compile_query(root),
            Self::Mysql => MysqlDialect::compile_query(root),
            Self::Sqlite => SqliteDialect::compile_query(root),
        }
    }

    /// Compiles a tree that is not needed afterwards, moving the bound values
    /// out of it instead of cloning them.
    ///
    /// # Errors
    ///
    /// As [`SqlCompiler::compile_query`].
    pub fn compile_owned(
        self,
        root: impl Into<OperationNode>,
    ) -> Result<CompiledQuery, CompileError> {
        let root = root.into();
        match self {
            Self::Postgres => PostgresDialect::compile_query_owned(root),
            Self::Mysql => MysqlDialect::compile_query_owned(root),
            Self::Sqlite => SqliteDialect::compile_query_owned(root),
        }
    }

    /// Like [`compile`](Self::compile), but rejects clauses this dialect does
    /// not have instead of leaving them for the database to reject.
    ///
    /// Use it in tests of queries that have to run on several databases:
    ///
    /// ```
    /// use uniquery::{Insert, compiler::DialectKind};
    ///
    /// let query = Insert::into("users").columns("name").values("Ada").returning("id").build();
    /// assert!(DialectKind::Sqlite.compile_strict(&query).is_ok());
    ///
    /// let error = DialectKind::Mysql.compile_strict(&query).unwrap_err();
    /// assert_eq!(error.to_string(), "RETURNING is not supported by MySQL");
    /// ```
    ///
    /// It covers whole clauses and statements: `RETURNING`, `ON CONFLICT`,
    /// `ON DUPLICATE KEY`, `DISTINCT ON`, `MERGE`, `FULL JOIN`, `LATERAL`,
    /// `APPLY`, `FETCH`, `TOP`, `OUTPUT`, row locks, schemas, types and
    /// materialized views. Raw SQL, functions, operators and data types are not
    /// checked, and neither is the version of the database.
    ///
    /// # Errors
    ///
    /// Names the first unsupported clause and the dialect. Otherwise as
    /// [`SqlCompiler::compile_query`].
    pub fn compile_strict(
        self,
        root: &impl OperationNodeWalk,
    ) -> Result<CompiledQuery, CompileError> {
        strict::check(self, root)?;
        self.compile(root)
    }
}
