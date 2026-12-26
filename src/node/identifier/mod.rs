//! Identifier operation nodes.
//!
//! Each concrete node and each source union lives in its own file.

mod identifier_node;
mod schemable_identifier_node;

// Node-specific traversal implementations.
pub use self::{
    identifier_node::IdentifierNode, schemable_identifier_node::SchemableIdentifierNode,
};
