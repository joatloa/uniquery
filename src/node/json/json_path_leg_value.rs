//! Values carried by JSON path legs.

/// A value stored in a JSON path leg.
///
/// Mirrors TypeScript's `string | number` for `JSONPathLegNode.value`.
#[derive(Debug, Clone, PartialEq)]
pub enum JsonPathLegValue {
    String(String),
    Number(f64),
}
