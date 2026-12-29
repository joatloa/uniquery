use super::{
    cte::{Cte, IntoCteName, empty_with, push_cte},
    join::Join,
    shared::{analyze, explain_node, limit_node, push_order_by},
};
use crate::{
    builder::{
        convert::*,
        expr::{Expr, add_where, and_into},
    },
    compiler::{CompileError, CompiledQuery, DialectKind, SqlCompiler},
    node::*,
};

// -------------------- Select --------------------

/// A `SELECT` statement.
///
/// Used where an expression or table is expected, it becomes a parenthesized
/// subquery.
///
/// ```
/// use uniquery::builder::{Select, expr::col};
/// let admins = Select::from("admins").select("user_id");
/// let query = Select::from("users")
///     .select("id")
///     .where_(col("id").in_(admins));
/// # let _ = query;
/// ```
#[derive(Debug, Clone, PartialEq)]
pub struct Select {
    node: SelectQueryNode,
}

impl Default for Select {
    fn default() -> Self {
        Self {
            node: SelectQueryNode {
                from: None,
                selections: None,
                distinct_on: None,
                joins: None,
                group_by: None,
                order_by: None,
                filter: None,
                front_modifiers: None,
                end_modifiers: None,
                limit: None,
                offset: None,
                with: None,
                having: None,
                explain: None,
                set_operations: None,
                fetch: None,
                top: None,
            },
        }
    }
}

impl Select {
    // ----- Construction

    /// Creates a `SELECT` with no `FROM` clause, for computing values or for the anchor of a recursive query.
    ///
    /// ### Example
    ///
    /// ```
    /// use uniquery::builder::*;
    /// # use uniquery::compiler::PostgresDialect;
    ///
    /// let query = Select::new().select((val(1).as_("id"), val("root").as_("name")));
    /// # assert_eq!(query.compile::<PostgresDialect>().unwrap().sql, r#"SELECT $1 AS "id", $2 AS "name""#);
    /// ```
    ///
    /// The generated SQL (PostgreSQL):
    ///
    /// ```sql
    /// SELECT $1 AS "id", $2 AS "name"
    /// ```
    pub fn new() -> Self {
        Self::default()
    }

    /// Creates a `SELECT` reading from one or more tables. A table can carry an alias (`"posts as p"`) or be a subquery.
    ///
    /// ### Example
    ///
    /// ```
    /// use uniquery::builder::*;
    /// # use uniquery::compiler::PostgresDialect;
    ///
    /// let query = Select::from("users as u").select(("u.id", "u.email"));
    /// # assert_eq!(query.compile::<PostgresDialect>().unwrap().sql, r#"SELECT "u"."id", "u"."email" FROM "users" AS "u""#);
    /// ```
    ///
    /// The generated SQL (PostgreSQL):
    ///
    /// ```sql
    /// SELECT "u"."id", "u"."email" FROM "users" AS "u"
    /// ```
    pub fn from(tables: impl IntoTables) -> Self {
        let mut select = Self::new();
        select.node.from = Some(FromNode {
            froms: tables.into_tables(),
        });
        select
    }

    // ----- Common Table Expressions

    /// Adds a common table expression to the `SELECT` with `WITH`. Repeated calls append. A name can list its columns: `("recent", ["id"])`.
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
    /// let query = Select::from("orders")
    ///     .select(("id", "total"))
    ///     .with("recent", recent)
    ///     .where_(col("user_id").in_(Select::from("recent").select("id")));
    /// # assert_eq!(query.compile::<PostgresDialect>().unwrap().sql, r#"WITH "recent" AS (SELECT "id" FROM "users" WHERE "created_at" > $1) SELECT "id", "total" FROM "orders" WHERE "user_id" IN (SELECT "id" FROM "recent")"#);
    /// ```
    ///
    /// The generated SQL (PostgreSQL):
    ///
    /// ```sql
    /// WITH "recent" AS (SELECT "id" FROM "users" WHERE "created_at" > $1) SELECT "id", "total" FROM "orders" WHERE "user_id" IN (SELECT "id" FROM "recent")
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
    /// let query = Select::from("orders")
    ///     .select(("id", "total"))
    ///     .with(("tree", ["id"]), tree)
    ///     .with_recursive()
    ///     .where_(col("category_id").in_(Select::from("tree").select("id")));
    /// # assert_eq!(query.compile::<PostgresDialect>().unwrap().sql, r#"WITH RECURSIVE "tree"("id") AS (SELECT "id" FROM "categories" WHERE "id" = $1 UNION ALL SELECT "categories"."id" FROM "tree" INNER JOIN "categories" ON "categories"."parent_id" = "tree"."id") SELECT "id", "total" FROM "orders" WHERE "category_id" IN (SELECT "id" FROM "tree")"#);
    /// ```
    ///
    /// The generated SQL (PostgreSQL):
    ///
    /// ```sql
    /// WITH RECURSIVE "tree"("id") AS (SELECT "id" FROM "categories" WHERE "id" = $1 UNION ALL SELECT "categories"."id" FROM "tree" INNER JOIN "categories" ON "categories"."parent_id" = "tree"."id") SELECT "id", "total" FROM "orders" WHERE "category_id" IN (SELECT "id" FROM "tree")
    /// ```
    pub fn with_recursive(mut self) -> Self {
        self.node.with.get_or_insert_with(empty_with).recursive = Some(true);
        self
    }

    // ----- Selections

    /// Adds items to the select list: columns, expressions, aliases or `*`. Repeated calls append.
    ///
    /// ### Example
    ///
    /// ```
    /// use uniquery::builder::*;
    /// # use uniquery::compiler::PostgresDialect;
    ///
    /// let query = Select::from("orders")
    ///     .select(("id", col("total").mul(col("quantity")).as_("amount")));
    /// # assert_eq!(query.compile::<PostgresDialect>().unwrap().sql, r#"SELECT "id", "total" * "quantity" AS "amount" FROM "orders""#);
    /// ```
    ///
    /// The generated SQL (PostgreSQL):
    ///
    /// ```sql
    /// SELECT "id", "total" * "quantity" AS "amount" FROM "orders"
    /// ```
    pub fn select(mut self, selections: impl IntoSelections) -> Self {
        self.node
            .selections
            .get_or_insert_with(Vec::new)
            .extend(selections.into_selections());
        self
    }

