//! Expressions, and the types for the positions where only one kind fits.

use super::{
    convert::{IntoExpr, IntoValue, IntoValues},
    expression::JSONPathBuilder,
    query::Select,
};
use crate::node::*;

// -------------------- Operator Methods --------------------

/// Operators shared by every type that is a scalar or boolean expression. They
/// are inherent methods, so no trait needs importing.
macro_rules! operators {
    ([$($generics:tt)*] $ty:ty) => {
        #[allow(clippy::should_implement_trait)]
        impl<$($generics)*> $ty {
            fn into_operand(self) -> $crate::node::OperationNode {
                $crate::builder::expr::Expr::from(self).0
            }

            /// `self = right`.
            pub fn eq(self, right: impl $crate::builder::convert::IntoValue) -> $crate::builder::expr::Expr {
                $crate::builder::expr::binary(self.into_operand(), $crate::node::Operator::Eq, $crate::builder::convert::IntoValue::into_value(right).0)
            }
            /// `self <> right`.
            pub fn ne(self, right: impl $crate::builder::convert::IntoValue) -> $crate::builder::expr::Expr {
                $crate::builder::expr::binary(self.into_operand(), $crate::node::Operator::NotEqAngle, $crate::builder::convert::IntoValue::into_value(right).0)
            }
            /// `self > right`.
            pub fn gt(self, right: impl $crate::builder::convert::IntoValue) -> $crate::builder::expr::Expr {
                $crate::builder::expr::binary(self.into_operand(), $crate::node::Operator::Gt, $crate::builder::convert::IntoValue::into_value(right).0)
            }
            /// `self >= right`.
            pub fn gte(self, right: impl $crate::builder::convert::IntoValue) -> $crate::builder::expr::Expr {
                $crate::builder::expr::binary(self.into_operand(), $crate::node::Operator::Gte, $crate::builder::convert::IntoValue::into_value(right).0)
            }
            /// `self < right`.
            pub fn lt(self, right: impl $crate::builder::convert::IntoValue) -> $crate::builder::expr::Expr {
                $crate::builder::expr::binary(self.into_operand(), $crate::node::Operator::Lt, $crate::builder::convert::IntoValue::into_value(right).0)
            }
            /// `self <= right`.
            pub fn lte(self, right: impl $crate::builder::convert::IntoValue) -> $crate::builder::expr::Expr {
                $crate::builder::expr::binary(self.into_operand(), $crate::node::Operator::Lte, $crate::builder::convert::IntoValue::into_value(right).0)
            }
            /// `self LIKE right`.
            pub fn like(self, right: impl $crate::builder::convert::IntoValue) -> $crate::builder::expr::Expr {
                $crate::builder::expr::binary(self.into_operand(), $crate::node::Operator::Like, $crate::builder::convert::IntoValue::into_value(right).0)
            }
            /// `self NOT LIKE right`.
            pub fn not_like(self, right: impl $crate::builder::convert::IntoValue) -> $crate::builder::expr::Expr {
                $crate::builder::expr::binary(self.into_operand(), $crate::node::Operator::NotLike, $crate::builder::convert::IntoValue::into_value(right).0)
            }
            /// `self ILIKE right`.
            pub fn ilike(self, right: impl $crate::builder::convert::IntoValue) -> $crate::builder::expr::Expr {
                $crate::builder::expr::binary(self.into_operand(), $crate::node::Operator::ILike, $crate::builder::convert::IntoValue::into_value(right).0)
            }
            /// `self NOT ILIKE right`.
            pub fn not_ilike(self, right: impl $crate::builder::convert::IntoValue) -> $crate::builder::expr::Expr {
                $crate::builder::expr::binary(self.into_operand(), $crate::node::Operator::NotILike, $crate::builder::convert::IntoValue::into_value(right).0)
            }
            /// `self + right`.
            pub fn add(self, right: impl $crate::builder::convert::IntoValue) -> $crate::builder::expr::Expr {
                $crate::builder::expr::binary(self.into_operand(), $crate::node::Operator::Add, $crate::builder::convert::IntoValue::into_value(right).0)
            }
            /// `self - right`.
            pub fn sub(self, right: impl $crate::builder::convert::IntoValue) -> $crate::builder::expr::Expr {
                $crate::builder::expr::binary(self.into_operand(), $crate::node::Operator::Sub, $crate::builder::convert::IntoValue::into_value(right).0)
            }
            /// `self * right`.
            pub fn mul(self, right: impl $crate::builder::convert::IntoValue) -> $crate::builder::expr::Expr {
                $crate::builder::expr::binary(self.into_operand(), $crate::node::Operator::Mul, $crate::builder::convert::IntoValue::into_value(right).0)
            }
            /// `self / right`.
            pub fn div(self, right: impl $crate::builder::convert::IntoValue) -> $crate::builder::expr::Expr {
                $crate::builder::expr::binary(self.into_operand(), $crate::node::Operator::Div, $crate::builder::convert::IntoValue::into_value(right).0)
            }
            /// `self % right`.
            pub fn rem(self, right: impl $crate::builder::convert::IntoValue) -> $crate::builder::expr::Expr {
                $crate::builder::expr::binary(self.into_operand(), $crate::node::Operator::Mod, $crate::builder::convert::IntoValue::into_value(right).0)
            }
            /// `self || right`, or `concat(self, right)` on MySQL.
            pub fn concat(self, right: impl $crate::builder::convert::IntoValue) -> $crate::builder::expr::Expr {
                $crate::builder::expr::binary(self.into_operand(), $crate::node::Operator::Concat, $crate::builder::convert::IntoValue::into_value(right).0)
            }
            /// `self IS DISTINCT FROM right`.
            pub fn is_distinct_from(self, right: impl $crate::builder::convert::IntoValue) -> $crate::builder::expr::Expr {
                $crate::builder::expr::binary(self.into_operand(), $crate::node::Operator::IsDistinctFrom, $crate::builder::convert::IntoValue::into_value(right).0)
            }
            /// `self IS NOT DISTINCT FROM right`.
            pub fn is_not_distinct_from(self, right: impl $crate::builder::convert::IntoValue) -> $crate::builder::expr::Expr {
                $crate::builder::expr::binary(self.into_operand(), $crate::node::Operator::IsNotDistinctFrom, $crate::builder::convert::IntoValue::into_value(right).0)
            }

            /// `self <operator> right`, for operators without their own method.
            pub fn op(
                self,
                operator: $crate::node::Operator,
                right: impl $crate::builder::convert::IntoValue,
            ) -> $crate::builder::expr::Expr {
                let right = $crate::builder::convert::IntoValue::into_value(right).0;
                $crate::builder::expr::binary(self.into_operand(), operator, right)
            }

            /// `self IN (values)`. An empty list is always false. A subquery
            /// works too.
            pub fn in_(
                self,
                values: impl $crate::builder::convert::IntoValues,
            ) -> $crate::builder::expr::Expr {
                let values = $crate::builder::convert::IntoValues::into_values(values);
                $crate::builder::expr::membership(self.into_operand(), false, values)
            }

            /// `self NOT IN (values)`. An empty list is always true.
            pub fn not_in(
                self,
                values: impl $crate::builder::convert::IntoValues,
            ) -> $crate::builder::expr::Expr {
                let values = $crate::builder::convert::IntoValues::into_values(values);
                $crate::builder::expr::membership(self.into_operand(), true, values)
            }

            /// `self BETWEEN low AND high`.
            pub fn between(
                self,
                low: impl $crate::builder::convert::IntoValue,
                high: impl $crate::builder::convert::IntoValue,
            ) -> $crate::builder::expr::Expr {
                let low = $crate::builder::convert::IntoValue::into_value(low);
                let high = $crate::builder::convert::IntoValue::into_value(high);
                $crate::builder::expr::range(
                    self.into_operand(),
                    $crate::node::Operator::Between,
                    low,
                    high,
                )
            }

            /// `NOT (self BETWEEN low AND high)`.
            pub fn not_between(
                self,
                low: impl $crate::builder::convert::IntoValue,
                high: impl $crate::builder::convert::IntoValue,
            ) -> $crate::builder::expr::Expr {
                self.between(low, high).not()
            }

            /// `self IS NULL`.
            pub fn is_null(self) -> $crate::builder::expr::Expr {
                $crate::builder::expr::null_test(self.into_operand(), $crate::node::Operator::Is)
            }

            /// `self IS NOT NULL`.
            pub fn is_not_null(self) -> $crate::builder::expr::Expr {
                $crate::builder::expr::null_test(self.into_operand(), $crate::node::Operator::IsNot)
            }

            /// `self AND other`.
            pub fn and(
                self,
                other: impl Into<$crate::builder::expr::Expr>,
            ) -> $crate::builder::expr::Expr {
                $crate::builder::expr::Expr($crate::builder::expr::and_into(
                    Some(self.into_operand()),
                    other.into(),
                ))
            }

            /// `(self OR other)`. The result is always parenthesized.
            pub fn or(
                self,
                other: impl Into<$crate::builder::expr::Expr>,
            ) -> $crate::builder::expr::Expr {
                $crate::builder::expr::either(self.into_operand(), other.into())
            }

            /// `NOT self`.
            pub fn not(self) -> $crate::builder::expr::Expr {
                $crate::builder::expr::negation(self.into_operand())
            }

            /// `self AS alias`, for `select` and `returning`.
            pub fn as_(self, alias: impl Into<String>) -> $crate::builder::expr::Aliased {
                $crate::builder::expr::Aliased::new(self.into_operand(), alias)
            }

            /// Orders ascending. For `order_by`.
            pub fn asc(self) -> $crate::builder::expr::SortKey {
                $crate::builder::expr::SortKey::new(self.into_operand()).asc()
            }

            /// Orders descending. For `order_by`.
            pub fn desc(self) -> $crate::builder::expr::SortKey {
                $crate::builder::expr::SortKey::new(self.into_operand()).desc()
            }

            /// `NULLS FIRST`. For `order_by`. Not supported by MySQL.
            pub fn nulls_first(self) -> $crate::builder::expr::SortKey {
                $crate::builder::expr::SortKey::new(self.into_operand()).nulls_first()
            }

            /// `NULLS LAST`. For `order_by`. Not supported by MySQL.
            pub fn nulls_last(self) -> $crate::builder::expr::SortKey {
                $crate::builder::expr::SortKey::new(self.into_operand()).nulls_last()
            }

            /// `COLLATE name`. For `order_by`.
            pub fn collate(self, collation: impl Into<String>) -> $crate::builder::expr::SortKey {
                $crate::builder::expr::SortKey::new(self.into_operand()).collate(collation)
            }
        }
    };
}

