use super::{
    cte::{Cte, IntoCteName, empty_with, push_cte},
    join::Join,
    shared::{analyze, explain_node, limit_node, push_end_modifier, push_order_by, push_returning},
};
use crate::{
    builder::{
        convert::*,
        expr::{Expr, add_where},
    },
    compiler::{CompileError, CompiledQuery, DialectKind, SqlCompiler},
    node::*,
};

/// A `DELETE` statement.
///
/// ```
/// use uniquery::builder::{Delete, expr::col};
/// let query = Delete::from("sessions").where_(col("expired").eq(true));
/// # let _ = query;
/// ```
#[derive(Debug, Clone, PartialEq)]
pub struct Delete {
    node: DeleteQueryNode,
}

impl Delete {
    // ----- Construction

    /// Creates a `DELETE FROM` statement. Without `where_` it deletes every row.
    ///
    /// ### Example
    ///
    /// ```
    /// use uniquery::builder::*;
    /// # use uniquery::compiler::PostgresDialect;
    ///
    /// let query = Delete::from("sessions").where_(col("expires_at").lt("2026-01-01"));
    /// # assert_eq!(query.compile::<PostgresDialect>().unwrap().sql, r#"DELETE FROM "sessions" WHERE "expires_at" < $1"#);
    /// ```
    ///
    /// The generated SQL (PostgreSQL):
    ///
    /// ```sql
    /// DELETE FROM "sessions" WHERE "expires_at" < $1
    /// ```
    pub fn from(table: impl IntoTable) -> Self {
        Self {
            node: DeleteQueryNode {
                from: FromNode {
                    froms: vec![table.into_table()],
                },
                using: None,
                joins: None,
                filter: None,
                returning: None,
                with: None,
                order_by: None,
                limit: None,
                explain: None,
                end_modifiers: None,
                top: None,
                output: None,
            },
        }
    }

    // ----- Common Table Expressions

    /// Adds a common table expression to the `DELETE` with `WITH`. Repeated calls append. A name can list its columns: `("recent", ["id"])`.
    ///
    /// ### Example
    ///
    /// ```
    /// use uniquery::builder::*;
    /// # use uniquery::compiler::PostgresDialect;
    ///
    /// let recent = Select::from("users")
    ///     .select("id")
    ///     .where_(col("created_at").gt("2026-01-01"));
    /// let query = Delete::from("sessions")
    ///     .with("recent", recent)
    ///     .where_(col("user_id").in_(Select::from("recent").select("id")));
    /// # assert_eq!(query.compile::<PostgresDialect>().unwrap().sql, r#"WITH "recent" AS (SELECT "id" FROM "users" WHERE "created_at" > $1) DELETE FROM "sessions" WHERE "user_id" IN (SELECT "id" FROM "recent")"#);
    /// ```
    ///
    /// The generated SQL (PostgreSQL):
    ///
    /// ```sql
    /// WITH "recent" AS (SELECT "id" FROM "users" WHERE "created_at" > $1) DELETE FROM "sessions" WHERE "user_id" IN (SELECT "id" FROM "recent")
    /// ```
    pub fn with(mut self, name: impl IntoCteName, query: impl Into<Cte>) -> Self {
        push_cte(&mut self.node.with, name, query.into());
        self
    }

