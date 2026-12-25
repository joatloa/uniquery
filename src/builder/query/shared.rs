//! The work behind methods that several statements have.

use crate::{builder::convert::*, node::*};

pub(super) fn push_order_by(order_by: &mut Option<OrderByNode>, items: impl IntoSortKeys) {
    order_by
        .get_or_insert_with(|| OrderByNode { items: Vec::new() })
        .items
        .extend(items.into_sort_keys().into_iter().map(|key| key.0));
}

pub(super) fn limit_node(rows: impl IntoValue) -> LimitNode {
    LimitNode {
        limit: Box::new(rows.into_value().into()),
    }
}

pub(super) fn push_returning(
    returning: &mut Option<ReturningNode>,
    selections: impl IntoSelections,
) {
    returning
        .get_or_insert_with(|| ReturningNode {
            selections: Vec::new(),
        })
        .selections
        .extend(selections.into_selections());
}

pub(super) fn push_end_modifier(
    modifiers: &mut Option<Vec<OperationNode>>,
    sql: impl Into<String>,
) {
    let raw = RawNode {
        sql_fragments: vec![sql.into()],
        parameters: Vec::new(),
    };
    modifiers.get_or_insert_with(Vec::new).push(raw.into());
}

/// The statement's `EXPLAIN` clause, added if it has none.
pub(super) fn explain_node(explain: &mut Option<ExplainNode>) -> &mut ExplainNode {
    explain.get_or_insert_with(|| ExplainNode {
        format: None,
        options: None,
    })
}

/// The `ANALYZE` option of `EXPLAIN`.
pub(super) fn analyze() -> Box<OperationNode> {
    let analyze = RawNode {
        sql_fragments: vec!["ANALYZE".into()],
        parameters: Vec::new(),
    };
    Box::new(analyze.into())
}