    /// Removes duplicate rows with `SELECT DISTINCT`. Calling it twice changes nothing.
    ///
    /// ### Example
    ///
    /// ```
    /// use uniquery::builder::*;
    /// # use uniquery::compiler::PostgresDialect;
    ///
    /// let query = Select::from("customers").select("country").distinct();
    /// # assert_eq!(query.compile::<PostgresDialect>().unwrap().sql, r#"SELECT DISTINCT "country" FROM "customers""#);
    /// ```
    ///
    /// The generated SQL (PostgreSQL):
    ///
    /// ```sql
    /// SELECT DISTINCT "country" FROM "customers"
    /// ```
    pub fn distinct(mut self) -> Self {
        let modifiers = self.node.front_modifiers.get_or_insert_with(Vec::new);
        let distinct = Some(SelectModifier::Distinct);
        if !modifiers.iter().any(|m| m.modifier == distinct) {
            modifiers.push(SelectModifierNode {
                modifier: distinct,
                raw_modifier: None,
                of: None,
            });
        }
        self
    }

    /// Keeps the first row for each distinct value of the expressions, following `order_by`. Replaces an earlier call. PostgreSQL only.
    ///
    /// ### Example
    ///
    /// ```
    /// use uniquery::builder::*;
    /// # use uniquery::compiler::PostgresDialect;
    ///
    /// let query = Select::from("orders")
    ///     .select(("customer_id", "id", "created_at"))
    ///     .distinct_on("customer_id")
    ///     .order_by(("customer_id", col("created_at").desc()));
    /// # assert_eq!(query.compile::<PostgresDialect>().unwrap().sql, r#"SELECT DISTINCT ON ("customer_id") "customer_id", "id", "created_at" FROM "orders" ORDER BY "customer_id", "created_at" DESC"#);
    /// ```
    ///
    /// The generated SQL (PostgreSQL):
    ///
    /// ```sql
    /// SELECT DISTINCT ON ("customer_id") "customer_id", "id", "created_at" FROM "orders" ORDER BY "customer_id", "created_at" DESC
    /// ```
    pub fn distinct_on(mut self, expressions: impl IntoExprs) -> Self {
        self.node.distinct_on = Some(
            expressions
                .into_exprs()
                .into_iter()
                .map(Into::into)
                .collect(),
        );
        self
    }

    // ----- Filtering

    /// Filters rows with `WHERE`. Repeated calls are joined with `AND`; build `OR` conditions with `Expr::or`.
    ///
    /// ### Example
    ///
    /// ```
    /// use uniquery::builder::*;
    /// # use uniquery::compiler::PostgresDialect;
    ///
    /// let query = Select::from("orders")
    ///     .select(("id", "total"))
    ///     .where_(col("status").eq("paid"))
    ///     .where_(col("region").eq("eu").or(col("region").eq("uk")));
    /// # assert_eq!(query.compile::<PostgresDialect>().unwrap().sql, r#"SELECT "id", "total" FROM "orders" WHERE "status" = $1 AND ("region" = $2 OR "region" = $3)"#);
    /// ```
    ///
    /// The generated SQL (PostgreSQL):
    ///
    /// ```sql
    /// SELECT "id", "total" FROM "orders" WHERE "status" = $1 AND ("region" = $2 OR "region" = $3)
    /// ```
    pub fn where_(mut self, condition: impl Into<Expr>) -> Self {
        add_where(&mut self.node.filter, condition);
        self
    }

    // ----- Joins

    /// Adds a `Join` value, which can be built once and shared between queries.
    ///
    /// ### Example
    ///
    /// ```
    /// use uniquery::builder::*;
    /// # use uniquery::compiler::PostgresDialect;
    ///
    /// let region = Join::left("regions", col("regions.id").eq(col("orders.region_id")));
    /// let query = Select::from("orders")
    ///     .select(("id", "total"))
    ///     .join(region);
    /// # assert_eq!(query.compile::<PostgresDialect>().unwrap().sql, r#"SELECT "id", "total" FROM "orders" LEFT JOIN "regions" ON "regions"."id" = "orders"."region_id""#);
    /// ```
    ///
    /// The generated SQL (PostgreSQL):
    ///
    /// ```sql
    /// SELECT "id", "total" FROM "orders" LEFT JOIN "regions" ON "regions"."id" = "orders"."region_id"
    /// ```
    pub fn join(mut self, join: Join) -> Self {
        self.node
            .joins
            .get_or_insert_with(Vec::new)
            .push(join.into());
        self
    }

    /// Adds an `INNER JOIN`, keeping only rows with a match. Repeated calls append.
    ///
    /// ### Example
    ///
    /// ```
    /// use uniquery::builder::*;
    /// # use uniquery::compiler::PostgresDialect;
    ///
    /// let query = Select::from("orders")
    ///     .select(("id", "total"))
    ///     .inner_join("regions", col("regions.id").eq(col("orders.region_id")));
    /// # assert_eq!(query.compile::<PostgresDialect>().unwrap().sql, r#"SELECT "id", "total" FROM "orders" INNER JOIN "regions" ON "regions"."id" = "orders"."region_id""#);
    /// ```
    ///
    /// The generated SQL (PostgreSQL):
    ///
    /// ```sql
    /// SELECT "id", "total" FROM "orders" INNER JOIN "regions" ON "regions"."id" = "orders"."region_id"
    /// ```
    pub fn inner_join(self, table: impl IntoTable, on: impl Into<Expr>) -> Self {
        self.join(Join::inner(table, on))
    }

