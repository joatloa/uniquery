//! Select modifiers referenced by select-modifier nodes.

/// Mirrors Kysely's `SelectModifier` union.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum SelectModifier {
    ForUpdate,
    ForNoKeyUpdate,
    ForShare,
    ForKeyShare,
    NoWait,
    SkipLocked,
    Distinct,
}
