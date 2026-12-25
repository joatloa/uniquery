use super::{AggregateFunctionBuilder, OverBuilder};
use crate::{
    builder::{convert::IntoExprs, expr::Expr},
    node::*,
};

// -------------------- Generic Functions --------------------

/// Creates a SQL function call. Bare strings are column references; use `val()` for literals.
///
/// ```
/// use uniquery::{Select, function, col};
/// let query = Select::from("users")
///     .select(function("lower", col("name")).as_("normalized"))
///     .build();
/// # let _ = query;
/// ```
pub fn function(name: impl Into<String>, args: impl IntoExprs) -> Expr {
    Expr(
        FunctionNode {
            func: name.into(),
            arguments: args.into_exprs().into_iter().map(Into::into).collect(),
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
pub fn agg(name: impl Into<String>, args: impl IntoExprs) -> AggregateFunctionBuilder {
    AggregateFunctionBuilder::new(AggregateFunctionNode {
        func: name.into(),
        aggregated: args.into_exprs().into_iter().map(Into::into).collect(),
        distinct: None,
        order_by: None,
        within_group: None,
        filter: None,
        over: None,
    })
}

// -------------------- Aggregates --------------------

/// Creates an `AVG` aggregate expression.
///
/// ```
/// use uniquery::{Select, avg};
/// let query = Select::from("orders").select(avg("total").as_("average")).build();
/// # let _ = query;
/// ```
pub fn avg(expr: impl crate::builder::convert::IntoExpr) -> AggregateFunctionBuilder {
    agg("avg", expr)
}

/// Creates a `COALESCE` function expression.
///
/// ```
/// use uniquery::{coalesce, col, val};
/// let fallback = coalesce((col("nickname"), val("anonymous")));
/// # let _ = fallback;
/// ```
pub fn coalesce(args: impl IntoExprs) -> Expr {
    function("coalesce", args)
}

/// Creates a `COUNT` aggregate expression.
///
/// ```
/// use uniquery::{Select, count};
/// let query = Select::from("users").select(count("id").as_("user_count")).build();
/// # let _ = query;
/// ```
pub fn count(expr: impl crate::builder::convert::IntoExpr) -> AggregateFunctionBuilder {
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
        Expr::from(OperationNode::from(ReferenceNode {
            column: ReferenceColumnNode::SelectAll(SelectAllNode),
            table: None,
        })),
    )
}

/// Creates a `MAX` aggregate expression.
pub fn max(expr: impl crate::builder::convert::IntoExpr) -> AggregateFunctionBuilder {
    agg("max", expr)
}
/// Creates a `MIN` aggregate expression.
pub fn min(expr: impl crate::builder::convert::IntoExpr) -> AggregateFunctionBuilder {
    agg("min", expr)
}
/// Creates a `SUM` aggregate expression.
pub fn sum(expr: impl crate::builder::convert::IntoExpr) -> AggregateFunctionBuilder {
    agg("sum", expr)
}
/// Creates an `ANY` function expression.
pub fn any(expr: impl crate::builder::convert::IntoExpr) -> Expr {
    function("any", expr)
}
/// Creates a `JSON_AGG` aggregate expression.
pub fn json_agg(expr: impl crate::builder::convert::IntoExpr) -> AggregateFunctionBuilder {
    agg("json_agg", expr)
}

// -------------------- JSON --------------------

// -------------------- Window Functions --------------------

/// Creates a `TO_JSON` function expression.
pub fn to_json(expr: impl crate::builder::convert::IntoExpr) -> Expr {
    function("to_json", expr)
}

/// An empty window specification, to pass to `over`.
pub fn window() -> OverBuilder {
    OverBuilder::default()
}

pub fn row_number() -> AggregateFunctionBuilder {
    agg("row_number", ())
}

pub fn rank() -> AggregateFunctionBuilder {
    agg("rank", ())
}

pub fn dense_rank() -> AggregateFunctionBuilder {
    agg("dense_rank", ())
}