    /// Adds a `LEFT JOIN`, keeping rows that have no match. Repeated calls append.
    ///
    /// ### Example
    ///
    /// ```
    /// use uniquery::builder::*;
    /// # use uniquery::compiler::PostgresDialect;
    ///
    /// let query = Select::from("orders")
    ///     .select(("id", "total"))
    ///     .left_join("regions", col("regions.id").eq(col("orders.region_id")));
    /// # assert_eq!(query.compile::<PostgresDialect>().unwrap().sql, r#"SELECT "id", "total" FROM "orders" LEFT JOIN "regions" ON "regions"."id" = "orders"."region_id""#);
    /// ```
    ///
    /// The generated SQL (PostgreSQL):
    ///
    /// ```sql
    /// SELECT "id", "total" FROM "orders" LEFT JOIN "regions" ON "regions"."id" = "orders"."region_id"
    /// ```
    pub fn left_join(self, table: impl IntoTable, on: impl Into<Expr>) -> Self {
        self.join(Join::left(table, on))
    }

    /// Adds a `RIGHT JOIN`, keeping every row of the joined table. SQLite needs 3.39 or later. Repeated calls append.
    ///
    /// ### Example
    ///
    /// ```
    /// use uniquery::builder::*;
    /// # use uniquery::compiler::PostgresDialect;
    ///
    /// let query = Select::from("orders")
    ///     .select(("id", "total"))
    ///     .right_join("regions", col("regions.id").eq(col("orders.region_id")));
    /// # assert_eq!(query.compile::<PostgresDialect>().unwrap().sql, r#"SELECT "id", "total" FROM "orders" RIGHT JOIN "regions" ON "regions"."id" = "orders"."region_id""#);
    /// ```
    ///
    /// The generated SQL (PostgreSQL):
    ///
    /// ```sql
    /// SELECT "id", "total" FROM "orders" RIGHT JOIN "regions" ON "regions"."id" = "orders"."region_id"
    /// ```
    pub fn right_join(self, table: impl IntoTable, on: impl Into<Expr>) -> Self {
        self.join(Join::right(table, on))
    }

    /// Adds a `FULL JOIN`, keeping unmatched rows of both sides. Not supported by MySQL. Repeated calls append.
    ///
    /// ### Example
    ///
    /// ```
    /// use uniquery::builder::*;
    /// # use uniquery::compiler::PostgresDialect;
    ///
    /// let query = Select::from("orders")
    ///     .select(("id", "total"))
    ///     .full_join("regions", col("regions.id").eq(col("orders.region_id")));
    /// # assert_eq!(query.compile::<PostgresDialect>().unwrap().sql, r#"SELECT "id", "total" FROM "orders" FULL JOIN "regions" ON "regions"."id" = "orders"."region_id""#);
    /// ```
    ///
    /// The generated SQL (PostgreSQL):
    ///
    /// ```sql
    /// SELECT "id", "total" FROM "orders" FULL JOIN "regions" ON "regions"."id" = "orders"."region_id"
    /// ```
    pub fn full_join(self, table: impl IntoTable, on: impl Into<Expr>) -> Self {
        self.join(Join::full(table, on))
    }

    /// Adds a `CROSS JOIN`, pairing every row with every row. Repeated calls append.
    ///
    /// ### Example
    ///
    /// ```
    /// use uniquery::builder::*;
    /// # use uniquery::compiler::PostgresDialect;
    ///
    /// let query = Select::from("orders")
    ///     .select(("id", "total"))
    ///     .cross_join("settings");
    /// # assert_eq!(query.compile::<PostgresDialect>().unwrap().sql, r#"SELECT "id", "total" FROM "orders" CROSS JOIN "settings""#);
    /// ```
    ///
    /// The generated SQL (PostgreSQL):
    ///
    /// ```sql
    /// SELECT "id", "total" FROM "orders" CROSS JOIN "settings"
    /// ```
    pub fn cross_join(self, table: impl IntoTable) -> Self {
        self.join(Join::cross(table))
    }

    /// Adds an `INNER JOIN LATERAL`, whose subquery may read earlier tables. Not supported by SQLite.
    ///
    /// ### Example
    ///
    /// ```
    /// use uniquery::builder::*;
    /// # use uniquery::compiler::PostgresDialect;
    ///
    /// let latest = Select::from("audits")
    ///     .select("id")
    ///     .where_(col("audits.owner_id").eq(col("orders.id")))
    ///     .limit(1);
    /// let query = Select::from("orders")
    ///     .select(("id", "total"))
    ///     .inner_join_lateral(latest.as_("a"), lit(true));
    /// # assert_eq!(query.compile::<PostgresDialect>().unwrap().sql, r#"SELECT "id", "total" FROM "orders" INNER JOIN LATERAL (SELECT "id" FROM "audits" WHERE "audits"."owner_id" = "orders"."id" LIMIT $1) AS "a" ON TRUE"#);
    /// ```
    ///
    /// The generated SQL (PostgreSQL):
    ///
    /// ```sql
    /// SELECT "id", "total" FROM "orders" INNER JOIN LATERAL (SELECT "id" FROM "audits" WHERE "audits"."owner_id" = "orders"."id" LIMIT $1) AS "a" ON TRUE
    /// ```
    pub fn inner_join_lateral(self, table: impl IntoTable, on: impl Into<Expr>) -> Self {
        self.join(Join::inner_lateral(table, on))
    }

    /// Adds a `LEFT JOIN LATERAL`. Use `lit(true)` for an unconditional join. Not supported by SQLite.
    ///
    /// ### Example
    ///
    /// ```
    /// use uniquery::builder::*;
    /// # use uniquery::compiler::PostgresDialect;
    ///
    /// let latest = Select::from("audits")
    ///     .select("id")
    ///     .where_(col("audits.owner_id").eq(col("orders.id")))
    ///     .limit(1);
    /// let query = Select::from("orders")
    ///     .select(("id", "total"))
    ///     .left_join_lateral(latest.as_("a"), lit(true));
    /// # assert_eq!(query.compile::<PostgresDialect>().unwrap().sql, r#"SELECT "id", "total" FROM "orders" LEFT JOIN LATERAL (SELECT "id" FROM "audits" WHERE "audits"."owner_id" = "orders"."id" LIMIT $1) AS "a" ON TRUE"#);
    /// ```
    ///
    /// The generated SQL (PostgreSQL):
    ///
    /// ```sql
    /// SELECT "id", "total" FROM "orders" LEFT JOIN LATERAL (SELECT "id" FROM "audits" WHERE "audits"."owner_id" = "orders"."id" LIMIT $1) AS "a" ON TRUE
    /// ```
    pub fn left_join_lateral(self, table: impl IntoTable, on: impl Into<Expr>) -> Self {
        self.join(Join::left_lateral(table, on))
    }

