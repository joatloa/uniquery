//! Shared helpers for the integration tests.
#![allow(dead_code)]

use uniquery::node::{transformer::OperationNodeTransformer, *};

// -------------------- Node Helpers --------------------

/// Builds an identifier node for `name`.
pub fn test_identifier(name: &str) -> IdentifierNode {
    IdentifierNode {
        name: name.to_string(),
    }
}

/// Builds a column node for `name`.
pub fn test_col(name: &str) -> ColumnNode {
    ColumnNode {
        column: test_identifier(name),
    }
}

/// Builds a table node for `name`.
pub fn test_table(name: &str) -> TableNode {
    TableNode {
        table: SchemableIdentifierNode {
            schema: None,
            identifier: test_identifier(name),
        },
    }
}

/// Builds a reference node for `name` against table `t`.
pub fn test_reference(name: &str) -> ReferenceNode {
    ReferenceNode {
        column: ReferenceColumnNode::Column(test_col(name)),
        table: Some(test_table("t")),
    }
}

/// Builds a value node for `value`.
pub fn test_value(value: SqlValue) -> ValueNode {
    ValueNode {
        value,
        immediate: None,
    }
}

/// Builds a raw node containing a single SQL fragment.
pub fn test_raw(sql: &str) -> RawNode {
    RawNode {
        sql_fragments: vec![sql.to_string()],
        parameters: vec![],
    }
}

// -------------------- Query Helpers --------------------

/// Builds a select query with all optional fields absent.
pub fn test_select_query() -> SelectQueryNode {
    SelectQueryNode {
        from: None,
        selections: None,
        distinct_on: None,
        joins: None,
        group_by: None,
        order_by: None,
        filter: None,
        front_modifiers: None,
        end_modifiers: None,
        limit: None,
        offset: None,
        with: None,
        having: None,
        explain: None,
        set_operations: None,
        fetch: None,
        top: None,
    }
}

// -------------------- Transformer Helpers --------------------

/// Transformer that returns every node unchanged.
pub struct IdentityTransformer;

impl OperationNodeTransformer for IdentityTransformer {}