/// What the builders that can stand as a value get besides `Expr::from`:
/// aliasing and ordering. Comparisons and arithmetic live on `Expr` only.
macro_rules! aliasing {
    ([$($generics:tt)*] $ty:ty) => {
        impl<$($generics)*> $ty {
            /// `self AS alias`, for `select` and `returning`.
            pub fn as_(self, alias: impl Into<String>) -> $crate::builder::expr::Aliased {
                $crate::builder::expr::Expr::from(self).as_(alias)
            }

            /// Orders ascending. For `order_by`.
            pub fn asc(self) -> $crate::builder::expr::SortKey {
                $crate::builder::expr::Expr::from(self).asc()
            }

            /// Orders descending. For `order_by`.
            pub fn desc(self) -> $crate::builder::expr::SortKey {
                $crate::builder::expr::Expr::from(self).desc()
            }
        }
    };
}

// -------------------- Expressions --------------------

/// A scalar or boolean SQL expression.
///
/// Comparisons take [`IntoValue`], so a bare string is a bound value and
/// [`col`] is needed to compare two columns:
///
/// ```
/// use uniquery::builder::expr::col;
/// let bound = col("name").eq("name"); // "name" = $1
/// let columns = col("a.id").eq(col("b.id")); // "a"."id" = "b"."id"
/// # let _ = (bound, columns);
/// ```
///
/// Raw nodes convert with `Expr::from(node)`.
#[derive(Debug, Clone, PartialEq)]
pub struct Expr(pub(crate) OperationNode);

