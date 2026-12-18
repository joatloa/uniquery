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

pub use self::json_operator_chain_node::JSONOperatorChainNode;
pub use self::json_path_leg_node::JSONPathLegNode;
pub use self::json_path_leg_type::JsonPathLegType;
pub use self::json_path_leg_value::JsonPathLegValue;
pub use self::json_path_node::JSONPathNode;
pub use self::json_reference_node::JSONReferenceNode;
pub use self::json_traversal_node::JsonTraversalNode;

// Node-specific traversal implementations.
pub(crate) use self::json_operator_chain_node::walk_json_operator_chain;
pub(crate) use self::json_path_leg_node::walk_json_path_leg;
pub(crate) use self::json_path_node::walk_json_path;
pub(crate) use self::json_reference_node::walk_json_reference;
pub(crate) use self::json_traversal_node::walk_json_traversal;
