//! On-commit actions referenced by create-table nodes.

/// Mirrors Kysely's `OnCommitAction` union.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum OnCommitAction {
    PreserveRows,
    DeleteRows,
    Drop,
}
