//! Explain formats referenced by explain nodes.

/// Mirrors Kysely's `ExplainFormat` union.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ExplainFormat {
    Text,
    Xml,
    Json,
    Yaml,
    Traditional,
    Tree,
}