    /// Turns the `WITH` clause into `WITH RECURSIVE`, so a common table expression can refer to itself. Calling it twice changes nothing.
    ///
    /// ### Example
    ///
    /// ```
    /// use uniquery::builder::*;
    /// # use uniquery::compiler::PostgresDialect;
    ///
    /// let step = Select::from("tree")
    ///     .select("categories.id")
    ///     .inner_join("categories", col("categories.parent_id").eq(col("tree.id")));
    /// let tree = Select::from("categories")
    ///     .select("id")
    ///     .where_(col("id").eq(1))
    ///     .union_all(step);
    /// let query = Delete::from("sessions")
    ///     .with(("tree", ["id"]), tree)
    ///     .with_recursive()
    ///     .where_(col("category_id").in_(Select::from("tree").select("id")));
    /// # assert_eq!(query.compile::<PostgresDialect>().unwrap().sql, r#"WITH RECURSIVE "tree"("id") AS (SELECT "id" FROM "categories" WHERE "id" = $1 UNION ALL SELECT "categories"."id" FROM "tree" INNER JOIN "categories" ON "categories"."parent_id" = "tree"."id") DELETE FROM "sessions" WHERE "category_id" IN (SELECT "id" FROM "tree")"#);
    /// ```
    ///
    /// The generated SQL (PostgreSQL):
    ///
    /// ```sql
    /// WITH RECURSIVE "tree"("id") AS (SELECT "id" FROM "categories" WHERE "id" = $1 UNION ALL SELECT "categories"."id" FROM "tree" INNER JOIN "categories" ON "categories"."parent_id" = "tree"."id") DELETE FROM "sessions" WHERE "category_id" IN (SELECT "id" FROM "tree")
    /// ```
    pub fn with_recursive(mut self) -> Self {
        self.node.with.get_or_insert_with(empty_with).recursive = Some(true);
        self
    }

    // ----- Tables

    /// Adds another table to `FROM`, for MySQL multi-table deletes.
    ///
    /// ### Example
    ///
    /// ```
    /// use uniquery::builder::*;
    /// # use uniquery::compiler::MysqlDialect;
    ///
    /// let query = Delete::from("orders")
    ///     .and_from("order_lines")
    ///     .using(("orders", "order_lines"))
    ///     .where_(col("orders.id").eq(col("order_lines.order_id")));
    /// # assert_eq!(query.compile::<MysqlDialect>().unwrap().sql, r#"DELETE FROM `orders`, `order_lines` USING `orders`, `order_lines` WHERE `orders`.`id` = `order_lines`.`order_id`"#);
    /// ```
    ///
    /// The generated SQL (MySQL):
    ///
    /// ```sql
    /// DELETE FROM `orders`, `order_lines` USING `orders`, `order_lines` WHERE `orders`.`id` = `order_lines`.`order_id`
    /// ```
    pub fn and_from(mut self, table: impl IntoTable) -> Self {
        self.node.from.froms.push(table.into_table());
        self
    }

    /// Adds tables that the conditions can read, with `USING`. Repeated calls append. PostgreSQL and MySQL; MySQL also needs the deleted table listed, as in `using(("pet", "person"))`.
    ///
    /// ### Example
    ///
    /// ```
    /// use uniquery::builder::*;
    /// # use uniquery::compiler::PostgresDialect;
    ///
    /// let query = Delete::from("sessions")
    ///     .using("users")
    ///     .where_(col("sessions.user_id").eq(col("users.id")))
    ///     .where_(col("users.banned").eq(true));
    /// # assert_eq!(query.compile::<PostgresDialect>().unwrap().sql, r#"DELETE FROM "sessions" USING "users" WHERE "sessions"."user_id" = "users"."id" AND "users"."banned" = $1"#);
    /// ```
    ///
    /// The generated SQL (PostgreSQL):
    ///
    /// ```sql
    /// DELETE FROM "sessions" USING "users" WHERE "sessions"."user_id" = "users"."id" AND "users"."banned" = $1
    /// ```
    pub fn using(mut self, tables: impl IntoTables) -> Self {
        self.node
            .using
            .get_or_insert_with(|| UsingNode { tables: Vec::new() })
            .tables
            .extend(tables.into_tables());
        self
    }

    // ----- Joins

    /// Adds a `Join` value, which can be built once and shared between queries. In `DELETE`, call `using` first.
    ///
    /// ### Example
    ///
    /// ```
    /// use uniquery::builder::*;
    /// # use uniquery::compiler::PostgresDialect;
    ///
    /// let region = Join::left("regions", col("regions.id").eq(col("users.region_id")));
    /// let query = Delete::from("sessions")
    ///     .using("users")
    ///     .join(region)
    ///     .where_(col("sessions.user_id").eq(col("users.id")));
    /// # assert_eq!(query.compile::<PostgresDialect>().unwrap().sql, r#"DELETE FROM "sessions" USING "users" LEFT JOIN "regions" ON "regions"."id" = "users"."region_id" WHERE "sessions"."user_id" = "users"."id""#);
    /// ```
    ///
    /// The generated SQL (PostgreSQL):
    ///
    /// ```sql
    /// DELETE FROM "sessions" USING "users" LEFT JOIN "regions" ON "regions"."id" = "users"."region_id" WHERE "sessions"."user_id" = "users"."id"
    /// ```
    pub fn join(mut self, join: Join) -> Self {
        self.node
            .joins
            .get_or_insert_with(Vec::new)
            .push(join.into());
        self
    }