// -------------------- Constructors --------------------

/// A column reference. `"table.column"` and `"schema.table.column"` work.
///
/// ```
/// let age = uniquery::builder::expr::col("person.age");
/// # let _ = age;
/// ```
pub fn col(name: impl IntoExpr) -> Expr {
    name.into_expr()
}

/// A bound value.
///
/// ```
/// let name = uniquery::builder::expr::val("Ada");
/// # let _ = name;
/// ```
pub fn val(value: impl IntoValue) -> Expr {
    value.into_value()
}

/// Parses `name` or `schema.name`. Anything with more parts becomes an empty
/// identifier, which `compile_query` rejects, so that no part is ever dropped.
pub(crate) fn schemable_name(name: &str) -> SchemableIdentifierNode {
    let identifier = |name: &str| IdentifierNode {
        name: name.to_owned(),
    };
    let parts = name.split('.').collect::<Vec<_>>();
    let (schema, name) = match parts[..] {
        [name] => (None, name),
        [schema, name] if !schema.is_empty() => (Some(identifier(schema)), name),
        _ => (None, ""),
    };
    SchemableIdentifierNode {
        schema,
        identifier: identifier(name),
    }
}

/// A table reference. Qualified names such as `public.users` are supported.
///
/// ```
/// use uniquery::builder::expr::table;
/// let users = table("public.users").as_("u");
/// # let _ = users;
/// ```
pub fn table(name: impl AsRef<str>) -> TableNode {
    TableNode {
        table: schemable_name(name.as_ref()),
    }
}

