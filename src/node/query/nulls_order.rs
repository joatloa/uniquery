//! Null ordering options referenced by order-by item nodes.

/// Mirrors Kysely's `'first' | 'last'` union for `OrderByItemNode.nulls`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum NullsOrder {
    First,
    Last,
}
