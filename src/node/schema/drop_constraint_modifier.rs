//! Constraint drop modifiers referenced by drop-constraint nodes.

/// Mirrors Kysely's `'cascade' | 'restrict'` union for
/// `DropConstraintNode.modifier`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum DropConstraintModifier {
    Cascade,
    Restrict,
}
