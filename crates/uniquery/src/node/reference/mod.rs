//! Reference operation nodes.
//!
//! Each concrete node and each source union lives in its own file.

mod column_node;
mod reference_column_node;
mod reference_node;
mod simple_reference_expression_node;
mod table_node;

pub use self::column_node::ColumnNode;
pub use self::reference_column_node::ReferenceColumnNode;
pub use self::reference_node::ReferenceNode;
pub use self::simple_reference_expression_node::SimpleReferenceExpressionNode;
pub use self::table_node::TableNode;

// Node-specific traversal implementations.
pub(crate) use self::column_node::walk_column;
pub(crate) use self::reference_column_node::walk_reference_column;
pub(crate) use self::reference_node::walk_reference;
pub(crate) use self::simple_reference_expression_node::walk_simple_reference_expression;
pub(crate) use self::table_node::walk_table;
