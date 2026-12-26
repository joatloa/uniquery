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
}

impl_default_sql_dialect! {
    PostgresDialect,
    dialect: {
        fn bytes_literal(&self, bytes: &[u8]) -> String {
            format!("'\\x{}'", hex(bytes))
        }
    },
    visitor: {}
}
