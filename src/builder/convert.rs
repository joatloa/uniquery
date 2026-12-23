//! Conversions from Rust values and names into [`Expr`].

use super::expr::{Expr, table};
use crate::node::{
    ColumnNode, IdentifierNode, ReferenceColumnNode, ReferenceNode, SchemableIdentifierNode,
    SqlValue, TableNode, ValueNode,
};

/// One expression where a bare string names a **column**.
///
/// `"age"` and `"person.age"` are column references. Use [`val`](super::expr::val)
/// for a string value.
pub trait IntoColumn {
    /// Converts into an expression.
    fn into_column(self) -> Expr;
}

/// One expression where a bare string is a **bound value**.
///
/// `Some(x)` and `None::<T>` work. A bare `None` cannot be inferred; use
/// [`null`].
///
/// `u8`, `u64`, `usize`, `u128` and `i128` are not accepted:
///
/// ```compile_fail
/// uniquery::builder::expr::col("a").eq(1u64);
/// ```
/// ```compile_fail
/// uniquery::builder::expr::col("a").eq(None);
/// ```
pub trait IntoValue {
    /// Converts into an expression.
    fn into_value(self) -> Expr;
}

/// One table source: a name such as `"schema.table"`, an aliased table, or a
/// subquery.
pub trait IntoTable {
    /// Converts into an expression.
    fn into_table(self) -> Expr;
}

/// A list of [`IntoColumn`] items: one item, a tuple, an array or a `Vec`.
pub trait IntoColumns {
    /// Converts into a list of expressions.
    fn into_columns(self) -> Vec<Expr>;
}

/// A list of [`IntoValue`] items: one item, a tuple, an array or a `Vec`.
///
/// `Vec<u8>` and `&[u8]` are a single bytes value, not a list.
pub trait IntoValues {
    /// Converts into a list of expressions.
    fn into_values(self) -> Vec<Expr>;
}

/// A list of [`IntoTable`] items: one item, a tuple, an array or a `Vec`.
pub trait IntoTables {
    /// Converts into a list of expressions.
    fn into_tables(self) -> Vec<Expr>;
}

// -------------------- Expressions and names --------------------

impl IntoColumn for Expr {
    fn into_column(self) -> Expr {
        self
    }
}
impl IntoValue for Expr {
    fn into_value(self) -> Expr {
        self
    }
}
impl IntoTable for Expr {
    fn into_table(self) -> Expr {
        self
    }
}
impl IntoTable for TableNode {
    fn into_table(self) -> Expr {
        Expr(self.into())
    }
}

fn identifier(name: impl Into<String>) -> IdentifierNode {
    IdentifierNode { name: name.into() }
}

fn reference(name: &str) -> ReferenceNode {
    let mut parts = name.split('.').collect::<Vec<_>>();
    let column = parts.pop().unwrap_or_default();
    let table = if parts.is_empty() {
        None
    } else {
        Some(TableNode {
            table: SchemableIdentifierNode {
                schema: (parts.len() > 1).then(|| identifier(parts.remove(0))),
                identifier: identifier(parts.join(".")),
            },
        })
    };
    ReferenceNode {
        column: ReferenceColumnNode::Column(ColumnNode {
            column: identifier(column),
        }),
        table,
    }
}

macro_rules! names {
    ($($ty:ty),+) => {
        $(
            impl IntoColumn for $ty {
                fn into_column(self) -> Expr {
                    Expr(reference(AsRef::<str>::as_ref(&self)).into())
                }
            }

            impl IntoTable for $ty {
                fn into_table(self) -> Expr {
                    Expr(table(AsRef::<str>::as_ref(&self)).into())
                }
            }
        )+
    };
}

names!(&str, String, &String);

impl From<&str> for TableNode {
    fn from(name: &str) -> Self {
        table(name)
    }
}

impl From<String> for TableNode {
    fn from(name: String) -> Self {
        table(name)
    }
}

impl From<&String> for TableNode {
    fn from(name: &String) -> Self {
        table(name)
    }
}

// -------------------- Values --------------------

impl IntoValue for SqlValue {
    fn into_value(self) -> Expr {
        Expr(ValueNode::from(self).into())
    }
}