/// `*`, for `select` and `returning`. For `"table".*` use
/// [`TableNode::all`].
///
/// ```
/// use uniquery::builder::expr::all;
/// let star = all();
/// # let _ = star;
/// ```
pub fn all() -> Star {
    Star(ReferenceNode {
        column: ReferenceColumnNode::SelectAll(SelectAllNode),
        table: None,
    })
}

/// `CAST(expression AS data_type)`.
///
/// ```
/// use uniquery::builder::expr::{cast, val};
/// use uniquery::node::ColumnDataType;
/// let at = cast(val("2026-01-02 03:04:05"), ColumnDataType::Timestamp);
/// # let _ = at;
/// ```
pub fn cast(expression: impl Into<Expr>, data_type: ColumnDataType) -> Expr {
    Expr(
        CastNode {
            expression: Box::new(expression.into().0),
            data_type: Box::new(DataTypeNode { data_type }.into()),
        }
        .into(),
    )
}

// -------------------- Precedence and Grouping --------------------

/// How tightly a node binds. Atoms bind tightest.
fn precedence(node: &OperationNode) -> u8 {
    use Operator::*;
    match node {
        // Raw SQL has unknown structure.
        OperationNode::RawNode(_) => 0,
        OperationNode::OrNode(_) => 1,
        OperationNode::AndNode(_) => 2,
        OperationNode::UnaryOperationNode(unary) if is_operator(&unary.operator, Not) => 3,
        OperationNode::BinaryOperationNode(binary) => match operator_of(&binary.operator) {
            Some(Add | Sub) => 6,
            Some(Mul | Div | Mod) => 7,
            // Their relative order differs between dialects.
            Some(Concat | BitAnd | BitOr | BitXor | Shl | Shr | Pow | JsonGet | JsonGetText) => 5,
            _ => 4,
        },
        _ => u8::MAX,
    }
}