    /// Adds an `INNER JOIN`, keeping only rows with a match. Repeated calls append. In `DELETE`, call `using` first.
    ///
    /// ### Example
    ///
    /// ```
    /// use uniquery::builder::*;
    /// # use uniquery::compiler::PostgresDialect;
    ///
    /// let query = Delete::from("sessions")
    ///     .using("users")
    ///     .inner_join("regions", col("regions.id").eq(col("users.region_id")))
    ///     .where_(col("sessions.user_id").eq(col("users.id")));
    /// # assert_eq!(query.compile::<PostgresDialect>().unwrap().sql, r#"DELETE FROM "sessions" USING "users" INNER JOIN "regions" ON "regions"."id" = "users"."region_id" WHERE "sessions"."user_id" = "users"."id""#);
    /// ```
    ///
    /// The generated SQL (PostgreSQL):
    ///
    /// ```sql
    /// DELETE FROM "sessions" USING "users" INNER JOIN "regions" ON "regions"."id" = "users"."region_id" WHERE "sessions"."user_id" = "users"."id"
    /// ```
    pub fn inner_join(self, table: impl IntoTable, on: impl Into<Expr>) -> Self {
        self.join(Join::inner(table, on))
    }

    /// Adds a `LEFT JOIN`, keeping rows that have no match. Repeated calls append. In `DELETE`, call `using` first.
    ///
    /// ### Example
    ///
    /// ```
    /// use uniquery::builder::*;
    /// # use uniquery::compiler::PostgresDialect;
    ///
    /// let query = Delete::from("sessions")
    ///     .using("users")
    ///     .left_join("regions", col("regions.id").eq(col("users.region_id")))
    ///     .where_(col("sessions.user_id").eq(col("users.id")));
    /// # assert_eq!(query.compile::<PostgresDialect>().unwrap().sql, r#"DELETE FROM "sessions" USING "users" LEFT JOIN "regions" ON "regions"."id" = "users"."region_id" WHERE "sessions"."user_id" = "users"."id""#);
    /// ```
    ///
    /// The generated SQL (PostgreSQL):
    ///
    /// ```sql
    /// DELETE FROM "sessions" USING "users" LEFT JOIN "regions" ON "regions"."id" = "users"."region_id" WHERE "sessions"."user_id" = "users"."id"
    /// ```
    pub fn left_join(self, table: impl IntoTable, on: impl Into<Expr>) -> Self {
        self.join(Join::left(table, on))
    }

    /// Adds a `RIGHT JOIN`, keeping every row of the joined table. SQLite needs 3.39 or later. Repeated calls append. In `DELETE`, call `using` first.
    ///
    /// ### Example
    ///
    /// ```
    /// use uniquery::builder::*;
    /// # use uniquery::compiler::PostgresDialect;
    ///
    /// let query = Delete::from("sessions")
    ///     .using("users")
    ///     .right_join("regions", col("regions.id").eq(col("users.region_id")))
    ///     .where_(col("sessions.user_id").eq(col("users.id")));
    /// # assert_eq!(query.compile::<PostgresDialect>().unwrap().sql, r#"DELETE FROM "sessions" USING "users" RIGHT JOIN "regions" ON "regions"."id" = "users"."region_id" WHERE "sessions"."user_id" = "users"."id""#);
    /// ```
    ///
    /// The generated SQL (PostgreSQL):
    ///
    /// ```sql
    /// DELETE FROM "sessions" USING "users" RIGHT JOIN "regions" ON "regions"."id" = "users"."region_id" WHERE "sessions"."user_id" = "users"."id"
    /// ```
    pub fn right_join(self, table: impl IntoTable, on: impl Into<Expr>) -> Self {
        self.join(Join::right(table, on))
    }

