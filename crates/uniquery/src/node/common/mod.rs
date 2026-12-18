//! Common operation nodes.
//!
//! Each concrete node and each source union lives in its own file.

mod alias_node;
mod list_node;
mod raw_node;

pub use self::alias_node::AliasNode;
pub use self::list_node::ListNode;
pub use self::raw_node::RawNode;

// Node-specific traversal implementations.
pub(crate) use self::alias_node::walk_alias;
pub(crate) use self::list_node::walk_list;
pub(crate) use self::raw_node::walk_raw;