fn operator_of(node: &OperationNode) -> Option<Operator> {
    match node {
        OperationNode::OperatorNode(node) => Some(node.operator),
        _ => None,
    }
}

fn is_operator(node: &OperationNode, operator: Operator) -> bool {
    operator_of(node) == Some(operator)
}

pub(crate) fn binary(left: OperationNode, operator: Operator, right: OperationNode) -> Expr {
    let level = precedence(&OperationNode::from(BinaryOperationNode {
        left_operand: Box::new(null_literal()),
        operator: Box::new(OperatorNode { operator }.into()),
        right_operand: Box::new(null_literal()),
    }));
    // Only arithmetic is safely left-associative.
    let left_level = precedence(&left);
    let left = if left_level < level || (left_level == level && level < 6) {
        parens(left)
    } else {
        left
    };
    // The `AND` of `BETWEEN low AND high` is part of the operator.
    let between = matches!(operator, Operator::Between | Operator::BetweenSymmetric);
    let right = if !between && precedence(&right) <= level {
        parens(right)
    } else {
        right
    };
    Expr(
        BinaryOperationNode {
            left_operand: Box::new(left),
            operator: Box::new(OperatorNode { operator }.into()),
            right_operand: Box::new(right),
        }
        .into(),
    )
}

fn null_literal() -> OperationNode {
    ValueNode {
        value: SqlValue::Null,
        immediate: Some(true),
    }
    .into()
}

fn parens(node: OperationNode) -> OperationNode {
    ParensNode {
        node: Box::new(node),
    }
    .into()
}

/// Parenthesizes `OR`, and raw SQL of unknown structure, so it can safely sit
/// next to `AND`.
fn grouped(node: OperationNode) -> OperationNode {
    match node {
        OperationNode::OrNode(_) | OperationNode::RawNode(_) => parens(node),
        other => other,
    }
}

fn group_raw(node: OperationNode) -> OperationNode {
    match node {
        OperationNode::RawNode(_) => parens(node),
        other => other,
    }
}

/// Appends `condition` to an optional clause with `AND`.
pub(crate) fn and_into(existing: Option<OperationNode>, condition: Expr) -> OperationNode {
    match existing {
        None => condition.0,
        Some(left) => AndNode {
            left: Box::new(grouped(left)),
            right: Box::new(grouped(condition.0)),
        }
        .into(),
    }
}

pub(crate) fn add_where(filter: &mut Option<WhereNode>, condition: impl Into<Expr>) {
    let existing = filter.take().map(|node| *node.filter);
    *filter = Some(WhereNode {
        filter: Box::new(and_into(existing, condition.into())),
    });
}

pub(crate) fn membership(left: OperationNode, negated: bool, values: Vec<Expr>) -> Expr {
    let mut values: Vec<OperationNode> = values.into_iter().map(|e| e.0).collect();
    if values.is_empty() {
        return Expr(
            ValueNode {
                value: SqlValue::Bool(negated),
                immediate: Some(true),
            }
            .into(),
        );
    }
    // A lone subquery already has its own parentheses.
    let subquery = values.len() == 1
        && matches!(&values[0], OperationNode::ParensNode(p)
            if matches!(*p.node, OperationNode::SelectQueryNode(_)));
    let right = if subquery {
        values.remove(0)
    } else {
        ValueListNode { values }.into()
    };
    let operator = if negated {
        Operator::NotIn
    } else {
        Operator::In
    };
    binary(left, operator, right)
}