    /// Adds a `FULL JOIN`, keeping unmatched rows of both sides. Not supported by MySQL. Repeated calls append. In `DELETE`, call `using` first.
    ///
    /// ### Example
    ///
    /// ```
    /// use uniquery::builder::*;
    /// # use uniquery::compiler::PostgresDialect;
    ///
    /// let query = Delete::from("sessions")
    ///     .using("users")
    ///     .full_join("regions", col("regions.id").eq(col("users.region_id")))
    ///     .where_(col("sessions.user_id").eq(col("users.id")));
    /// # assert_eq!(query.compile::<PostgresDialect>().unwrap().sql, r#"DELETE FROM "sessions" USING "users" FULL JOIN "regions" ON "regions"."id" = "users"."region_id" WHERE "sessions"."user_id" = "users"."id""#);
    /// ```
    ///
    /// The generated SQL (PostgreSQL):
    ///
    /// ```sql
    /// DELETE FROM "sessions" USING "users" FULL JOIN "regions" ON "regions"."id" = "users"."region_id" WHERE "sessions"."user_id" = "users"."id"
    /// ```
    pub fn full_join(self, table: impl IntoTable, on: impl Into<Expr>) -> Self {
        self.join(Join::full(table, on))
    }

    /// Adds a `CROSS JOIN`, pairing every row with every row. Repeated calls append. In `DELETE`, call `using` first.
    ///
    /// ### Example
    ///
    /// ```
    /// use uniquery::builder::*;
    /// # use uniquery::compiler::PostgresDialect;
    ///
    /// let query = Delete::from("sessions")
    ///     .using("users")
    ///     .cross_join("settings")
    ///     .where_(col("sessions.user_id").eq(col("users.id")));
    /// # assert_eq!(query.compile::<PostgresDialect>().unwrap().sql, r#"DELETE FROM "sessions" USING "users" CROSS JOIN "settings" WHERE "sessions"."user_id" = "users"."id""#);
    /// ```
    ///
    /// The generated SQL (PostgreSQL):
    ///
    /// ```sql
    /// DELETE FROM "sessions" USING "users" CROSS JOIN "settings" WHERE "sessions"."user_id" = "users"."id"
    /// ```
    pub fn cross_join(self, table: impl IntoTable) -> Self {
        self.join(Join::cross(table))
    }

    /// Adds an `INNER JOIN LATERAL`, whose subquery may read earlier tables. Not supported by SQLite. In `DELETE`, call `using` first.
    ///
    /// ### Example
    ///
    /// ```
    /// use uniquery::builder::*;
    /// # use uniquery::compiler::PostgresDialect;
    ///
    /// let latest = Select::from("audits")
    ///     .select("id")
    ///     .where_(col("audits.owner_id").eq(col("users.id")))
    ///     .limit(1);
    /// let query = Delete::from("sessions")
    ///     .using("users")
    ///     .inner_join_lateral(latest.as_("a"), lit(true))
    ///     .where_(col("sessions.user_id").eq(col("users.id")));
    /// # assert_eq!(query.compile::<PostgresDialect>().unwrap().sql, r#"DELETE FROM "sessions" USING "users" INNER JOIN LATERAL (SELECT "id" FROM "audits" WHERE "audits"."owner_id" = "users"."id" LIMIT $1) AS "a" ON TRUE WHERE "sessions"."user_id" = "users"."id""#);
    /// ```
    ///
    /// The generated SQL (PostgreSQL):
    ///
    /// ```sql
    /// DELETE FROM "sessions" USING "users" INNER JOIN LATERAL (SELECT "id" FROM "audits" WHERE "audits"."owner_id" = "users"."id" LIMIT $1) AS "a" ON TRUE WHERE "sessions"."user_id" = "users"."id"
    /// ```
    pub fn inner_join_lateral(self, table: impl IntoTable, on: impl Into<Expr>) -> Self {
        self.join(Join::inner_lateral(table, on))
    }