    /// Adds a `CROSS JOIN LATERAL`. Not supported by SQLite.
    ///
    /// ### Example
    ///
    /// ```
    /// use uniquery::builder::*;
    /// # use uniquery::compiler::PostgresDialect;
    ///
    /// let latest = Select::from("audits")
    ///     .select("id")
    ///     .where_(col("audits.owner_id").eq(col("orders.id")))
    ///     .limit(1);
    /// let query = Select::from("orders")
    ///     .select(("id", "total"))
    ///     .cross_join_lateral(latest.as_("a"));
    /// # assert_eq!(query.compile::<PostgresDialect>().unwrap().sql, r#"SELECT "id", "total" FROM "orders" CROSS JOIN LATERAL (SELECT "id" FROM "audits" WHERE "audits"."owner_id" = "orders"."id" LIMIT $1) AS "a""#);
    /// ```
    ///
    /// The generated SQL (PostgreSQL):
    ///
    /// ```sql
    /// SELECT "id", "total" FROM "orders" CROSS JOIN LATERAL (SELECT "id" FROM "audits" WHERE "audits"."owner_id" = "orders"."id" LIMIT $1) AS "a"
    /// ```
    pub fn cross_join_lateral(self, table: impl IntoTable) -> Self {
        self.join(Join::cross_lateral(table))
    }

    // ----- Grouping

    /// Groups rows for aggregation with `GROUP BY`. Repeated calls append.
    ///
    /// ### Example
    ///
    /// ```
    /// use uniquery::builder::*;
    /// # use uniquery::compiler::PostgresDialect;
    ///
    /// let query = Select::from("orders")
    ///     .select(("customer_id", sum("total").as_("spent")))
    ///     .group_by("customer_id");
    /// # assert_eq!(query.compile::<PostgresDialect>().unwrap().sql, r#"SELECT "customer_id", sum("total") AS "spent" FROM "orders" GROUP BY "customer_id""#);
    /// ```
    ///
    /// The generated SQL (PostgreSQL):
    ///
    /// ```sql
    /// SELECT "customer_id", sum("total") AS "spent" FROM "orders" GROUP BY "customer_id"
    /// ```
    pub fn group_by(mut self, expressions: impl IntoExprs) -> Self {
        self.node
            .group_by
            .get_or_insert_with(|| GroupByNode { items: Vec::new() })
            .items
            .extend(
                expressions
                    .into_exprs()
                    .into_iter()
                    .map(|e| GroupByItemNode {
                        group_by: Box::new(e.into()),
                    }),
            );
        self
    }

    /// Filters groups with `HAVING`, after aggregation. Repeated calls are joined with `AND`.
    ///
    /// ### Example
    ///
    /// ```
    /// use uniquery::builder::*;
    /// # use uniquery::compiler::PostgresDialect;
    ///
    /// let query = Select::from("orders")
    ///     .select(("customer_id", count_all().as_("orders")))
    ///     .group_by("customer_id")
    ///     .having(Expr::from(count_all()).gt(5));
    /// # assert_eq!(query.compile::<PostgresDialect>().unwrap().sql, r#"SELECT "customer_id", count(*) AS "orders" FROM "orders" GROUP BY "customer_id" HAVING count(*) > $1"#);
    /// ```
    ///
    /// The generated SQL (PostgreSQL):
    ///
    /// ```sql
    /// SELECT "customer_id", count(*) AS "orders" FROM "orders" GROUP BY "customer_id" HAVING count(*) > $1
    /// ```
    pub fn having(mut self, condition: impl Into<Expr>) -> Self {
        let existing = self.node.having.take().map(|node| *node.having);
        self.node.having = Some(HavingNode {
            having: Box::new(and_into(existing, condition.into())),
        });
        self
    }

    // ----- Ordering

    /// Orders the rows with `ORDER BY`. Repeated calls append.
    ///
    /// ### Example
    ///
    /// ```
    /// use uniquery::builder::*;
    /// # use uniquery::compiler::PostgresDialect;
    ///
    /// let query = Select::from("orders")
    ///     .select(("id", "total"))
    ///     .where_(col("status").eq("paid"))
    ///     .order_by((col("created_at").desc(), "id"));
    /// # assert_eq!(query.compile::<PostgresDialect>().unwrap().sql, r#"SELECT "id", "total" FROM "orders" WHERE "status" = $1 ORDER BY "created_at" DESC, "id""#);
    /// ```
    ///
    /// The generated SQL (PostgreSQL):
    ///
    /// ```sql
    /// SELECT "id", "total" FROM "orders" WHERE "status" = $1 ORDER BY "created_at" DESC, "id"
    /// ```
    pub fn order_by(mut self, items: impl IntoSortKeys) -> Self {
        push_order_by(&mut self.node.order_by, items);
        self
    }

    // ----- Paging

    /// Caps the number of rows with `LIMIT`. Replaces an earlier limit.
    ///
    /// ### Example
    ///
    /// ```
    /// use uniquery::builder::*;
    /// # use uniquery::compiler::PostgresDialect;
    ///
    /// let query = Select::from("orders")
    ///     .select(("id", "total"))
    ///     .where_(col("status").eq("paid"))
    ///     .limit(100);
    /// # assert_eq!(query.compile::<PostgresDialect>().unwrap().sql, r#"SELECT "id", "total" FROM "orders" WHERE "status" = $1 LIMIT $2"#);
    /// ```
    ///
    /// The generated SQL (PostgreSQL):
    ///
    /// ```sql
    /// SELECT "id", "total" FROM "orders" WHERE "status" = $1 LIMIT $2
    /// ```
    pub fn limit(mut self, rows: impl IntoValue) -> Self {
        self.node.limit = Some(limit_node(rows));
        self
    }

