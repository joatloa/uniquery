//! Common operation nodes.
//!
//! Each concrete node and each source union lives in its own file.

mod alias_node;
mod list_node;
mod raw_node;

// Node-specific traversal implementations.
pub(crate) use self::alias_node::walk_alias;
pub use self::{alias_node::AliasNode, list_node::ListNode, raw_node::RawNode};
pub(crate) use self::{list_node::walk_list, raw_node::walk_raw};