    /// Adds a `LEFT JOIN LATERAL`. Use `lit(true)` for an unconditional join. Not supported by SQLite. In `DELETE`, call `using` first.
    ///
    /// ### Example
    ///
    /// ```
    /// use uniquery::builder::*;
    /// # use uniquery::compiler::PostgresDialect;
    ///
    /// let latest = Select::from("audits")
    ///     .select("id")
    ///     .where_(col("audits.owner_id").eq(col("users.id")))
    ///     .limit(1);
    /// let query = Delete::from("sessions")
    ///     .using("users")
    ///     .left_join_lateral(latest.as_("a"), lit(true))
    ///     .where_(col("sessions.user_id").eq(col("users.id")));
    /// # assert_eq!(query.compile::<PostgresDialect>().unwrap().sql, r#"DELETE FROM "sessions" USING "users" LEFT JOIN LATERAL (SELECT "id" FROM "audits" WHERE "audits"."owner_id" = "users"."id" LIMIT $1) AS "a" ON TRUE WHERE "sessions"."user_id" = "users"."id""#);
    /// ```
    ///
    /// The generated SQL (PostgreSQL):
    ///
    /// ```sql
    /// DELETE FROM "sessions" USING "users" LEFT JOIN LATERAL (SELECT "id" FROM "audits" WHERE "audits"."owner_id" = "users"."id" LIMIT $1) AS "a" ON TRUE WHERE "sessions"."user_id" = "users"."id"
    /// ```
    pub fn left_join_lateral(self, table: impl IntoTable, on: impl Into<Expr>) -> Self {
        self.join(Join::left_lateral(table, on))
    }

    /// Adds a `CROSS JOIN LATERAL`. Not supported by SQLite. In `DELETE`, call `using` first.
    ///
    /// ### Example
    ///
    /// ```
    /// use uniquery::builder::*;
    /// # use uniquery::compiler::PostgresDialect;
    ///
    /// let latest = Select::from("audits")
    ///     .select("id")
    ///     .where_(col("audits.owner_id").eq(col("users.id")))
    ///     .limit(1);
    /// let query = Delete::from("sessions")
    ///     .using("users")
    ///     .cross_join_lateral(latest.as_("a"))
    ///     .where_(col("sessions.user_id").eq(col("users.id")));
    /// # assert_eq!(query.compile::<PostgresDialect>().unwrap().sql, r#"DELETE FROM "sessions" USING "users" CROSS JOIN LATERAL (SELECT "id" FROM "audits" WHERE "audits"."owner_id" = "users"."id" LIMIT $1) AS "a" WHERE "sessions"."user_id" = "users"."id""#);
    /// ```
    ///
    /// The generated SQL (PostgreSQL):
    ///
    /// ```sql
    /// DELETE FROM "sessions" USING "users" CROSS JOIN LATERAL (SELECT "id" FROM "audits" WHERE "audits"."owner_id" = "users"."id" LIMIT $1) AS "a" WHERE "sessions"."user_id" = "users"."id"
    /// ```
    pub fn cross_join_lateral(self, table: impl IntoTable) -> Self {
        self.join(Join::cross_lateral(table))
    }

    // ----- Filtering and Ordering

    /// Filters rows with `WHERE`. Repeated calls are joined with `AND`; build `OR` conditions with `Expr::or`.
    ///
    /// ### Example
    ///
    /// ```
    /// use uniquery::builder::*;
    /// # use uniquery::compiler::PostgresDialect;
    ///
    /// let query = Delete::from("sessions")
    ///     .where_(col("expires_at").lt("2026-01-01"))
    ///     .where_(col("region").eq("eu").or(col("region").eq("uk")));
    /// # assert_eq!(query.compile::<PostgresDialect>().unwrap().sql, r#"DELETE FROM "sessions" WHERE "expires_at" < $1 AND ("region" = $2 OR "region" = $3)"#);
    /// ```
    ///
    /// The generated SQL (PostgreSQL):
    ///
    /// ```sql
    /// DELETE FROM "sessions" WHERE "expires_at" < $1 AND ("region" = $2 OR "region" = $3)
    /// ```
    pub fn where_(mut self, condition: impl Into<Expr>) -> Self {
        add_where(&mut self.node.filter, condition);
        self
    }

