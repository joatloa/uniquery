use std::borrow::Cow;

use super::super::{
    Dialect,
    shared::{foreign_action, hex},
    sql::impl_default_sql_dialect,
};
use crate::node::{
    visitor::{OperationNodeWalk, VisitControl, walk_node_at},
    *,
};

#[derive(Default)]
pub struct PostgresDialect {
    sql: String,
    parameters: Vec<SqlValue>,
    error: Option<String>,
    inline_depth: usize,
    /// Addresses of the bound values, when they are to be moved, not cloned.
    taken: Option<Vec<usize>>,
}

impl_default_sql_dialect! {
    PostgresDialect,
    kind: crate::compiler::DialectKind::Postgres,
    dialect: {
        fn append_placeholder(&mut self) {
            use std::fmt::Write;

            // Writing to a `String` cannot fail.
            let _ = write!(self.sql, "${}", self.parameters.len());
        }
        fn bytes_literal(&self, bytes: &[u8]) -> String {
            format!("'\\x{}'", hex(bytes))
        }
    },
    visitor: {}
}
