use std::borrow::Cow;

use super::super::{Dialect, shared::foreign_action, sql::impl_default_sql_dialect};
use crate::node::{
    visitor::{OperationNodeWalk, VisitControl, walk_node_at},
    *,
};

#[derive(Default)]
pub struct MysqlDialect {
    sql: String,
    parameters: Vec<SqlValue>,
    error: Option<String>,
    inline_depth: usize,
    /// Addresses of the bound values, when they are to be moved, not cloned.
    taken: Option<Vec<usize>>,
}

impl_default_sql_dialect! {
    MysqlDialect,
    kind: crate::compiler::DialectKind::Mysql,
    dialect: {
        fn wraps_default_expressions(&self) -> bool { true }
        fn left_identifier_wrapper(&self) -> &'static str { "`" }
        fn right_identifier_wrapper(&self) -> &'static str { "`" }
        fn parameter_placeholder(&self) -> String { "?".into() }
        fn append_placeholder(&mut self) { self.append("?"); }
        fn left_explain_options_wrapper(&self) -> &'static str { "" }
        fn right_explain_options_wrapper(&self) -> &'static str { "" }
        fn explain_option_assignment(&self) -> &'static str { "=" }
        fn explain_options_delimiter(&self) -> &'static str { " " }
        fn sanitize_string_literal(&self, value: &str) -> String {
            value.replace('\\', "\\\\").replace('\'', "''")
        }
    },
    visitor: {
        /// `||` means `OR` in MySQL's default mode, so text is joined with `concat`.
        fn visit_binary_operation(&mut self, node: &BinaryOperationNode) -> VisitControl {
            if is_concat(node) {
                self.append("concat(");
                self.emit_op(without_parens(&node.left_operand));
                self.append(", ");
                self.emit_op(without_parens(&node.right_operand));
                self.append(")");
            } else {
                self.emit_op(&node.left_operand);
                self.append(" ");
                self.emit_op(&node.operator);
                self.append(" ");
                self.emit_op(&node.right_operand);
            }
            VisitControl::SkipChildren
        }

        fn visit_create_index(&mut self, node: &CreateIndexNode) -> VisitControl {
            self.append("CREATE ");
            if node.unique == Some(true) { self.append("UNIQUE "); }
            self.append("INDEX ");
            if node.if_not_exists == Some(true) { self.append("IF NOT EXISTS "); }
            self.emit(&node.name);
            if let Some(using) = &node.using { self.append(" USING "); self.emit(using); }
            if let Some(table) = &node.table { self.append(" ON "); self.emit(table); }
            if let Some(columns) = &node.columns {
                self.append(" (");
                self.inline_depth += 1;
                for (index, column) in columns.iter().enumerate() {
                    if index > 0 { self.append(", "); }
                    match column {
                        OperationNode::OrderByItemNode(item) => {
                            let wrap = !matches!(
                                item.order_by.as_ref(),
                                OperationNode::ReferenceNode(_)
                                    | OperationNode::ColumnNode(_)
                                    | OperationNode::ParensNode(_)
                                    | OperationNode::RawNode(_)
                            );
                            if wrap { self.append("("); }
                            self.emit_op(&item.order_by);
                            if wrap { self.append(")"); }
                            if let Some(direction) = &item.direction {
                                self.append(" ");
                                self.emit_op(direction);
                            }
                            if let Some(collation) = &item.collation {
                                self.append(" ");
                                self.emit(collation);
                            }
                            if let Some(nulls) = item.nulls {
                                self.append(match nulls {
                                    NullsOrder::First => " NULLS FIRST",
                                    NullsOrder::Last => " NULLS LAST",
                                });
                            }
                        }
                        OperationNode::FunctionNode(_) | OperationNode::BinaryOperationNode(_) => {
                            self.append("(");
                            self.emit_op(column);
                            self.append(")");
                        }
                        _ => self.emit_op(column),
                    }
                }
                self.inline_depth -= 1;
                self.append(")");
            }
            if node.nulls_not_distinct == Some(true) { self.append(" NULLS NOT DISTINCT"); }
            if let Some(where_clause) = &node.where_clause {
                self.append(" ");
                self.inline_depth += 1;
                self.emit(where_clause);
                self.inline_depth -= 1;
            }
            VisitControl::SkipChildren
        }
    }
}

// -------------------- Concatenation --------------------

fn is_concat(node: &BinaryOperationNode) -> bool {
    matches!(
        node.operator.as_ref(),
        OperationNode::OperatorNode(OperatorNode {
            operator: Operator::Concat
        })
    )
}

/// Arguments of a function need no parentheses, except around a subquery.
fn without_parens(node: &OperationNode) -> &OperationNode {
    match node {
        OperationNode::ParensNode(parens)
            if matches!(*parens.node, OperationNode::BinaryOperationNode(_)) =>
        {
            &parens.node
        }
        other => other,
    }
}