    /// Orders the rows with `ORDER BY`. Repeated calls append. In `UPDATE` and `DELETE` only MySQL accepts it, and in `DELETE` only for a single table without `using`.
    ///
    /// ### Example
    ///
    /// ```
    /// use uniquery::builder::*;
    /// # use uniquery::compiler::MysqlDialect;
    ///
    /// let query = Delete::from("sessions")
    ///     .where_(col("expires_at").lt("2026-01-01"))
    ///     .order_by((col("created_at").desc(), "id"));
    /// # assert_eq!(query.compile::<MysqlDialect>().unwrap().sql, r#"DELETE FROM `sessions` WHERE `expires_at` < ? ORDER BY `created_at` DESC, `id`"#);
    /// ```
    ///
    /// The generated SQL (MySQL):
    ///
    /// ```sql
    /// DELETE FROM `sessions` WHERE `expires_at` < ? ORDER BY `created_at` DESC, `id`
    /// ```
    pub fn order_by(mut self, items: impl IntoSortKeys) -> Self {
        push_order_by(&mut self.node.order_by, items);
        self
    }

    /// Caps the number of rows with `LIMIT`. Replaces an earlier limit. In `UPDATE` and `DELETE` only MySQL accepts it, and in `DELETE` only for a single table without `using`.
    ///
    /// ### Example
    ///
    /// ```
    /// use uniquery::builder::*;
    /// # use uniquery::compiler::MysqlDialect;
    ///
    /// let query = Delete::from("sessions")
    ///     .where_(col("expires_at").lt("2026-01-01"))
    ///     .limit(100);
    /// # assert_eq!(query.compile::<MysqlDialect>().unwrap().sql, r#"DELETE FROM `sessions` WHERE `expires_at` < ? LIMIT ?"#);
    /// ```
    ///
    /// The generated SQL (MySQL):
    ///
    /// ```sql
    /// DELETE FROM `sessions` WHERE `expires_at` < ? LIMIT ?
    /// ```
    pub fn limit(mut self, rows: impl IntoValue) -> Self {
        self.node.limit = Some(limit_node(rows));
        self
    }

    // ----- Returning

    /// Returns columns or expressions from the affected rows with `RETURNING`. Repeated calls append. Not supported by MySQL.
    ///
    /// ### Example
    ///
    /// ```
    /// use uniquery::builder::*;
    /// # use uniquery::compiler::PostgresDialect;
    ///
    /// let query = Delete::from("sessions")
    ///     .where_(col("user_id").eq(7))
    ///     .returning("id");
    /// # assert_eq!(query.compile::<PostgresDialect>().unwrap().sql, r#"DELETE FROM "sessions" WHERE "user_id" = $1 RETURNING "id""#);
    /// ```
    ///
    /// The generated SQL (PostgreSQL):
    ///
    /// ```sql
    /// DELETE FROM "sessions" WHERE "user_id" = $1 RETURNING "id"
    /// ```
    pub fn returning(mut self, selections: impl IntoSelections) -> Self {
        push_returning(&mut self.node.returning, selections);
        self
    }

    // ----- Explain

    /// Prefixes the statement with `EXPLAIN`, to show the query plan without running it.
    ///
    /// ### Example
    ///
    /// ```
    /// use uniquery::builder::*;
    /// # use uniquery::compiler::PostgresDialect;
    ///
    /// let query = Delete::from("sessions")
    ///     .where_(col("user_id").eq(7))
    ///     .explain();
    /// # assert_eq!(query.compile::<PostgresDialect>().unwrap().sql, r#"EXPLAIN DELETE FROM "sessions" WHERE "user_id" = $1"#);
    /// ```
    ///
    /// The generated SQL (PostgreSQL):
    ///
    /// ```sql
    /// EXPLAIN DELETE FROM "sessions" WHERE "user_id" = $1
    /// ```
    pub fn explain(mut self) -> Self {
        explain_node(&mut self.node.explain);
        self
    }