    /// Skips rows with `OFFSET`. Replaces an earlier offset. SQLite and MySQL accept it only together with `limit`.
    ///
    /// ### Example
    ///
    /// ```
    /// use uniquery::builder::*;
    /// # use uniquery::compiler::PostgresDialect;
    ///
    /// let query = Select::from("posts")
    ///     .select("title")
    ///     .order_by("id")
    ///     .limit(20)
    ///     .offset(40);
    /// # assert_eq!(query.compile::<PostgresDialect>().unwrap().sql, r#"SELECT "title" FROM "posts" ORDER BY "id" LIMIT $1 OFFSET $2"#);
    /// ```
    ///
    /// The generated SQL (PostgreSQL):
    ///
    /// ```sql
    /// SELECT "title" FROM "posts" ORDER BY "id" LIMIT $1 OFFSET $2
    /// ```
    pub fn offset(mut self, rows: impl IntoValue) -> Self {
        self.node.offset = Some(OffsetNode {
            offset: Box::new(rows.into_value().into()),
        });
        self
    }

    fn fetch(mut self, rows: u32, modifier: FetchModifier) -> Self {
        self.node.fetch = Some(FetchNode {
            row_count: ValueNode::from(SqlValue::Int(rows.into())),
            modifier,
        });
        self
    }

    /// Returns at most `rows` rows with the standard `FETCH NEXT` clause. Replaces an earlier `fetch_*` call. Not supported by SQLite or MySQL; use `limit` there.
    ///
    /// ### Example
    ///
    /// ```
    /// use uniquery::builder::*;
    /// # use uniquery::compiler::PostgresDialect;
    ///
    /// let query = Select::from("products")
    ///     .select("name")
    ///     .order_by("price")
    ///     .fetch_first(5);
    /// # assert_eq!(query.compile::<PostgresDialect>().unwrap().sql, r#"SELECT "name" FROM "products" ORDER BY "price" FETCH NEXT $1 ROWS ONLY"#);
    /// ```
    ///
    /// The generated SQL (PostgreSQL):
    ///
    /// ```sql
    /// SELECT "name" FROM "products" ORDER BY "price" FETCH NEXT $1 ROWS ONLY
    /// ```
    pub fn fetch_first(self, rows: u32) -> Self {
        self.fetch(rows, FetchModifier::Only)
    }

    /// Like `fetch_first`, but also returns rows that tie with the last one. Needs `order_by`. PostgreSQL only.
    ///
    /// ### Example
    ///
    /// ```
    /// use uniquery::builder::*;
    /// # use uniquery::compiler::PostgresDialect;
    ///
    /// let query = Select::from("scores")
    ///     .select(("player", "points"))
    ///     .order_by(col("points").desc())
    ///     .fetch_first_with_ties(3);
    /// # assert_eq!(query.compile::<PostgresDialect>().unwrap().sql, r#"SELECT "player", "points" FROM "scores" ORDER BY "points" DESC FETCH NEXT $1 ROWS WITH TIES"#);
    /// ```
    ///
    /// The generated SQL (PostgreSQL):
    ///
    /// ```sql
    /// SELECT "player", "points" FROM "scores" ORDER BY "points" DESC FETCH NEXT $1 ROWS WITH TIES
    /// ```
    pub fn fetch_first_with_ties(self, rows: u32) -> Self {
        self.fetch(rows, FetchModifier::WithTies)
    }

    // ----- Set Operations

    fn set_operation(mut self, operator: SetOperator, all: bool, other: Select) -> Self {
        self.node
            .set_operations
            .get_or_insert_with(Vec::new)
            .push(SetOperationNode {
                operator,
                all,
                expression: Box::new(other.into()),
            });
        self
    }

    /// Combines the rows of two queries with `UNION`, removing duplicates. Repeated calls append.
    ///
    /// ### Example
    ///
    /// ```
    /// use uniquery::builder::*;
    /// # use uniquery::compiler::PostgresDialect;
    ///
    /// let query = Select::from("customers")
    ///     .select("email")
    ///     .union(Select::from("suppliers").select("email"));
    /// # assert_eq!(query.compile::<PostgresDialect>().unwrap().sql, r#"SELECT "email" FROM "customers" UNION SELECT "email" FROM "suppliers""#);
    /// ```
    ///
    /// The generated SQL (PostgreSQL):
    ///
    /// ```sql
    /// SELECT "email" FROM "customers" UNION SELECT "email" FROM "suppliers"
    /// ```
    pub fn union(self, other: Select) -> Self {
        self.set_operation(SetOperator::Union, false, other)
    }

    /// Combines the rows of two queries with `UNION ALL`, keeping duplicates. Repeated calls append.
    ///
    /// ### Example
    ///
    /// ```
    /// use uniquery::builder::*;
    /// # use uniquery::compiler::PostgresDialect;
    ///
    /// let query = Select::from("web_orders")
    ///     .select(("id", "total"))
    ///     .union_all(Select::from("store_orders").select(("id", "total")));
    /// # assert_eq!(query.compile::<PostgresDialect>().unwrap().sql, r#"SELECT "id", "total" FROM "web_orders" UNION ALL SELECT "id", "total" FROM "store_orders""#);
    /// ```
    ///
    /// The generated SQL (PostgreSQL):
    ///
    /// ```sql
    /// SELECT "id", "total" FROM "web_orders" UNION ALL SELECT "id", "total" FROM "store_orders"
    /// ```
    pub fn union_all(self, other: Select) -> Self {
        self.set_operation(SetOperator::Union, true, other)
    }

    /// Keeps the rows both queries return, with `INTERSECT`. Repeated calls append. MySQL needs 8.0.31 or later.
    ///
    /// ### Example
    ///
    /// ```
    /// use uniquery::builder::*;
    /// # use uniquery::compiler::PostgresDialect;
    ///
    /// let query = Select::from("newsletter")
    ///     .select("email")
    ///     .intersect(Select::from("customers").select("email"));
    /// # assert_eq!(query.compile::<PostgresDialect>().unwrap().sql, r#"SELECT "email" FROM "newsletter" INTERSECT SELECT "email" FROM "customers""#);
    /// ```
    ///
    /// The generated SQL (PostgreSQL):
    ///
    /// ```sql
    /// SELECT "email" FROM "newsletter" INTERSECT SELECT "email" FROM "customers"
    /// ```
    pub fn intersect(self, other: Select) -> Self {
        self.set_operation(SetOperator::Intersect, false, other)
    }

