//! Value operation nodes.
//!
//! Each concrete node and each source union lives in its own file.

mod default_insert_value_node;
mod default_value_node;
mod primitive_value_list_node;
mod sql_value;
mod value_list_node;
mod value_node;

// Node-specific traversal implementations.
pub use self::{
    default_insert_value_node::DefaultInsertValueNode,
    default_value_node::DefaultValueNode,
    primitive_value_list_node::PrimitiveValueListNode,
    sql_value::SqlValue,
    value_list_node::ValueListNode,
    value_node::{ValueNode, val},
};
pub(crate) use self::{
    default_insert_value_node::walk_default_insert_value, default_value_node::walk_default_value,
    primitive_value_list_node::walk_primitive_value_list, value_list_node::walk_value_list,
    value_node::walk_value,
};