pub(crate) fn range(left: OperationNode, operator: Operator, low: Expr, high: Expr) -> Expr {
    // Bounds tighter than a comparison, so `AND` stays unambiguous.
    let bound = |node: OperationNode| {
        if precedence(&node) <= 4 {
            parens(node)
        } else {
            node
        }
    };
    let bounds = AndNode {
        left: Box::new(bound(low.0)),
        right: Box::new(bound(high.0)),
    };
    binary(left, operator, bounds.into())
}

pub(crate) fn null_test(left: OperationNode, operator: Operator) -> Expr {
    binary(left, operator, null_literal())
}

pub(crate) fn either(left: OperationNode, right: Expr) -> Expr {
    Expr(parens(
        OrNode {
            left: Box::new(group_raw(left)),
            right: Box::new(group_raw(right.0)),
        }
        .into(),
    ))
}

fn unary(operator: Operator, operand: OperationNode) -> Expr {
    Expr(
        UnaryOperationNode {
            operator: Box::new(OperatorNode { operator }.into()),
            operand: Box::new(operand),
        }
        .into(),
    )
}

pub(crate) fn negation(node: OperationNode) -> Expr {
    let operand = match node {
        node @ (OperationNode::AndNode(_)
        | OperationNode::OrNode(_)
        | OperationNode::RawNode(_)) => parens(node),
        node => node,
    };
    unary(Operator::Not, operand)
}

// -------------------- Free-standing Operators and Raw SQL --------------------

/// `-expression`.
pub fn neg(expression: impl Into<Expr>) -> Expr {
    let node = expression.into().0;
    let atom = precedence(&node) == u8::MAX
        && !matches!(node, OperationNode::UnaryOperationNode(_))
        // `--` would start a comment.
        && !matches!(&node, OperationNode::ValueNode(v) if v.immediate == Some(true));
    let operand = if atom { node } else { parens(node) };
    unary(Operator::Sub, operand)
}

/// `EXISTS (query)`.
pub fn exists(query: Select) -> Expr {
    unary(Operator::Exists, Expr::from(query).0)
}

/// `NOT EXISTS (query)`.
pub fn not_exists(query: Select) -> Expr {
    unary(Operator::NotExists, Expr::from(query).0)
}

/// A row value, `(a, b)`. Strings are bound values; use [`col`] for columns.
///
/// ```
/// use uniquery::builder::expr::{col, tuple};
/// let keyset = tuple((col("score"), col("id"))).gt(tuple((10, 42)));
/// # let _ = keyset;
/// ```
pub fn tuple(values: impl IntoValues) -> Expr {
    Expr(
        TupleNode {
            values: values.into_values().into_iter().map(|e| e.0).collect(),
        }
        .into(),
    )
}

/// A literal written into the SQL text rather than bound.
pub fn lit(value: impl IntoValue) -> Expr {
    match value.into_value().0 {
        OperationNode::ValueNode(mut node) => {
            node.immediate = Some(true);
            Expr(node.into())
        }
        other => Expr(other),
    }
}

/// Raw SQL with one `{}` per argument. The text is emitted verbatim, so never
/// build it from user input; pass user data as arguments, which are bound.
///
/// A mismatch between placeholders and arguments is a compile error.
///
/// ```
/// use uniquery::builder::expr::{col, sql};
/// let e = sql("{} @@ plainto_tsquery({})", (col("body"), "rust"));
/// # let _ = e;
/// ```
pub fn sql(text: &str, arguments: impl IntoValues) -> Expr {
    let mut fragments: Vec<String> = text.split("{}").map(str::to_owned).collect();
    let mut parameters: Vec<OperationNode> =
        arguments.into_values().into_iter().map(|e| e.0).collect();
    if fragments.len() != parameters.len() + 1 {
        // An empty name, which `compile_query` rejects.
        fragments = vec![String::new(), String::new()];
        parameters = vec![
            IdentifierNode {
                name: String::new(),
            }
            .into(),
        ];
    }
    Expr(
        RawNode {
            sql_fragments: fragments,
            parameters,
        }
        .into(),
    )
}

