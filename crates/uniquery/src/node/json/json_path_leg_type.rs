//! JSON path leg types referenced by JSON path leg nodes.

/// Mirrors Kysely's `JSONPathLegType` union.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum JsonPathLegType {
    Member,
    ArrayLocation,
}