    /// Keeps the rows the other query does not return, with `EXCEPT`. Repeated calls append. MySQL needs 8.0.31 or later.
    ///
    /// ### Example
    ///
    /// ```
    /// use uniquery::builder::*;
    /// # use uniquery::compiler::PostgresDialect;
    ///
    /// let query = Select::from("users")
    ///     .select("id")
    ///     .except(Select::from("banned_users").select("user_id"));
    /// # assert_eq!(query.compile::<PostgresDialect>().unwrap().sql, r#"SELECT "id" FROM "users" EXCEPT SELECT "user_id" FROM "banned_users""#);
    /// ```
    ///
    /// The generated SQL (PostgreSQL):
    ///
    /// ```sql
    /// SELECT "id" FROM "users" EXCEPT SELECT "user_id" FROM "banned_users"
    /// ```
    pub fn except(self, other: Select) -> Self {
        self.set_operation(SetOperator::Except, false, other)
    }

    // ----- Row Locking

    fn lock(mut self, modifier: SelectModifier) -> Self {
        let modifiers = self.node.end_modifiers.get_or_insert_with(Vec::new);
        if !modifiers.iter().any(|m| m.modifier == Some(modifier)) {
            modifiers.push(SelectModifierNode {
                modifier: Some(modifier),
                raw_modifier: None,
                of: None,
            });
        }
        self
    }

    /// Locks the selected rows against changes and other locks with `FOR UPDATE`. Calling it twice changes nothing. Not supported by SQLite.
    ///
    /// ### Example
    ///
    /// ```
    /// use uniquery::builder::*;
    /// # use uniquery::compiler::PostgresDialect;
    ///
    /// let query = Select::from("accounts")
    ///     .select("balance")
    ///     .where_(col("id").eq(7))
    ///     .for_update();
    /// # assert_eq!(query.compile::<PostgresDialect>().unwrap().sql, r#"SELECT "balance" FROM "accounts" WHERE "id" = $1 FOR UPDATE"#);
    /// ```
    ///
    /// The generated SQL (PostgreSQL):
    ///
    /// ```sql
    /// SELECT "balance" FROM "accounts" WHERE "id" = $1 FOR UPDATE
    /// ```
    pub fn for_update(self) -> Self {
        self.lock(SelectModifier::ForUpdate)
    }

    /// Locks the selected rows against changes, while others may still read-lock them, with `FOR SHARE`. Not supported by SQLite.
    ///
    /// ### Example
    ///
    /// ```
    /// use uniquery::builder::*;
    /// # use uniquery::compiler::PostgresDialect;
    ///
    /// let query = Select::from("products")
    ///     .select("price")
    ///     .where_(col("id").eq(7))
    ///     .for_share();
    /// # assert_eq!(query.compile::<PostgresDialect>().unwrap().sql, r#"SELECT "price" FROM "products" WHERE "id" = $1 FOR SHARE"#);
    /// ```
    ///
    /// The generated SQL (PostgreSQL):
    ///
    /// ```sql
    /// SELECT "price" FROM "products" WHERE "id" = $1 FOR SHARE
    /// ```
    pub fn for_share(self) -> Self {
        self.lock(SelectModifier::ForShare)
    }

    /// Like `for_update`, but does not block inserts that reference the rows by foreign key. PostgreSQL only.
    ///
    /// ### Example
    ///
    /// ```
    /// use uniquery::builder::*;
    /// # use uniquery::compiler::PostgresDialect;
    ///
    /// let query = Select::from("accounts")
    ///     .select("balance")
    ///     .where_(col("id").eq(7))
    ///     .for_no_key_update();
    /// # assert_eq!(query.compile::<PostgresDialect>().unwrap().sql, r#"SELECT "balance" FROM "accounts" WHERE "id" = $1 FOR NO KEY UPDATE"#);
    /// ```
    ///
    /// The generated SQL (PostgreSQL):
    ///
    /// ```sql
    /// SELECT "balance" FROM "accounts" WHERE "id" = $1 FOR NO KEY UPDATE
    /// ```
    pub fn for_no_key_update(self) -> Self {
        self.lock(SelectModifier::ForNoKeyUpdate)
    }

    /// The weakest row lock, `FOR KEY SHARE`: it only blocks deletes and key changes. PostgreSQL only.
    ///
    /// ### Example
    ///
    /// ```
    /// use uniquery::builder::*;
    /// # use uniquery::compiler::PostgresDialect;
    ///
    /// let query = Select::from("users")
    ///     .select("id")
    ///     .where_(col("id").eq(7))
    ///     .for_key_share();
    /// # assert_eq!(query.compile::<PostgresDialect>().unwrap().sql, r#"SELECT "id" FROM "users" WHERE "id" = $1 FOR KEY SHARE"#);
    /// ```
    ///
    /// The generated SQL (PostgreSQL):
    ///
    /// ```sql
    /// SELECT "id" FROM "users" WHERE "id" = $1 FOR KEY SHARE
    /// ```
    pub fn for_key_share(self) -> Self {
        self.lock(SelectModifier::ForKeyShare)
    }