// -------------------- Aliases, Star and Sort Keys --------------------

impl TableNode {
    /// `"table".*`, for `select` and `returning`.
    ///
    /// ```
    /// use uniquery::builder::expr::table;
    /// let star = table("users").all();
    /// # let _ = star;
    /// ```
    pub fn all(self) -> Star {
        Star(ReferenceNode {
            column: ReferenceColumnNode::SelectAll(SelectAllNode),
            table: Some(self),
        })
    }

    /// `"table" AS "alias"`, for `from`, `using` and joins.
    ///
    /// ```
    /// use uniquery::builder::expr::table;
    /// let users = table("users").as_("u");
    /// # let _ = users;
    /// ```
    pub fn as_(self, alias: impl Into<String>) -> Aliased {
        Aliased::new(self.into(), alias)
    }
}

/// An expression with a name. Usable in `select`, `returning` and, for tables
/// and subqueries, in `from` and joins.
///
/// It is not an expression, so it cannot be compared:
///
/// ```compile_fail
/// use uniquery::builder::expr::col;
/// col("a").as_("b").eq(1);
/// ```
#[derive(Debug, Clone, PartialEq)]
pub struct Aliased(pub(crate) AliasNode);

impl Aliased {
    pub(crate) fn new(node: OperationNode, alias: impl Into<String>) -> Self {
        Self(AliasNode {
            node: Box::new(node),
            alias: Box::new(IdentifierNode { name: alias.into() }.into()),
        })
    }
}

impl From<Aliased> for OperationNode {
    fn from(aliased: Aliased) -> Self {
        aliased.0.into()
    }
}

/// `*` or `"table".*`, for `select` and `returning`.
#[derive(Debug, Clone, PartialEq)]
pub struct Star(pub(crate) ReferenceNode);

impl From<Star> for OperationNode {
    fn from(star: Star) -> Self {
        star.0.into()
    }
}

/// One `ORDER BY` item. It is not an expression, so it cannot be used in a
/// condition or a selection:
///
/// ```compile_fail
/// use uniquery::builder::{Select, expr::col};
/// Select::from("t").select(col("a").desc());
/// ```
#[derive(Debug, Clone, PartialEq)]
pub struct SortKey(pub(crate) OrderByItemNode);

impl SortKey {
    pub(crate) fn new(node: OperationNode) -> Self {
        Self(OrderByItemNode {
            order_by: Box::new(node),
            direction: None,
            nulls: None,
            collation: None,
        })
    }

    fn direction(mut self, keyword: &str) -> Self {
        let raw = RawNode {
            sql_fragments: vec![keyword.into()],
            parameters: Vec::new(),
        };
        self.0.direction = Some(Box::new(raw.into()));
        self
    }

    /// Orders ascending.
    pub fn asc(self) -> Self {
        self.direction("ASC")
    }

    /// Orders descending.
    pub fn desc(self) -> Self {
        self.direction("DESC")
    }

    /// `NULLS FIRST`. Not supported by MySQL.
    pub fn nulls_first(mut self) -> Self {
        self.0.nulls = Some(NullsOrder::First);
        self
    }

    /// `NULLS LAST`. Not supported by MySQL.
    pub fn nulls_last(mut self) -> Self {
        self.0.nulls = Some(NullsOrder::Last);
        self
    }

    /// `COLLATE name`.
    pub fn collate(mut self, collation: impl Into<String>) -> Self {
        self.0.collation = Some(CollateNode {
            collation: IdentifierNode {
                name: collation.into(),
            },
        });
        self
    }
}

impl From<SortKey> for OperationNode {
    fn from(key: SortKey) -> Self {
        key.0.into()
    }
}

operators!([] Expr);

// -------------------- Expr Methods --------------------

impl Expr {
    // ----- Windows

