//! A dialect chosen at run time.

use super::{
    CompileError, CompiledQuery, MysqlDialect, PostgresDialect, SqlCompiler, SqliteDialect,
};
use crate::node::visitor::OperationNodeWalk;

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
}
