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

macro_rules! from {
    ($($ty:ty => $variant:expr),+ $(,)?) => {$(
        impl From<$ty> for SqlValue {
            fn from(value: $ty) -> Self {
                ($variant)(value)
            }
        }
    )+};
}

from!(
    bool => SqlValue::Bool,
    i8 => |v: i8| SqlValue::Int(v.into()),
    i16 => |v: i16| SqlValue::Int(v.into()),
    i32 => |v: i32| SqlValue::Int(v.into()),
    i64 => SqlValue::Int,
    u16 => |v: u16| SqlValue::Int(v.into()),
    u32 => |v: u32| SqlValue::Int(v.into()),
    f32 => |v: f32| SqlValue::Float(v.into()),
    f64 => SqlValue::Float,
    String => SqlValue::Text,
    Vec<u8> => SqlValue::Bytes,
);

#[cfg(feature = "decimal")]
from!(rust_decimal::Decimal => SqlValue::Decimal);
#[cfg(feature = "uuid")]
from!(uuid::Uuid => SqlValue::Uuid);
#[cfg(feature = "json")]
from!(serde_json::Value => SqlValue::Json);
#[cfg(feature = "chrono")]
from!(
    chrono::NaiveDate => SqlValue::Date,
    chrono::NaiveTime => SqlValue::Time,
    chrono::NaiveDateTime => SqlValue::Timestamp,
    chrono::DateTime<chrono::Utc> => SqlValue::TimestampTz,
);

impl From<&str> for SqlValue {
    fn from(value: &str) -> Self {
        SqlValue::Text(value.to_owned())
    }
}

impl From<&String> for SqlValue {
    fn from(value: &String) -> Self {
        SqlValue::Text(value.clone())
    }
}

impl From<&[u8]> for SqlValue {
    fn from(value: &[u8]) -> Self {
        SqlValue::Bytes(value.to_vec())
    }
}

/// `None` is [`SqlValue::Null`].
///
/// ```
/// use uniquery::node::SqlValue;
///
/// assert_eq!(SqlValue::from(Some(1)), SqlValue::Int(1));
/// assert_eq!(SqlValue::from(None::<&str>), SqlValue::Null);
/// ```
impl<T: Into<SqlValue>> From<Option<T>> for SqlValue {
    fn from(value: Option<T>) -> Self {
        value.map_or(SqlValue::Null, Into::into)
    }
}
