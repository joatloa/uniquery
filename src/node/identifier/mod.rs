//! Identifier operation nodes.
//!
//! Each concrete node and each source union lives in its own file.

mod identifier_node;
mod schemable_identifier_node;

// Node-specific traversal implementations.
pub(crate) use self::identifier_node::walk_identifier;
pub(crate) use self::schemable_identifier_node::walk_schemable_identifier;
pub use self::{
    identifier_node::IdentifierNode, schemable_identifier_node::SchemableIdentifierNode,
};
