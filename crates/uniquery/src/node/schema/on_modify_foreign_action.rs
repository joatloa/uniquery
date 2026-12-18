//! Foreign-key modification actions referenced by references and foreign-key constraint nodes.

/// Mirrors Kysely's `OnModifyForeignAction` union.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum OnModifyForeignAction {
    Cascade,
    NoAction,
    Restrict,
    SetDefault,
    SetNull,
}
