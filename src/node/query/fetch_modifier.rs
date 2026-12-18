//! Fetch modifiers referenced by fetch nodes.

/// Mirrors Kysely's `FetchModifier` union.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum FetchModifier {
    Only,
    WithTies,
}
