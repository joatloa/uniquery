//! Conversions from Rust values and names into [`Expr`].

use super::expr::{Aliased, Expr, SortKey, Star, table};
use crate::node::{
    ColumnNode, IdentifierNode, OperationNode, ReferenceColumnNode, ReferenceNode, SelectAllNode,
    SelectionExpressionNode, SelectionNode, SqlValue, TableNode, ValueNode,
};

// -------------------- Conversion traits --------------------

/// One expression where a bare string is a **name**.
///
/// `"age"` and `"person.age"` are column references. Use [`val`](super::expr::val)
/// for a string value.
pub trait IntoExpr {
    /// Converts into an expression.
    fn into_expr(self) -> Expr;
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

/// One item of `select` or `returning`: any [`IntoExpr`], an [`Aliased`] or a
/// [`Star`]. The strings `"name AS alias"` work here.
pub trait IntoSelection {
    /// Converts into a node.
    fn into_selection(self) -> SelectionNode;
}

/// One `ORDER BY` item: any [`IntoExpr`] or a [`SortKey`].
pub trait IntoSortKey {
    /// Converts into a sort key.
    fn into_sort_key(self) -> SortKey;
}

/// One table source: a name such as `"schema.table"` or `"users AS u"`, an
/// aliased table, or a subquery.
pub trait IntoTable {
    /// Converts into a node.
    fn into_table(self) -> OperationNode;
}

// -------------------- List conversion traits --------------------

/// A list of [`IntoExpr`] items: one item, a tuple, an array or a `Vec`. `()` is
/// the empty list.
pub trait IntoExprs {
    /// Converts into a list of expressions.
    fn into_exprs(self) -> Vec<Expr>;
}

/// A list of [`IntoValue`] items: one item, a tuple, an array or a `Vec`.
///
/// `Vec<u8>` and `&[u8]` are a single bytes value, not a list.
pub trait IntoValues {
    /// Converts into a list of expressions.
    fn into_values(self) -> Vec<Expr>;
}

/// A list of [`IntoSelection`] items.
pub trait IntoSelections {
    /// Converts into a list of selections.
    fn into_selections(self) -> Vec<SelectionNode>;
}

/// A list of [`IntoSortKey`] items.
pub trait IntoSortKeys {
    /// Converts into a list of sort keys.
    fn into_sort_keys(self) -> Vec<SortKey>;
}

/// A list of [`IntoTable`] items: one item, a tuple, an array or a `Vec`.
pub trait IntoTables {
    /// Converts into a list of nodes.
    fn into_tables(self) -> Vec<OperationNode>;
}

// -------------------- Expressions and names --------------------

impl IntoValue for Expr {
    fn into_value(self) -> Expr {
        self
    }
}

impl IntoSelection for Aliased {
    fn into_selection(self) -> SelectionNode {
        SelectionNode {
            selection: SelectionExpressionNode::Alias(self.0),
        }
    }
}

impl IntoSelection for Star {
    fn into_selection(self) -> SelectionNode {
        SelectionNode {
            selection: SelectionExpressionNode::Reference(self.0),
        }
    }
}

impl IntoSortKey for SortKey {
    fn into_sort_key(self) -> SortKey {
        self
    }
}

/// Makes a type that is `Into<Expr>` usable as a name, value, selection and
/// sort key.
macro_rules! expression {
    ([$($generics:tt)*] $ty:ty) => {
        impl<$($generics)*> $crate::builder::convert::IntoExpr for $ty {
            fn into_expr(self) -> $crate::builder::expr::Expr {
                self.into()
            }
        }
        impl<$($generics)*> $crate::builder::convert::IntoSelection for $ty {
            fn into_selection(self) -> $crate::node::SelectionNode {
                $crate::builder::expr::Expr::from(self).into_selection_node()
            }
        }
        impl<$($generics)*> $crate::builder::convert::IntoSortKey for $ty {
            fn into_sort_key(self) -> $crate::builder::expr::SortKey {
                $crate::builder::expr::SortKey::new($crate::builder::expr::Expr::from(self).0)
            }
        }
    };
}
expression!([] Expr);

/// Splits `"name AS alias"`.
fn split_alias(name: &str) -> (&str, Option<&str>) {
    let words = name.split_whitespace().collect::<Vec<_>>();
    match words[..] {
        [name, keyword, alias] if keyword.eq_ignore_ascii_case("as") => (name, Some(alias)),
        _ => (name, None),
    }
}

fn reference(name: &str) -> ReferenceNode {
    let (table, column) = match name.rsplit_once('.') {
        Some((table_name, column)) => (Some(table(table_name)), column),
        None => (None, name),
    };
    let column = if column == "*" {
        ReferenceColumnNode::SelectAll(SelectAllNode)
    } else {
        ReferenceColumnNode::Column(ColumnNode {
            column: IdentifierNode {
                name: column.to_owned(),
            },
        })
    };
    ReferenceNode { column, table }
}

macro_rules! names {
    ($($ty:ty),+) => {
        $(
            impl IntoExpr for $ty {
                fn into_expr(self) -> Expr {
                    Expr(reference(AsRef::<str>::as_ref(&self)).into())
                }
            }

            impl IntoSelection for $ty {
                fn into_selection(self) -> SelectionNode {
                    let (name, alias) = split_alias(AsRef::<str>::as_ref(&self));
                    let expression = Expr(reference(name).into());
                    match alias {
                        Some(alias) => Aliased::new(expression.0, alias).into_selection(),
                        None => expression.into_selection_node(),
                    }
                }
            }

            impl IntoSortKey for $ty {
                fn into_sort_key(self) -> SortKey {
                    SortKey::new(self.into_expr().0)
                }
            }
        )+
    };
}
names!(&str, String, &String);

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

// -------------------- Tables --------------------

impl IntoTable for Expr {
    fn into_table(self) -> OperationNode {
        self.0
    }
}

impl IntoTable for TableNode {
    fn into_table(self) -> OperationNode {
        self.into()
    }
}

impl IntoTable for Aliased {
    fn into_table(self) -> OperationNode {
        self.into()
    }
}

macro_rules! tables {
    ($($ty:ty),+) => {
        $(
            impl IntoTable for $ty {
                fn into_table(self) -> OperationNode {
                    let (name, alias) = split_alias(AsRef::<str>::as_ref(&self));
                    let node = OperationNode::from(table(name));
                    match alias {
                        Some(alias) => Aliased::new(node, alias).into(),
                        None => node,
                    }
                }
            }
        )+
    };
}
tables!(&str, String, &String);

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

// -------------------- List implementations --------------------

macro_rules! tuple {
    ($list:ident, $method:ident, $item:ty, $one:ident, $conv:ident; $($t:ident $i:tt),+) => {
        impl<$($t: $one),+> $list for ($($t,)+) {
            fn $method(self) -> Vec<$item> {
                vec![$(self.$i.$conv()),+]
            }
        }
    };
}

macro_rules! lists {
    ($list:ident, $method:ident, $item:ty, $one:ident, $conv:ident) => {
        impl<T: $one> $list for T {
            fn $method(self) -> Vec<$item> {
                vec![self.$conv()]
            }
        }
        impl<T: $one> $list for Vec<T> {
            fn $method(self) -> Vec<$item> {
                self.into_iter().map($one::$conv).collect()
            }
        }
        impl<T: $one, const N: usize> $list for [T; N] {
            fn $method(self) -> Vec<$item> {
                self.into_iter().map($one::$conv).collect()
            }
        }
        tuple!($list, $method, $item, $one, $conv; A 0);
        tuple!($list, $method, $item, $one, $conv; A 0, B 1);
        tuple!($list, $method, $item, $one, $conv; A 0, B 1, C 2);
        tuple!($list, $method, $item, $one, $conv; A 0, B 1, C 2, D 3);
        tuple!($list, $method, $item, $one, $conv; A 0, B 1, C 2, D 3, E 4);
        tuple!($list, $method, $item, $one, $conv; A 0, B 1, C 2, D 3, E 4, F 5);
        tuple!($list, $method, $item, $one, $conv; A 0, B 1, C 2, D 3, E 4, F 5, G 6);
        tuple!($list, $method, $item, $one, $conv; A 0, B 1, C 2, D 3, E 4, F 5, G 6, H 7);
        tuple!($list, $method, $item, $one, $conv; A 0, B 1, C 2, D 3, E 4, F 5, G 6, H 7, I 8);
        tuple!($list, $method, $item, $one, $conv; A 0, B 1, C 2, D 3, E 4, F 5, G 6, H 7, I 8, J 9);
        tuple!($list, $method, $item, $one, $conv; A 0, B 1, C 2, D 3, E 4, F 5, G 6, H 7, I 8, J 9, K 10);
        tuple!($list, $method, $item, $one, $conv; A 0, B 1, C 2, D 3, E 4, F 5, G 6, H 7, I 8, J 9, K 10, L 11);
        tuple!($list, $method, $item, $one, $conv; A 0, B 1, C 2, D 3, E 4, F 5, G 6, H 7, I 8, J 9, K 10, L 11, M 12);
        tuple!($list, $method, $item, $one, $conv; A 0, B 1, C 2, D 3, E 4, F 5, G 6, H 7, I 8, J 9, K 10, L 11, M 12, N 13);
        tuple!($list, $method, $item, $one, $conv; A 0, B 1, C 2, D 3, E 4, F 5, G 6, H 7, I 8, J 9, K 10, L 11, M 12, N 13, O 14);
        tuple!($list, $method, $item, $one, $conv; A 0, B 1, C 2, D 3, E 4, F 5, G 6, H 7, I 8, J 9, K 10, L 11, M 12, N 13, O 14, P 15);
    };
}

lists!(IntoExprs, into_exprs, Expr, IntoExpr, into_expr);
lists!(IntoValues, into_values, Expr, IntoValue, into_value);
lists!(
    IntoSelections,
    into_selections,
    SelectionNode,
    IntoSelection,
    into_selection
);
lists!(
    IntoSortKeys,
    into_sort_keys,
    SortKey,
    IntoSortKey,
    into_sort_key
);
lists!(
    IntoTables,
    into_tables,
    OperationNode,
    IntoTable,
    into_table
);

impl IntoExprs for () {
    fn into_exprs(self) -> Vec<Expr> {
        Vec::new()
    }
}

impl IntoValues for () {
    fn into_values(self) -> Vec<Expr> {
        Vec::new()
    }
}