    /// `EXPLAIN` with a chosen output format. Combines with `explain_analyze`.
    ///
    /// ### Example
    ///
    /// ```
    /// use uniquery::node::ExplainFormat;
    /// use uniquery::builder::*;
    /// # use uniquery::compiler::PostgresDialect;
    ///
    /// let query = Delete::from("sessions")
    ///     .where_(col("user_id").eq(7))
    ///     .explain_format(ExplainFormat::Json);
    /// # assert_eq!(query.compile::<PostgresDialect>().unwrap().sql, r#"EXPLAIN (FORMAT JSON) DELETE FROM "sessions" WHERE "user_id" = $1"#);
    /// ```
    ///
    /// The generated SQL (PostgreSQL):
    ///
    /// ```sql
    /// EXPLAIN (FORMAT JSON) DELETE FROM "sessions" WHERE "user_id" = $1
    /// ```
    pub fn explain_format(mut self, format: ExplainFormat) -> Self {
        explain_node(&mut self.node.explain).format = Some(format);
        self
    }

    /// `EXPLAIN ANALYZE`, which **runs the statement** and reports actual timings. Not supported by SQLite.
    ///
    /// ### Example
    ///
    /// ```
    /// use uniquery::builder::*;
    /// # use uniquery::compiler::PostgresDialect;
    ///
    /// let query = Delete::from("sessions")
    ///     .where_(col("user_id").eq(7))
    ///     .explain_analyze();
    /// # assert_eq!(query.compile::<PostgresDialect>().unwrap().sql, r#"EXPLAIN (ANALYZE) DELETE FROM "sessions" WHERE "user_id" = $1"#);
    /// ```
    ///
    /// The generated SQL (PostgreSQL):
    ///
    /// ```sql
    /// EXPLAIN (ANALYZE) DELETE FROM "sessions" WHERE "user_id" = $1
    /// ```
    pub fn explain_analyze(mut self) -> Self {
        explain_node(&mut self.node.explain).options = Some(analyze());
        self
    }

    // ----- Finishing

    /// Appends raw SQL to the end of the statement. The text is not escaped, so never pass user input.
    ///
    /// ### Example
    ///
    /// ```
    /// use uniquery::builder::*;
    /// # use uniquery::compiler::PostgresDialect;
    ///
    /// let query = Delete::from("sessions")
    ///     .where_(col("user_id").eq(7))
    ///     .modifier("-- requested by billing");
    /// # assert_eq!(query.compile::<PostgresDialect>().unwrap().sql, r#"DELETE FROM "sessions" WHERE "user_id" = $1 -- requested by billing"#);
    /// ```
    ///
    /// The generated SQL (PostgreSQL):
    ///
    /// ```sql
    /// DELETE FROM "sessions" WHERE "user_id" = $1 -- requested by billing
    /// ```
    pub fn modifier(mut self, sql: impl Into<String>) -> Self {
        push_end_modifier(&mut self.node.end_modifiers, sql);
        self
    }

    /// Makes this statement the body of a common table expression marked `AS MATERIALIZED`, so it is computed once and stored. PostgreSQL only: SQLite accepts only queries inside `WITH`.
    ///
    /// ### Example
    ///
    /// ```
    /// use uniquery::builder::*;
    /// # use uniquery::compiler::PostgresDialect;
    ///
    /// let changed = Delete::from("sessions")
    ///     .where_(col("user_id").eq(7))
    ///     .returning("id");
    /// let query = Select::from("changed")
    ///     .with("changed", changed.materialized())
    ///     .select(count_all());
    /// # assert_eq!(query.compile::<PostgresDialect>().unwrap().sql, r#"WITH "changed" AS MATERIALIZED (DELETE FROM "sessions" WHERE "user_id" = $1 RETURNING "id") SELECT count(*) FROM "changed""#);
    /// ```
    ///
    /// The generated SQL (PostgreSQL):
    ///
    /// ```sql
    /// WITH "changed" AS MATERIALIZED (DELETE FROM "sessions" WHERE "user_id" = $1 RETURNING "id") SELECT count(*) FROM "changed"
    /// ```
    pub fn materialized(self) -> Cte {
        Cte::from(self).with_materialized(true)
    }