macro_rules! value {
    ($ty:ty, $convert:expr) => {
        impl IntoValue for $ty {
            fn into_value(self) -> Expr {
                let value: SqlValue = ($convert)(self);
                Expr(ValueNode::from(value).into())
            }
        }
    };
}
value!(bool, SqlValue::Bool);
value!(i8, |value: i8| SqlValue::Int(value as i64));
value!(i16, |value: i16| SqlValue::Int(value as i64));
value!(i32, |value: i32| SqlValue::Int(value as i64));
value!(i64, SqlValue::Int);
value!(u16, |value: u16| SqlValue::Int(value as i64));
value!(u32, |value: u32| SqlValue::Int(value as i64));
value!(f32, |value: f32| SqlValue::Float(value as f64));
value!(f64, SqlValue::Float);
value!(&str, |value: &str| SqlValue::Text(value.to_owned()));
value!(String, SqlValue::Text);
value!(Vec<u8>, SqlValue::Bytes);
value!(&[u8], |value: &[u8]| SqlValue::Bytes(value.to_vec()));
#[cfg(feature = "decimal")]
value!(rust_decimal::Decimal, SqlValue::Decimal);
#[cfg(feature = "uuid")]
value!(uuid::Uuid, SqlValue::Uuid);
#[cfg(feature = "json")]
value!(serde_json::Value, SqlValue::Json);
#[cfg(feature = "chrono")]
value!(chrono::NaiveDate, SqlValue::Date);
#[cfg(feature = "chrono")]
value!(chrono::NaiveTime, SqlValue::Time);
#[cfg(feature = "chrono")]
value!(chrono::NaiveDateTime, SqlValue::Timestamp);
#[cfg(feature = "chrono")]
value!(chrono::DateTime<chrono::Utc>, SqlValue::TimestampTz);

impl IntoValue for &String {
    fn into_value(self) -> Expr {
        self.as_str().into_value()
    }
}

impl<T: IntoValue> IntoValue for Option<T> {
    fn into_value(self) -> Expr {
        self.map_or_else(null, IntoValue::into_value)
    }
}

/// SQL `NULL`, bound as a parameter.
///
/// ```
/// use uniquery::builder::{convert::null, expr::col};
/// let condition = col("deleted_at").eq(null());
/// # let _ = condition;
/// ```
pub fn null() -> Expr {
    SqlValue::Null.into_value()
}

// -------------------- Lists --------------------

macro_rules! tuple {
    ($list:ident, $method:ident, $one:ident, $conv:ident; $($t:ident $i:tt),+) => {
        impl<$($t: $one),+> $list for ($($t,)+) {
            fn $method(self) -> Vec<Expr> {
                vec![$(self.$i.$conv()),+]
            }
        }
    };
}

macro_rules! lists {
    ($list:ident, $method:ident, $one:ident, $conv:ident) => {
        impl<T: $one> $list for T {
            fn $method(self) -> Vec<Expr> {
                vec![self.$conv()]
            }
        }
        impl<T: $one> $list for Vec<T> {
            fn $method(self) -> Vec<Expr> {
                self.into_iter().map($one::$conv).collect()
            }
        }
        impl<T: $one, const N: usize> $list for [T; N] {
            fn $method(self) -> Vec<Expr> {
                self.into_iter().map($one::$conv).collect()
            }
        }
        tuple!($list, $method, $one, $conv; A 0);
        tuple!($list, $method, $one, $conv; A 0, B 1);
        tuple!($list, $method, $one, $conv; A 0, B 1, C 2);
        tuple!($list, $method, $one, $conv; A 0, B 1, C 2, D 3);
        tuple!($list, $method, $one, $conv; A 0, B 1, C 2, D 3, E 4);
        tuple!($list, $method, $one, $conv; A 0, B 1, C 2, D 3, E 4, F 5);
        tuple!($list, $method, $one, $conv; A 0, B 1, C 2, D 3, E 4, F 5, G 6);
        tuple!($list, $method, $one, $conv; A 0, B 1, C 2, D 3, E 4, F 5, G 6, H 7);
        tuple!($list, $method, $one, $conv; A 0, B 1, C 2, D 3, E 4, F 5, G 6, H 7, I 8);
        tuple!($list, $method, $one, $conv; A 0, B 1, C 2, D 3, E 4, F 5, G 6, H 7, I 8, J 9);
        tuple!($list, $method, $one, $conv; A 0, B 1, C 2, D 3, E 4, F 5, G 6, H 7, I 8, J 9, K 10);
        tuple!($list, $method, $one, $conv; A 0, B 1, C 2, D 3, E 4, F 5, G 6, H 7, I 8, J 9, K 10, L 11);
        tuple!($list, $method, $one, $conv; A 0, B 1, C 2, D 3, E 4, F 5, G 6, H 7, I 8, J 9, K 10, L 11, M 12);
        tuple!($list, $method, $one, $conv; A 0, B 1, C 2, D 3, E 4, F 5, G 6, H 7, I 8, J 9, K 10, L 11, M 12, N 13);
        tuple!($list, $method, $one, $conv; A 0, B 1, C 2, D 3, E 4, F 5, G 6, H 7, I 8, J 9, K 10, L 11, M 12, N 13, O 14);
        tuple!($list, $method, $one, $conv; A 0, B 1, C 2, D 3, E 4, F 5, G 6, H 7, I 8, J 9, K 10, L 11, M 12, N 13, O 14, P 15);
    };
}
lists!(IntoColumns, into_columns, IntoColumn, into_column);
lists!(IntoValues, into_values, IntoValue, into_value);
lists!(IntoTables, into_tables, IntoTable, into_table);
