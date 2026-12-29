//! SQL values carried by value nodes.

// -------------------- SQL Value --------------------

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
    /// An unsigned integer, from a `u64` or `usize`. It can exceed `i64::MAX`,
    /// which not every database can store.
    UInt(u64),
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

/// Calls `$apply!` with every Rust type that has a value of its own, as
/// `type => conversion`.
///
/// Both `From<T> for SqlValue` and the builders' `IntoValue` are generated from
/// this list, so that they accept the same types.
macro_rules! with_value_types {
    ($apply:ident) => {
        $apply! {
            bool => SqlValue::Bool,
            i8 => |v: i8| SqlValue::Int(v.into()),
            i16 => |v: i16| SqlValue::Int(v.into()),
            i32 => |v: i32| SqlValue::Int(v.into()),
            i64 => SqlValue::Int,
            u16 => |v: u16| SqlValue::Int(v.into()),
            u32 => |v: u32| SqlValue::Int(v.into()),
            u64 => SqlValue::UInt,
            // Lossless: no supported platform has pointers wider than 64 bits.
            usize => |v: usize| SqlValue::UInt(v as u64),
            f32 => |v: f32| SqlValue::Float(v.into()),
            f64 => SqlValue::Float,
            String => SqlValue::Text,
            &String => |v: &String| SqlValue::Text(v.clone()),
            &str => |v: &str| SqlValue::Text(v.to_owned()),
            Vec<u8> => SqlValue::Bytes,
            &[u8] => |v: &[u8]| SqlValue::Bytes(v.to_vec()),
        }
        #[cfg(feature = "decimal")]
        $apply!(rust_decimal::Decimal => SqlValue::Decimal);
        #[cfg(feature = "uuid")]
        $apply!(uuid::Uuid => SqlValue::Uuid);
        #[cfg(feature = "json")]
        $apply!(serde_json::Value => SqlValue::Json);
        #[cfg(feature = "chrono")]
        $apply! {
            chrono::NaiveDate => SqlValue::Date,
            chrono::NaiveTime => SqlValue::Time,
            chrono::NaiveDateTime => SqlValue::Timestamp,
            chrono::DateTime<chrono::Utc> => SqlValue::TimestampTz,
        }
    };
}
pub(crate) use with_value_types;

macro_rules! from {
    ($($ty:ty => $convert:expr),+ $(,)?) => {$(
        impl From<$ty> for SqlValue {
            fn from(value: $ty) -> Self {
                ($convert)(value)
            }
        }
    )+};
}

// -------------------- Conversions --------------------

with_value_types!(from);

// Not in the list: a `Vec` of values is a list, but a `Vec<u8>` is one value, so
// `u8` cannot be a value for the builders.
from!(u8 => |v: u8| SqlValue::Int(v.into()));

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
