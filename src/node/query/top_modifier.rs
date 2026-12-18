//! Top modifiers referenced by top nodes.

/// Mirrors Kysely's `TopModifier` union.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum TopModifier {
    Percent,
    WithTies,
    PercentWithTies,
}
