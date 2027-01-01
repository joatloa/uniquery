use crate::{
    builder::{convert::IntoTable, expr::Expr},
    node::*,
};

// -------------------- Join --------------------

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

    // ----- Standard Joins

    /// Builds an `INNER JOIN` that can be reused across queries through `join`.
    ///
    /// ### Example
    ///
    /// ```
    /// use uniquery::builder::*;
    /// # use uniquery::compiler::PostgresDialect;
    ///
    /// let author = Join::inner("users", col("users.id").eq(col("posts.author_id")));
    /// let query = Select::from("posts").select(("posts.title", "users.name")).join(author);
    /// # assert_eq!(query.compile::<PostgresDialect>().unwrap().sql, r#"SELECT "posts"."title", "users"."name" FROM "posts" INNER JOIN "users" ON "users"."id" = "posts"."author_id""#);
    /// ```
    ///
    /// The generated SQL (PostgreSQL):
    ///
    /// ```sql
    /// SELECT "posts"."title", "users"."name" FROM "posts" INNER JOIN "users" ON "users"."id" = "posts"."author_id"
    /// ```
    pub fn inner(table: impl IntoTable, on: impl Into<Expr>) -> Self {
        Self::new(JoinType::InnerJoin, table, Some(on.into()))
    }

    /// Builds a reusable `LEFT JOIN`, which keeps rows that have no match.
    ///
    /// ### Example
    ///
    /// ```
    /// use uniquery::builder::*;
    /// # use uniquery::compiler::PostgresDialect;
    ///
    /// let avatar = Join::left("avatars", col("avatars.user_id").eq(col("users.id")));
    /// let query = Select::from("users").select(("users.name", "avatars.url")).join(avatar);
    /// # assert_eq!(query.compile::<PostgresDialect>().unwrap().sql, r#"SELECT "users"."name", "avatars"."url" FROM "users" LEFT JOIN "avatars" ON "avatars"."user_id" = "users"."id""#);
    /// ```
    ///
    /// The generated SQL (PostgreSQL):
    ///
    /// ```sql
    /// SELECT "users"."name", "avatars"."url" FROM "users" LEFT JOIN "avatars" ON "avatars"."user_id" = "users"."id"
    /// ```
    pub fn left(table: impl IntoTable, on: impl Into<Expr>) -> Self {
        Self::new(JoinType::LeftJoin, table, Some(on.into()))
    }

    /// Builds a reusable `RIGHT JOIN`, which keeps every row of the joined table.
    ///
    /// ### Example
    ///
    /// ```
    /// use uniquery::builder::*;
    /// # use uniquery::compiler::PostgresDialect;
    ///
    /// let teams = Join::right("teams", col("teams.id").eq(col("users.team_id")));
    /// let query = Select::from("users").select(("users.name", "teams.title")).join(teams);
    /// # assert_eq!(query.compile::<PostgresDialect>().unwrap().sql, r#"SELECT "users"."name", "teams"."title" FROM "users" RIGHT JOIN "teams" ON "teams"."id" = "users"."team_id""#);
    /// ```
    ///
    /// The generated SQL (PostgreSQL):
    ///
    /// ```sql
    /// SELECT "users"."name", "teams"."title" FROM "users" RIGHT JOIN "teams" ON "teams"."id" = "users"."team_id"
    /// ```
    pub fn right(table: impl IntoTable, on: impl Into<Expr>) -> Self {
        Self::new(JoinType::RightJoin, table, Some(on.into()))
    }

    /// Builds a reusable `FULL JOIN`, which keeps unmatched rows of both sides. Not supported by MySQL.
    ///
    /// ### Example
    ///
    /// ```
    /// use uniquery::builder::*;
    /// # use uniquery::compiler::PostgresDialect;
    ///
    /// let payments = Join::full("payments", col("payments.invoice_id").eq(col("invoices.id")));
    /// let query = Select::from("invoices").select(("invoices.id", "payments.id")).join(payments);
    /// # assert_eq!(query.compile::<PostgresDialect>().unwrap().sql, r#"SELECT "invoices"."id", "payments"."id" FROM "invoices" FULL JOIN "payments" ON "payments"."invoice_id" = "invoices"."id""#);
    /// ```
    ///
    /// The generated SQL (PostgreSQL):
    ///
    /// ```sql
    /// SELECT "invoices"."id", "payments"."id" FROM "invoices" FULL JOIN "payments" ON "payments"."invoice_id" = "invoices"."id"
    /// ```
    pub fn full(table: impl IntoTable, on: impl Into<Expr>) -> Self {
        Self::new(JoinType::FullJoin, table, Some(on.into()))
    }

    /// Builds a reusable `CROSS JOIN`, pairing every row with every row.
    ///
    /// ### Example
    ///
    /// ```
    /// use uniquery::builder::*;
    /// # use uniquery::compiler::PostgresDialect;
    ///
    /// let query = Select::from("sizes")
    ///     .select(("sizes.name", "colors.name"))
    ///     .join(Join::cross("colors"));
    /// # assert_eq!(query.compile::<PostgresDialect>().unwrap().sql, r#"SELECT "sizes"."name", "colors"."name" FROM "sizes" CROSS JOIN "colors""#);
    /// ```
    ///
    /// The generated SQL (PostgreSQL):
    ///
    /// ```sql
    /// SELECT "sizes"."name", "colors"."name" FROM "sizes" CROSS JOIN "colors"
    /// ```
    pub fn cross(table: impl IntoTable) -> Self {
        Self::new(JoinType::CrossJoin, table, None)
    }

    // ----- Lateral Joins

    /// Builds a reusable `INNER JOIN LATERAL`, whose subquery may read earlier tables. Not supported by SQLite.
    ///
    /// ### Example
    ///
    /// ```
    /// use uniquery::builder::*;
    /// # use uniquery::compiler::PostgresDialect;
    ///
    /// let latest = Select::from("orders")
    ///     .select("total")
    ///     .where_(col("orders.user_id").eq(col("users.id")))
    ///     .limit(1);
    /// let query = Select::from("users")
    ///     .select(("users.name", "o.total"))
    ///     .join(Join::inner_lateral(latest.as_("o"), lit(true)));
    /// # assert_eq!(query.compile::<PostgresDialect>().unwrap().sql, r#"SELECT "users"."name", "o"."total" FROM "users" INNER JOIN LATERAL (SELECT "total" FROM "orders" WHERE "orders"."user_id" = "users"."id" LIMIT $1) AS "o" ON TRUE"#);
    /// ```
    ///
    /// The generated SQL (PostgreSQL):
    ///
    /// ```sql
    /// SELECT "users"."name", "o"."total" FROM "users" INNER JOIN LATERAL (SELECT "total" FROM "orders" WHERE "orders"."user_id" = "users"."id" LIMIT $1) AS "o" ON TRUE
    /// ```
    pub fn inner_lateral(table: impl IntoTable, on: impl Into<Expr>) -> Self {
        Self::new(JoinType::LateralInnerJoin, table, Some(on.into()))
    }

    /// Builds a reusable `LEFT JOIN LATERAL`. Use `lit(true)` for an unconditional join. Not supported by SQLite.
    ///
    /// ### Example
    ///
    /// ```
    /// use uniquery::builder::*;
    /// # use uniquery::compiler::PostgresDialect;
    ///
    /// let latest = Select::from("orders")
    ///     .select("total")
    ///     .where_(col("orders.user_id").eq(col("users.id")))
    ///     .limit(1);
    /// let query = Select::from("users")
    ///     .select(("users.name", "o.total"))
    ///     .join(Join::left_lateral(latest.as_("o"), lit(true)));
    /// # assert_eq!(query.compile::<PostgresDialect>().unwrap().sql, r#"SELECT "users"."name", "o"."total" FROM "users" LEFT JOIN LATERAL (SELECT "total" FROM "orders" WHERE "orders"."user_id" = "users"."id" LIMIT $1) AS "o" ON TRUE"#);
    /// ```
    ///
    /// The generated SQL (PostgreSQL):
    ///
    /// ```sql
    /// SELECT "users"."name", "o"."total" FROM "users" LEFT JOIN LATERAL (SELECT "total" FROM "orders" WHERE "orders"."user_id" = "users"."id" LIMIT $1) AS "o" ON TRUE
    /// ```
    pub fn left_lateral(table: impl IntoTable, on: impl Into<Expr>) -> Self {
        Self::new(JoinType::LateralLeftJoin, table, Some(on.into()))
    }

    /// Builds a reusable `CROSS JOIN LATERAL`. Not supported by SQLite.
    ///
    /// ### Example
    ///
    /// ```
    /// use uniquery::builder::*;
    /// # use uniquery::compiler::PostgresDialect;
    ///
    /// let items = Select::from("items")
    ///     .select("name")
    ///     .where_(col("items.order_id").eq(col("orders.id")));
    /// let query = Select::from("orders")
    ///     .select(("orders.id", "i.name"))
    ///     .join(Join::cross_lateral(items.as_("i")));
    /// # assert_eq!(query.compile::<PostgresDialect>().unwrap().sql, r#"SELECT "orders"."id", "i"."name" FROM "orders" CROSS JOIN LATERAL (SELECT "name" FROM "items" WHERE "items"."order_id" = "orders"."id") AS "i""#);
    /// ```
    ///
    /// The generated SQL (PostgreSQL):
    ///
    /// ```sql
    /// SELECT "orders"."id", "i"."name" FROM "orders" CROSS JOIN LATERAL (SELECT "name" FROM "items" WHERE "items"."order_id" = "orders"."id") AS "i"
    /// ```
    pub fn cross_lateral(table: impl IntoTable) -> Self {
        Self::new(JoinType::LateralCrossJoin, table, None)
    }

    // ----- Apply

    /// Builds a `CROSS APPLY`, as written by SQL Server and Oracle. None of the built-in dialects has it, so it only compiles unchecked, for a database of your own.
    ///
    /// ### Example
    ///
    /// ```
    /// use uniquery::builder::*;
    /// # use uniquery::compiler::{PostgresDialect, SqlCompiler};
    ///
    /// let query = Select::from("orders")
    ///     .select("orders.id")
    ///     .join(Join::cross_apply("order_items"));
    /// # assert_eq!(PostgresDialect::compile_query_unchecked(&query.build()).unwrap().sql, r#"SELECT "orders"."id" FROM "orders" CROSS APPLY "order_items""#);
    /// ```
    pub fn cross_apply(table: impl IntoTable) -> Self {
        Self::new(JoinType::CrossApply, table, None)
    }

    /// Builds an `OUTER APPLY`, as written by SQL Server and Oracle. None of the built-in dialects has it, so it only compiles unchecked, for a database of your own.
    ///
    /// ### Example
    ///
    /// ```
    /// use uniquery::builder::*;
    /// # use uniquery::compiler::{PostgresDialect, SqlCompiler};
    ///
    /// let query = Select::from("orders")
    ///     .select("orders.id")
    ///     .join(Join::outer_apply("order_items"));
    /// # assert_eq!(PostgresDialect::compile_query_unchecked(&query.build()).unwrap().sql, r#"SELECT "orders"."id" FROM "orders" OUTER APPLY "order_items""#);
    /// ```
    pub fn outer_apply(table: impl IntoTable) -> Self {
        Self::new(JoinType::OuterApply, table, None)
    }
}

// -------------------- Conversions --------------------

impl From<Join> for JoinNode {
    fn from(join: Join) -> Self {
        join.node
    }
}
