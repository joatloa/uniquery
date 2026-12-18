//! Set operators referenced by set-operation nodes.

/// Mirrors Kysely's `SetOperator` union.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum SetOperator {
    Union,
    Intersect,
    Except,
}
