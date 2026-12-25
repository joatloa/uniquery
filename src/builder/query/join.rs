use crate::{
    builder::{convert::IntoTable, expr::Expr},
    node::*,
};

/// A join that can be built once and added to several queries.
///
/// ```
/// use uniquery::builder::{expr::col, *};
/// let users = Join::left("users", col("users.id").eq(col("posts.user_id")));
/// let query = Select::from("posts").join(users.clone());
/// # let _ = query;
/// ```
#[derive(Debug, Clone, PartialEq)]
pub struct Join {
    node: JoinNode,
}

impl Join {
    fn new(join_type: JoinType, table: impl IntoTable, on: Option<Expr>) -> Self {
        Self {
            node: JoinNode {
                join_type,
                table: Box::new(table.into_table()),
                on: on.map(|on| OnNode {
                    on: Box::new(on.into()),
                }),
            },
        }
    }

    pub fn inner(table: impl IntoTable, on: impl Into<Expr>) -> Self {
        Self::new(JoinType::InnerJoin, table, Some(on.into()))
    }

    pub fn left(table: impl IntoTable, on: impl Into<Expr>) -> Self {
        Self::new(JoinType::LeftJoin, table, Some(on.into()))
    }

    pub fn right(table: impl IntoTable, on: impl Into<Expr>) -> Self {
        Self::new(JoinType::RightJoin, table, Some(on.into()))
    }

    pub fn full(table: impl IntoTable, on: impl Into<Expr>) -> Self {
        Self::new(JoinType::FullJoin, table, Some(on.into()))
    }

    pub fn cross(table: impl IntoTable) -> Self {
        Self::new(JoinType::CrossJoin, table, None)
    }

    pub fn inner_lateral(table: impl IntoTable, on: impl Into<Expr>) -> Self {
        Self::new(JoinType::LateralInnerJoin, table, Some(on.into()))
    }

    pub fn left_lateral(table: impl IntoTable, on: impl Into<Expr>) -> Self {
        Self::new(JoinType::LateralLeftJoin, table, Some(on.into()))
    }

    pub fn cross_lateral(table: impl IntoTable) -> Self {
        Self::new(JoinType::LateralCrossJoin, table, None)
    }

    /// `CROSS APPLY` (SQL Server, Oracle).
    pub fn cross_apply(table: impl IntoTable) -> Self {
        Self::new(JoinType::CrossApply, table, None)
    }

    /// `OUTER APPLY` (SQL Server, Oracle).
    pub fn outer_apply(table: impl IntoTable) -> Self {
        Self::new(JoinType::OuterApply, table, None)
    }
}

impl From<Join> for JoinNode {
    fn from(join: Join) -> Self {
        join.node
    }
}