    /// Restricts the latest `FOR ...` lock to the named tables with `OF`. Without a lock the query does not compile.
    ///
    /// ### Example
    ///
    /// ```
    /// use uniquery::builder::*;
    /// # use uniquery::compiler::PostgresDialect;
    ///
    /// let query = Select::from("orders as o")
    ///     .select(("o.id", "c.name"))
    ///     .inner_join("customers as c", col("c.id").eq(col("o.customer_id")))
    ///     .for_update()
    ///     .lock_of("o");
    /// # assert_eq!(query.compile::<PostgresDialect>().unwrap().sql, r#"SELECT "o"."id", "c"."name" FROM "orders" AS "o" INNER JOIN "customers" AS "c" ON "c"."id" = "o"."customer_id" FOR UPDATE OF "o""#);
    /// ```
    ///
    /// The generated SQL (PostgreSQL):
    ///
    /// ```sql
    /// SELECT "o"."id", "c"."name" FROM "orders" AS "o" INNER JOIN "customers" AS "c" ON "c"."id" = "o"."customer_id" FOR UPDATE OF "o"
    /// ```
    pub fn lock_of(mut self, tables: impl IntoTables) -> Self {
        let tables = tables.into_tables();
        let modifiers = self.node.end_modifiers.get_or_insert_with(Vec::new);
        let lock = modifiers.iter_mut().rev().find(|m| {
            matches!(
                m.modifier,
                Some(
                    SelectModifier::ForUpdate
                        | SelectModifier::ForNoKeyUpdate
                        | SelectModifier::ForShare
                        | SelectModifier::ForKeyShare
                )
            )
        });
        match lock {
            Some(lock) => lock.of.get_or_insert_with(Vec::new).extend(tables),
            // An empty name, which `compile_query` rejects.
            None => modifiers.push(SelectModifierNode {
                modifier: None,
                raw_modifier: Some(Box::new(crate::builder::expr::table("").into())),
                of: None,
            }),
        }
        self
    }

    /// Skips rows that are already locked instead of waiting, typically for job queues. Call it after a lock. Not supported by SQLite.
    ///
    /// ### Example
    ///
    /// ```
    /// use uniquery::builder::*;
    /// # use uniquery::compiler::PostgresDialect;
    ///
    /// let query = Select::from("jobs")
    ///     .select("id")
    ///     .where_(col("state").eq("queued"))
    ///     .order_by("id")
    ///     .limit(10)
    ///     .for_update()
    ///     .skip_locked();
    /// # assert_eq!(query.compile::<PostgresDialect>().unwrap().sql, r#"SELECT "id" FROM "jobs" WHERE "state" = $1 ORDER BY "id" LIMIT $2 FOR UPDATE SKIP LOCKED"#);
    /// ```
    ///
    /// The generated SQL (PostgreSQL):
    ///
    /// ```sql
    /// SELECT "id" FROM "jobs" WHERE "state" = $1 ORDER BY "id" LIMIT $2 FOR UPDATE SKIP LOCKED
    /// ```
    pub fn skip_locked(self) -> Self {
        self.lock(SelectModifier::SkipLocked)
    }

    /// Fails immediately instead of waiting when a row is already locked. Call it after a lock. Not supported by SQLite.
    ///
    /// ### Example
    ///
    /// ```
    /// use uniquery::builder::*;
    /// # use uniquery::compiler::PostgresDialect;
    ///
    /// let query = Select::from("seats")
    ///     .select("id")
    ///     .where_(col("number").eq("12A"))
    ///     .for_update()
    ///     .no_wait();
    /// # assert_eq!(query.compile::<PostgresDialect>().unwrap().sql, r#"SELECT "id" FROM "seats" WHERE "number" = $1 FOR UPDATE NOWAIT"#);
    /// ```
    ///
    /// The generated SQL (PostgreSQL):
    ///
    /// ```sql
    /// SELECT "id" FROM "seats" WHERE "number" = $1 FOR UPDATE NOWAIT
    /// ```
    pub fn no_wait(self) -> Self {
        self.lock(SelectModifier::NoWait)
    }

    // ----- Raw Modifiers

    /// Inserts raw SQL between `SELECT` and the select list, such as an optimizer hint. The text is not escaped, so never pass user input.
    ///
    /// ### Example
    ///
    /// ```
    /// use uniquery::builder::*;
    /// # use uniquery::compiler::PostgresDialect;
    ///
    /// let query = Select::from("events")
    ///     .select("id")
    ///     .front_modifier("/*+ SeqScan(events) */");
    /// # assert_eq!(query.compile::<PostgresDialect>().unwrap().sql, r#"SELECT /*+ SeqScan(events) */ "id" FROM "events""#);
    /// ```
    ///
    /// The generated SQL (PostgreSQL):
    ///
    /// ```sql
    /// SELECT /*+ SeqScan(events) */ "id" FROM "events"
    /// ```
    pub fn front_modifier(mut self, sql: impl Into<String>) -> Self {
        let raw = RawNode {
            sql_fragments: vec![sql.into()],
            parameters: Vec::new(),
        };
        self.node
            .front_modifiers
            .get_or_insert_with(Vec::new)
            .push(SelectModifierNode {
                modifier: None,
                raw_modifier: Some(Box::new(raw.into())),
                of: None,
            });
        self
    }

