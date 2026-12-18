//! Identifier operation nodes.
//!
//! Each concrete node and each source union lives in its own file.

mod identifier_node;
mod schemable_identifier_node;

pub use self::identifier_node::IdentifierNode;
pub use self::schemable_identifier_node::SchemableIdentifierNode;

// Node-specific traversal implementations.
pub(crate) use self::identifier_node::walk_identifier;
pub(crate) use self::schemable_identifier_node::walk_schemable_identifier;
