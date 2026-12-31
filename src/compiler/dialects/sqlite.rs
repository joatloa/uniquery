use std::borrow::Cow;

use super::super::{Dialect, shared::foreign_action, sql::impl_default_sql_dialect};
use crate::node::{
    visitor::{OperationNodeWalk, VisitControl, walk_node_at},
    *,
};

#[derive(Default)]
pub struct SqliteDialect {
    sql: String,
    parameters: Vec<SqlValue>,
    error: Option<String>,
    inline_depth: usize,
    /// Addresses of the bound values, when they are to be moved, not cloned.
    taken: Option<Vec<usize>>,
}

impl_default_sql_dialect! {
    SqliteDialect,
    kind: crate::compiler::DialectKind::Sqlite,
    dialect: {
        fn wraps_default_expressions(&self) -> bool { true }
        fn left_identifier_wrapper(&self) -> &'static str { "\"" }
        fn right_identifier_wrapper(&self) -> &'static str { "\"" }
        fn parameter_placeholder(&self) -> String { "?".into() }
        fn append_placeholder(&mut self) { self.append("?"); }
        fn auto_increment(&self) -> &'static str { "AUTOINCREMENT" }
        fn default_insert_value(&self) -> &'static str { "NULL" }
        fn left_explain_options_wrapper(&self) -> &'static str { "" }
        fn right_explain_options_wrapper(&self) -> &'static str { "" }
        fn set_operand_open(&self) -> &'static str { "SELECT * FROM (" }
        fn intersect_groups(&self, _operations: &[SetOperationNode]) -> Vec<usize> { Vec::new() }
    },
    visitor: {
        fn visit_default_insert_value(&mut self, _node: &DefaultInsertValueNode) -> VisitControl {
            self.append("NULL");
            VisitControl::SkipChildren
        }

        fn visit_or_action(&mut self, node: &OrActionNode) -> VisitControl {
            self.append("OR ");
            self.append_uppercase(&node.action);
            VisitControl::SkipChildren
        }
    }
}
