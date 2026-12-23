//! The single expression type used by every builder.

use super::convert::{IntoColumn, IntoValue, IntoValues};
use crate::node::*;

/// Any SQL expression.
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

/// A column reference. `"table.column"` and `"schema.table.column"` work.
///
/// ```
/// let age = uniquery::builder::expr::col("person.age");
/// # let _ = age;
/// ```
pub fn col(name: impl IntoColumn) -> Expr {
    name.into_column()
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

/// A table reference. Qualified names such as `public.users` are supported.
///
/// ```
/// use uniquery::builder::expr::table;
/// let users = table("public.users").as_("u");
/// # let _ = users;
/// ```
pub fn table(name: impl AsRef<str>) -> TableNode {
    let mut parts = name.as_ref().split('.').collect::<Vec<_>>();
    let table = parts.pop().unwrap_or_default();
    TableNode {
        table: SchemableIdentifierNode {
            schema: parts.first().map(|part| IdentifierNode {
                name: (*part).to_owned(),
            }),
            identifier: IdentifierNode {
                name: table.to_owned(),
            },
        },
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
pub fn all() -> Expr {
    Expr(
        ReferenceNode {
            column: ReferenceColumnNode::SelectAll(SelectAllNode),
            table: None,
        }
        .into(),
    )
}

/// `CAST(expression AS data_type)`.
///
/// ```
/// use uniquery::builder::expr::{cast, val};
/// use uniquery::node::ColumnDataType;
/// let at = cast(val("2026-01-02 03:04:05"), ColumnDataType::Timestamp);
/// # let _ = at;
/// ```
pub fn cast(expression: Expr, data_type: ColumnDataType) -> Expr {
    Expr(
        CastNode {
            expression: Box::new(expression.0),
            data_type: Box::new(DataTypeNode { data_type }.into()),
        }
        .into(),
    )
}

impl TableNode {
    /// `"table".*`, for `select` and `returning`.
    ///
    /// ```
    /// use uniquery::builder::expr::Expr;
    /// use uniquery::builder::expr::table;
    /// let star: Expr = table("users").all();
    /// # let _ = star;
    /// ```
    pub fn all(self) -> Expr {
        Expr(
            ReferenceNode {
                column: ReferenceColumnNode::SelectAll(SelectAllNode),
                table: Some(self),
            }
            .into(),
        )
    }

    /// `"table" AS "alias"`, for `from`, `using` and joins.
    ///
    /// ```
    /// use uniquery::builder::expr::Expr;
    /// use uniquery::builder::expr::table;
    /// let users: Expr = table("users").as_("u");
    /// # let _ = users;
    /// ```
    pub fn as_(self, alias: impl Into<String>) -> Expr {
        Expr(self.into()).as_(alias)
    }
}

fn binary(left: OperationNode, operator: Operator, right: OperationNode) -> Expr {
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

/// Parenthesizes `OR` so it can safely sit next to `AND`.
fn grouped(node: OperationNode) -> OperationNode {
    match node {
        OperationNode::OrNode(_) => parens(node),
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

pub(crate) fn add_where(filter: &mut Option<WhereNode>, condition: Expr) {
    let existing = filter.take().map(|node| *node.filter);
    *filter = Some(WhereNode {
        filter: Box::new(and_into(existing, condition)),
    });
}

impl Expr {
    fn compare(self, operator: Operator, right: impl IntoValue) -> Expr {
        binary(self.0, operator, right.into_value().0)
    }

    /// `self = right`.
    ///
    /// ```
    /// let e = uniquery::builder::expr::col("age").eq(18);
    /// # let _ = e;
    /// ```
    pub fn eq(self, right: impl IntoValue) -> Expr {
        self.compare(Operator::Eq, right)
    }

    /// `self <> right`.
    ///
    /// ```
    /// let e = uniquery::builder::expr::col("age").ne(18);
    /// # let _ = e;
    /// ```
    pub fn ne(self, right: impl IntoValue) -> Expr {
        self.compare(Operator::NotEqAngle, right)
    }

    /// `self > right`.
    ///
    /// ```
    /// let e = uniquery::builder::expr::col("age").gt(18);
    /// # let _ = e;
    /// ```
    pub fn gt(self, right: impl IntoValue) -> Expr {
        self.compare(Operator::Gt, right)
    }

    /// `self >= right`.
    ///
    /// ```
    /// let e = uniquery::builder::expr::col("age").gte(18);
    /// # let _ = e;
    /// ```
    pub fn gte(self, right: impl IntoValue) -> Expr {
        self.compare(Operator::Gte, right)
    }

    /// `self < right`.
    ///
    /// ```
    /// let e = uniquery::builder::expr::col("age").lt(18);
    /// # let _ = e;
    /// ```
    pub fn lt(self, right: impl IntoValue) -> Expr {
        self.compare(Operator::Lt, right)
    }

    /// `self <= right`.
    ///
    /// ```
    /// let e = uniquery::builder::expr::col("age").lte(18);
    /// # let _ = e;
    /// ```
    pub fn lte(self, right: impl IntoValue) -> Expr {
        self.compare(Operator::Lte, right)
    }

    /// `self LIKE pattern`.
    ///
    /// ```
    /// let e = uniquery::builder::expr::col("name").like("A%");
    /// # let _ = e;
    /// ```
    pub fn like(self, pattern: impl IntoValue) -> Expr {
        self.compare(Operator::Like, pattern)
    }

    /// `self ILIKE pattern`. PostgreSQL only.
    ///
    /// ```
    /// let e = uniquery::builder::expr::col("name").ilike("a%");
    /// # let _ = e;
    /// ```
    pub fn ilike(self, pattern: impl IntoValue) -> Expr {
        self.compare(Operator::ILike, pattern)
    }

    /// `self <operator> right`, for operators without their own method. Which
    /// operators work depends on the dialect.
    ///
    /// ```
    /// use uniquery::builder::expr::col;
    /// use uniquery::node::Operator;
    /// let e = col("tags").op(Operator::Contains, "{a}");
    /// # let _ = e;
    /// ```
    pub fn op(self, operator: Operator, right: impl IntoValue) -> Expr {
        self.compare(operator, right)
    }

    /// `self IN (values)`. An empty list is always false. A subquery works too.
    /// Negate with [`Expr::not`].
    ///
    /// ```
    /// use uniquery::builder::expr::col;
    /// let list = col("id").in_([1, 2, 3]);
    /// # let _ = list;
    /// ```
    pub fn in_(self, values: impl IntoValues) -> Expr {
        let mut values: Vec<OperationNode> =
            values.into_values().into_iter().map(|e| e.0).collect();
        if values.is_empty() {
            return Expr(
                RawNode {
                    sql_fragments: vec!["FALSE".into()],
                    parameters: Vec::new(),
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
        binary(self.0, Operator::In, right)
    }

    /// `self IS NULL`.
    ///
    /// ```
    /// let e = uniquery::builder::expr::col("deleted_at").is_null();
    /// # let _ = e;
    /// ```
    pub fn is_null(self) -> Expr {
        binary(self.0, Operator::Is, null_literal())
    }

    /// `self IS NOT NULL`.
    ///
    /// ```
    /// let e = uniquery::builder::expr::col("deleted_at").is_not_null();
    /// # let _ = e;
    /// ```
    pub fn is_not_null(self) -> Expr {
        binary(self.0, Operator::IsNot, null_literal())
    }

    /// `self AND other`.
    ///
    /// ```
    /// use uniquery::builder::expr::col;
    /// let e = col("a").eq(1).and(col("b").eq(2));
    /// # let _ = e;
    /// ```
    pub fn and(self, other: Expr) -> Expr {
        Expr(and_into(Some(self.0), other))
    }

    /// `(self OR other)`. The result is always parenthesized.
    ///
    /// ```
    /// use uniquery::builder::expr::col;
    /// let e = col("a").eq(1).or(col("b").eq(2));
    /// # let _ = e;
    /// ```
    pub fn or(self, other: Expr) -> Expr {
        Expr(parens(
            OrNode {
                left: Box::new(self.0),
                right: Box::new(other.0),
            }
            .into(),
        ))
    }

    /// `NOT self`.
    ///
    /// ```
    /// let e = uniquery::builder::expr::col("id").in_([1, 2]).not();
    /// # let _ = e;
    /// ```
    #[allow(clippy::should_implement_trait)]
    pub fn not(self) -> Expr {
        let operand = match self.0 {
            node @ (OperationNode::AndNode(_) | OperationNode::OrNode(_)) => parens(node),
            node => node,
        };
        Expr(
            UnaryOperationNode {
                operator: Box::new(
                    OperatorNode {
                        operator: Operator::Not,
                    }
                    .into(),
                ),
                operand: Box::new(operand),
            }
            .into(),
        )
    }

    /// `self AS alias`.
    ///
    /// ```
    /// use uniquery::builder::expr::col;
    /// let e = col("first_name").as_("name");
    /// # let _ = e;
    /// ```
    pub fn as_(self, alias: impl Into<String>) -> Expr {
        Expr(
            AliasNode {
                node: Box::new(self.0),
                alias: Box::new(IdentifierNode { name: alias.into() }.into()),
            }
            .into(),
        )
    }

    fn ordered(self, change: impl FnOnce(&mut OrderByItemNode)) -> Expr {
        let mut item = self.into_order_by_item();
        change(&mut item);
        Expr(item.into())
    }

    fn direction(self, keyword: &str) -> Expr {
        let raw = RawNode {
            sql_fragments: vec![keyword.into()],
            parameters: Vec::new(),
        };
        self.ordered(|item| item.direction = Some(Box::new(raw.into())))
    }

    /// Orders ascending. For `order_by`.
    ///
    /// ```
    /// let e = uniquery::builder::expr::col("id").asc();
    /// # let _ = e;
    /// ```
    pub fn asc(self) -> Expr {
        self.direction("ASC")
    }

    /// Orders descending. For `order_by`.
    ///
    /// ```
    /// let e = uniquery::builder::expr::col("id").desc();
    /// # let _ = e;
    /// ```
    pub fn desc(self) -> Expr {
        self.direction("DESC")
    }

    /// `NULLS FIRST`. For `order_by`. Not supported by MySQL.
    ///
    /// ```
    /// let e = uniquery::builder::expr::col("seen_at").desc().nulls_first();
    /// # let _ = e;
    /// ```
    pub fn nulls_first(self) -> Expr {
        self.ordered(|item| item.nulls = Some(NullsOrder::First))
    }

    /// `NULLS LAST`. For `order_by`. Not supported by MySQL.
    ///
    /// ```
    /// let e = uniquery::builder::expr::col("seen_at").asc().nulls_last();
    /// # let _ = e;
    /// ```
    pub fn nulls_last(self) -> Expr {
        self.ordered(|item| item.nulls = Some(NullsOrder::Last))
    }

    /// `COLLATE name`. For `order_by`.
    ///
    /// ```
    /// let e = uniquery::builder::expr::col("name").collate("nocase");
    /// # let _ = e;
    /// ```
    pub fn collate(self, collation: impl Into<String>) -> Expr {
        let collation = CollateNode {
            collation: IdentifierNode {
                name: collation.into(),
            },
        };
        self.ordered(|item| item.collation = Some(collation))
    }

    pub(crate) fn into_order_by_item(self) -> OrderByItemNode {
        match self.0 {
            OperationNode::OrderByItemNode(item) => item,
            other => OrderByItemNode {
                order_by: Box::new(other),
                direction: None,
                nulls: None,
                collation: None,
            },
        }
    }

    pub(crate) fn into_selection(self) -> SelectionNode {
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