    /// Appends raw SQL to the end of the statement. The text is not escaped, so never pass user input.
    ///
    /// ### Example
    ///
    /// ```
    /// use uniquery::builder::*;
    /// # use uniquery::compiler::PostgresDialect;
    ///
    /// let query = Select::from("events")
    ///     .select("id")
    ///     .modifier("FOR READ ONLY");
    /// # assert_eq!(query.compile::<PostgresDialect>().unwrap().sql, r#"SELECT "id" FROM "events" FOR READ ONLY"#);
    /// ```
    ///
    /// The generated SQL (PostgreSQL):
    ///
    /// ```sql
    /// SELECT "id" FROM "events" FOR READ ONLY
    /// ```
    pub fn modifier(mut self, sql: impl Into<String>) -> Self {
        let raw = RawNode {
            sql_fragments: vec![sql.into()],
            parameters: Vec::new(),
        };
        self.node
            .end_modifiers
            .get_or_insert_with(Vec::new)
            .push(SelectModifierNode {
                modifier: None,
                raw_modifier: Some(Box::new(raw.into())),
                of: None,
            });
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
    /// let query = Select::from("orders")
    ///     .select(("id", "total"))
    ///     .where_(col("customer_id").eq(7))
    ///     .explain();
    /// # assert_eq!(query.compile::<PostgresDialect>().unwrap().sql, r#"EXPLAIN SELECT "id", "total" FROM "orders" WHERE "customer_id" = $1"#);
    /// ```
    ///
    /// The generated SQL (PostgreSQL):
    ///
    /// ```sql
    /// EXPLAIN SELECT "id", "total" FROM "orders" WHERE "customer_id" = $1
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
    /// let query = Select::from("orders")
    ///     .select(("id", "total"))
    ///     .where_(col("customer_id").eq(7))
    ///     .explain_format(ExplainFormat::Json);
    /// # assert_eq!(query.compile::<PostgresDialect>().unwrap().sql, r#"EXPLAIN (FORMAT JSON) SELECT "id", "total" FROM "orders" WHERE "customer_id" = $1"#);
    /// ```
    ///
    /// The generated SQL (PostgreSQL):
    ///
    /// ```sql
    /// EXPLAIN (FORMAT JSON) SELECT "id", "total" FROM "orders" WHERE "customer_id" = $1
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
    /// let query = Select::from("orders")
    ///     .select(("id", "total"))
    ///     .where_(col("customer_id").eq(7))
    ///     .explain_analyze();
    /// # assert_eq!(query.compile::<PostgresDialect>().unwrap().sql, r#"EXPLAIN (ANALYZE) SELECT "id", "total" FROM "orders" WHERE "customer_id" = $1"#);
    /// ```
    ///
    /// The generated SQL (PostgreSQL):
    ///
    /// ```sql
    /// EXPLAIN (ANALYZE) SELECT "id", "total" FROM "orders" WHERE "customer_id" = $1
    /// ```
    pub fn explain_analyze(mut self) -> Self {
        explain_node(&mut self.node.explain).options = Some(analyze());
        self
    }

    // ----- Finishing

    /// Makes this statement the body of a common table expression marked `AS MATERIALIZED`, so it is computed once and stored. PostgreSQL and SQLite.
    ///
    /// ### Example
    ///
    /// ```
    /// use uniquery::builder::*;
    /// # use uniquery::compiler::PostgresDialect;
    ///
    /// let changed = Select::from("orders")
    ///     .select(("id", "total"))
    ///     .where_(col("customer_id").eq(7));
    /// let query = Select::from("changed")
    ///     .with("changed", changed.materialized())
    ///     .select(count_all());
    /// # assert_eq!(query.compile::<PostgresDialect>().unwrap().sql, r#"WITH "changed" AS MATERIALIZED (SELECT "id", "total" FROM "orders" WHERE "customer_id" = $1) SELECT count(*) FROM "changed""#);
    /// ```
    ///
    /// The generated SQL (PostgreSQL):
    ///
    /// ```sql
    /// WITH "changed" AS MATERIALIZED (SELECT "id", "total" FROM "orders" WHERE "customer_id" = $1) SELECT count(*) FROM "changed"
    /// ```
    pub fn materialized(self) -> Cte {
        Cte::from(self).with_materialized(true)
    }

    /// Makes this statement the body of a common table expression marked `AS NOT MATERIALIZED`, so it is allowed to be merged into the outer query. PostgreSQL and SQLite.
    ///
    /// ### Example
    ///
    /// ```
    /// use uniquery::builder::*;
    /// # use uniquery::compiler::PostgresDialect;
    ///
    /// let changed = Select::from("orders")
    ///     .select(("id", "total"))
    ///     .where_(col("customer_id").eq(7));
    /// let query = Select::from("changed")
    ///     .with("changed", changed.not_materialized())
    ///     .select(count_all());
    /// # assert_eq!(query.compile::<PostgresDialect>().unwrap().sql, r#"WITH "changed" AS NOT MATERIALIZED (SELECT "id", "total" FROM "orders" WHERE "customer_id" = $1) SELECT count(*) FROM "changed""#);
    /// ```
    ///
    /// The generated SQL (PostgreSQL):
    ///
    /// ```sql
    /// WITH "changed" AS NOT MATERIALIZED (SELECT "id", "total" FROM "orders" WHERE "customer_id" = $1) SELECT count(*) FROM "changed"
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
    /// let query = Select::from("orders")
    ///     .select(("id", "total"))
    ///     .where_(col("customer_id").eq(7));
    /// let compiled = query.compile::<PostgresDialect>().unwrap();
    /// # assert_eq!(compiled.sql, r#"SELECT "id", "total" FROM "orders" WHERE "customer_id" = $1"#);
    /// ```
    ///
    /// The generated SQL (PostgreSQL):
    ///
    /// ```sql
    /// SELECT "id", "total" FROM "orders" WHERE "customer_id" = $1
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
    /// let node = Select::from("orders")
    ///     .select(("id", "total"))
    ///     .where_(col("customer_id").eq(7));
    /// # assert_eq!(node.compile::<PostgresDialect>().unwrap().sql, r#"SELECT "id", "total" FROM "orders" WHERE "customer_id" = $1"#);
    /// ```
    ///
    /// The generated SQL (PostgreSQL):
    ///
    /// ```sql
    /// SELECT "id", "total" FROM "orders" WHERE "customer_id" = $1
    /// ```
    pub fn build(self) -> SelectQueryNode {
        self.node
    }

    // ----- Internal

    fn subquery(self) -> Expr {
        Expr::from(OperationNode::from(ParensNode {
            node: Box::new(self.into()),
        }))
    }
}

// -------------------- Conversions --------------------

impl From<Select> for OperationNode {
    fn from(builder: Select) -> Self {
        builder.node.into()
    }
}

/// Re-enters the builder from a node, to inspect or extend it.
impl From<SelectQueryNode> for Select {
    fn from(node: SelectQueryNode) -> Self {
        Self { node }
    }
}

impl From<Select> for Cte {
    fn from(builder: Select) -> Self {
        Cte::new(builder.node.into())
    }
}

impl From<Select> for Expr {
    fn from(select: Select) -> Self {
        select.subquery()
    }
}

aliasing!([] Select);
expression!([] Select);

impl IntoValue for Select {
    fn into_value(self) -> Expr {
        self.subquery()
    }
}
impl IntoTable for Select {
    fn into_table(self) -> OperationNode {
        self.subquery().into()
    }
}
