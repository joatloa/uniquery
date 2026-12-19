//! Reference operation nodes.
//!
//! Each concrete node and each source union lives in its own file.

mod column_node;
mod reference_column_node;
mod reference_node;
mod simple_reference_expression_node;
mod table_node;

// Node-specific traversal implementations.
pub use self::{
    column_node::ColumnNode,
    reference_column_node::ReferenceColumnNode,
    reference_node::{ReferenceNode, col},
    simple_reference_expression_node::SimpleReferenceExpressionNode,
    table_node::{TableNode, table},
};
pub(crate) use self::{
    column_node::walk_column, reference_column_node::walk_reference_column,
    reference_node::walk_reference,
    simple_reference_expression_node::walk_simple_reference_expression, table_node::walk_table,
};
