//! SQL values carried by value nodes.

/// A value stored in a [`crate::node::ValueNode`] or
/// [`crate::node::PrimitiveValueListNode`].
///
/// Bound parameters are scalar, driver-independent values. Feature-gated
/// variants carry strongly typed values for databases and drivers that support
/// them; decimal, UUID, date/time, and JSON values can also be stored as text
/// when a backend has no native variant.
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub enum SqlValue {
    Null,
    Bool(bool),
    Int(i64),
    Float(f64),
    Text(String),
    Bytes(Vec<u8>),
    #[cfg(feature = "decimal")]
    Decimal(rust_decimal::Decimal),
    #[cfg(feature = "uuid")]
    Uuid(uuid::Uuid),
    #[cfg(feature = "json")]
    Json(serde_json::Value),
    #[cfg(feature = "chrono")]
    Date(chrono::NaiveDate),
    #[cfg(feature = "chrono")]
    Time(chrono::NaiveTime),
    #[cfg(feature = "chrono")]
    Timestamp(chrono::NaiveDateTime),
    #[cfg(feature = "chrono")]
    TimestampTz(chrono::DateTime<chrono::Utc>),
}