    /// Turns a function call into a window function call. On anything else
    /// the query does not compile.
    pub fn over(self, over: impl Into<OverNode>) -> Expr {
        let over = Some(over.into());
        match self.0 {
            OperationNode::FunctionNode(function) => Expr(
                AggregateFunctionNode {
                    func: function.func,
                    aggregated: function.arguments,
                    distinct: None,
                    order_by: None,
                    within_group: None,
                    filter: None,
                    over,
                }
                .into(),
            ),
            OperationNode::AggregateFunctionNode(mut function) => {
                function.over = over;
                Expr(function.into())
            }
            // An empty name, which `compile_query` rejects.
            _ => Expr(table("").into()),
        }
    }

    // ----- JSON

    /// `column->key` chain (PostgreSQL, SQLite 3.38+). Follow with `key`/`at`.
    pub fn json_get(self) -> JSONPathBuilder {
        self.json_chain(Operator::JsonGet)
    }

    /// Like `json_get`, with `->>` on the last step (returns text).
    pub fn json_get_text(self) -> JSONPathBuilder {
        self.json_chain(Operator::JsonGetText)
    }

    /// `column->'$.path'` (MySQL, SQLite 3.38+).
    pub fn json_extract(self) -> JSONPathBuilder {
        self.json_path(Operator::JsonGet)
    }

    /// `column->>'$.path'` (MySQL, SQLite 3.38+).
    pub fn json_extract_text(self) -> JSONPathBuilder {
        self.json_path(Operator::JsonGetText)
    }

    fn json_chain(self, operator: Operator) -> JSONPathBuilder {
        self.json(JsonTraversalNode::OperatorChain(JSONOperatorChainNode {
            operator: OperatorNode { operator },
            values: Vec::new(),
        }))
    }

    fn json_path(self, operator: Operator) -> JSONPathBuilder {
        self.json(JsonTraversalNode::Path(JSONPathNode {
            in_operator: Some(OperatorNode { operator }),
            path_legs: Vec::new(),
        }))
    }

    fn json(self, traversal: JsonTraversalNode) -> JSONPathBuilder {
        let reference = match self.0 {
            OperationNode::ReferenceNode(reference) => reference,
            // Not a column: an empty name, which `compile_query` rejects.
            _ => ReferenceNode {
                column: ReferenceColumnNode::Column(ColumnNode {
                    column: IdentifierNode {
                        name: String::new(),
                    },
                }),
                table: None,
            },
        };
        JSONPathBuilder::new(JSONReferenceNode {
            reference,
            traversal,
        })
    }

    // ----- Internal Conversions

    pub(crate) fn into_selection_node(self) -> SelectionNode {
        let selection = match self.0 {
            OperationNode::SelectionNode(node) => return node,
            OperationNode::ReferenceNode(node) => SelectionExpressionNode::Reference(node),
            OperationNode::ColumnNode(node) => SelectionExpressionNode::Column(node),
            OperationNode::AliasNode(node) => SelectionExpressionNode::Alias(node),
            other => SelectionExpressionNode::Expression(Box::new(other)),
        };
        SelectionNode { selection }
    }

    /// The bare column name. Anything else becomes an empty name, which
    /// `compile_query` rejects.
    pub(crate) fn into_column_name(self) -> ColumnNode {
        match self.0 {
            OperationNode::ColumnNode(node) => node,
            OperationNode::ReferenceNode(ReferenceNode {
                column: ReferenceColumnNode::Column(node),
                table: None,
            }) => node,
            _ => ColumnNode {
                column: IdentifierNode {
                    name: String::new(),
                },
            },
        }
    }
}

// -------------------- Conversions --------------------

impl From<OperationNode> for Expr {
    fn from(node: OperationNode) -> Self {
        Self(node)
    }
}

impl From<RawNode> for Expr {
    fn from(node: RawNode) -> Self {
        Self(node.into())
    }
}

impl From<Expr> for OperationNode {
    fn from(expr: Expr) -> Self {
        expr.0
    }
}
