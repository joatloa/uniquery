//! Json operation nodes.
//!
//! Each concrete node and each source union lives in its own file.

mod json_operator_chain_node;
mod json_path_leg_node;
mod json_path_leg_type;
mod json_path_leg_value;
mod json_path_node;
mod json_reference_node;
mod json_traversal_node;

// Node-specific traversal implementations.
pub(crate) use self::json_operator_chain_node::walk_json_operator_chain;
pub use self::{
    json_operator_chain_node::JSONOperatorChainNode, json_path_leg_node::JSONPathLegNode,
    json_path_leg_type::JsonPathLegType, json_path_leg_value::JsonPathLegValue,
    json_path_node::JSONPathNode, json_reference_node::JSONReferenceNode,
    json_traversal_node::JsonTraversalNode,
};
pub(crate) use self::{
    json_path_leg_node::walk_json_path_leg, json_path_node::walk_json_path,
    json_reference_node::walk_json_reference, json_traversal_node::walk_json_traversal,
};