    /// Makes this statement the body of a common table expression marked `AS NOT MATERIALIZED`, so it is marked as such, although PostgreSQL ignores the mark on a statement that changes data. PostgreSQL only: SQLite accepts only queries inside `WITH`.
    ///
    /// ### Example
    ///
    /// ```
    /// use uniquery::builder::*;
    /// # use uniquery::compiler::PostgresDialect;
    ///
    /// let changed = Delete::from("sessions")
    ///     .where_(col("user_id").eq(7))
    ///     .returning("id");
    /// let query = Select::from("changed")
    ///     .with("changed", changed.not_materialized())
    ///     .select(count_all());
    /// # assert_eq!(query.compile::<PostgresDialect>().unwrap().sql, r#"WITH "changed" AS NOT MATERIALIZED (DELETE FROM "sessions" WHERE "user_id" = $1 RETURNING "id") SELECT count(*) FROM "changed""#);
    /// ```
    ///
    /// The generated SQL (PostgreSQL):
    ///
    /// ```sql
    /// WITH "changed" AS NOT MATERIALIZED (DELETE FROM "sessions" WHERE "user_id" = $1 RETURNING "id") SELECT count(*) FROM "changed"
    /// ```
    pub fn not_materialized(self) -> Cte {
        Cte::from(self).with_materialized(false)
    }

    /// Compiles the statement into SQL and bound parameters for a dialect. Returns an error only for safety checks, compiler limitations or constructs that cannot be represented faithfully.
    ///
    /// ### Example
    ///
    /// ```
    /// use uniquery::builder::*;
    /// use uniquery::compiler::PostgresDialect;
    ///
    /// let query = Delete::from("sessions")
    ///     .where_(col("user_id").eq(7));
    /// let compiled = query.compile::<PostgresDialect>().unwrap();
    /// # assert_eq!(compiled.sql, r#"DELETE FROM "sessions" WHERE "user_id" = $1"#);
    /// ```
    ///
    /// The generated SQL (PostgreSQL):
    ///
    /// ```sql
    /// DELETE FROM "sessions" WHERE "user_id" = $1
    /// ```
    pub fn compile<D: SqlCompiler>(&self) -> Result<CompiledQuery, CompileError> {
        D::compile_query(&self.node)
    }

    /// Compiles the statement for a dialect chosen at run time. See [`DialectKind`].
    pub fn compile_with(&self, dialect: DialectKind) -> Result<CompiledQuery, CompileError> {
        dialect.compile(&self.node)
    }

    /// Returns the finished syntax tree node, for inspection, transformation or custom compilers.
    ///
    /// ### Example
    ///
    /// ```
    /// use uniquery::builder::*;
    /// # use uniquery::compiler::PostgresDialect;
    ///
    /// let node = Delete::from("sessions")
    ///     .where_(col("user_id").eq(7));
    /// # assert_eq!(node.compile::<PostgresDialect>().unwrap().sql, r#"DELETE FROM "sessions" WHERE "user_id" = $1"#);
    /// ```
    ///
    /// The generated SQL (PostgreSQL):
    ///
    /// ```sql
    /// DELETE FROM "sessions" WHERE "user_id" = $1
    /// ```
    pub fn build(self) -> DeleteQueryNode {
        self.node
    }
}

// -------------------- Conversions --------------------

impl From<Delete> for OperationNode {
    fn from(builder: Delete) -> Self {
        builder.node.into()
    }
}

/// Re-enters the builder from a node, to inspect or extend it.
impl From<DeleteQueryNode> for Delete {
    fn from(node: DeleteQueryNode) -> Self {
        Self { node }
    }
}

impl From<Delete> for Cte {
    fn from(builder: Delete) -> Self {
        Cte::new(builder.node.into())
    }
}
