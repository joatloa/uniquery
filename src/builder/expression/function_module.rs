use super::AggregateFunctionBuilder;
use crate::{
    builder::{convert::IntoColumns, expr::Expr},
    node::*,
};

/// Creates a SQL function call. Bare strings are column references; use `val()` for literals.
///
/// ```
/// use uniquery::{Select, function, col};
/// let query = Select::from("users")
///     .select(function("lower", col("name")).as_("normalized"))
///     .build();
/// # let _ = query;
/// ```
pub fn function(name: impl Into<String>, args: impl IntoColumns) -> Expr {
    Expr(
        FunctionNode {
            func: name.into(),
            arguments: args.into_columns().into_iter().map(Into::into).collect(),
        }
        .into(),
    )
}

/// Creates a custom aggregate function. Bare strings are column references.
///
/// ```
/// use uniquery::{Select, agg, val};
/// let query = Select::from("orders").select(agg("string_agg", ("name", val(","))).as_("names")).build();
/// # let _ = query;
/// ```
pub fn agg(name: impl Into<String>, args: impl IntoColumns) -> AggregateFunctionBuilder {
    AggregateFunctionBuilder::new(AggregateFunctionNode {
        func: name.into(),
        aggregated: args.into_columns().into_iter().map(Into::into).collect(),
        distinct: None,
        order_by: None,
        within_group: None,
        filter: None,
        over: None,
    })
}

/// Creates an `AVG` aggregate expression.
///
/// ```
/// use uniquery::{Select, avg};
/// let query = Select::from("orders").select(avg("total").as_("average")).build();
/// # let _ = query;
/// ```
pub fn avg(expr: impl crate::builder::convert::IntoColumn) -> AggregateFunctionBuilder {
    agg("avg", expr)
}

/// Creates a `COALESCE` function expression.
///
/// ```
/// use uniquery::{coalesce, col, val};
/// let fallback = coalesce((col("nickname"), val("anonymous")));
/// # let _ = fallback;
/// ```
pub fn coalesce(args: impl IntoColumns) -> Expr {
    function("coalesce", args)
}

/// Creates a `COUNT` aggregate expression.
///
/// ```
/// use uniquery::{Select, count};
/// let query = Select::from("users").select(count("id").as_("user_count")).build();
/// # let _ = query;
/// ```
pub fn count(expr: impl crate::builder::convert::IntoColumn) -> AggregateFunctionBuilder {
    agg("count", expr)
}

/// Creates `COUNT(*)`.
///
/// ```
/// use uniquery::{Select, count_all};
/// let query = Select::from("users").select(count_all().as_("total")).build();
/// # let _ = query;
/// ```
pub fn count_all() -> AggregateFunctionBuilder {
    agg(
        "count",
        Expr(
            ReferenceNode {
                column: ReferenceColumnNode::SelectAll(SelectAllNode),
                table: None,
            }
            .into(),
        ),
    )
}

/// Creates a `MAX` aggregate expression.
pub fn max(expr: impl crate::builder::convert::IntoColumn) -> AggregateFunctionBuilder {
    agg("max", expr)
}
/// Creates a `MIN` aggregate expression.
pub fn min(expr: impl crate::builder::convert::IntoColumn) -> AggregateFunctionBuilder {
    agg("min", expr)
}
/// Creates a `SUM` aggregate expression.
pub fn sum(expr: impl crate::builder::convert::IntoColumn) -> AggregateFunctionBuilder {
    agg("sum", expr)
}
/// Creates an `ANY` function expression.
pub fn any(expr: impl crate::builder::convert::IntoColumn) -> Expr {
    function("any", expr)
}
/// Creates a `JSON_AGG` aggregate expression.
pub fn json_agg(expr: impl crate::builder::convert::IntoColumn) -> AggregateFunctionBuilder {
    agg("json_agg", expr)
}
/// Creates a `TO_JSON` function expression.
pub fn to_json(expr: impl crate::builder::convert::IntoColumn) -> Expr {
    function("to_json", expr)
}
