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

/// An `UPDATE` statement.
///
/// ```
/// use uniquery::builder::{Update, expr::col};
/// let query = Update::table("person")
///     .from("pet")
///     .set("first_name", col("pet.name"))
///     .where_(col("pet.owner_id").eq(col("person.id")));
/// # let _ = query;
/// ```
#[derive(Debug, Clone, PartialEq)]
pub struct Update {
    node: UpdateQueryNode,
}

impl Update {
    // ----- Construction

    /// Creates an `UPDATE` statement for a table, which may carry an alias. Add assignments with `set`.
    ///
    /// ### Example
    ///
    /// ```
    /// use uniquery::builder::*;
    /// # use uniquery::compiler::PostgresDialect;
    ///
    /// let query = Update::table("users")
    ///     .set("active", false)
    ///     .where_(col("last_login").lt("2026-01-01"));
    /// # assert_eq!(query.compile::<PostgresDialect>().unwrap().sql, r#"UPDATE "users" SET "active" = $1 WHERE "last_login" < $2"#);
    /// ```
    ///
    /// The generated SQL (PostgreSQL):
    ///
    /// ```sql
    /// UPDATE "users" SET "active" = $1 WHERE "last_login" < $2
    /// ```
    pub fn table(table: impl IntoTable) -> Self {
        Self {
            node: UpdateQueryNode {
                table: Some(Box::new(table.into_table())),
                from: None,
                joins: None,
                filter: None,
                updates: None,
                returning: None,
                with: None,
                explain: None,
                end_modifiers: None,
                limit: None,
                top: None,
                output: None,
                order_by: None,
            },
        }
    }

    // ----- Common Table Expressions

    /// Adds a common table expression to the `UPDATE` with `WITH`. Repeated calls append. A name can list its columns: `("recent", ["id"])`.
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
    /// let query = Update::table("orders")
    ///     .set("status", "shipped")
    ///     .with("recent", recent)
    ///     .where_(col("user_id").in_(Select::from("recent").select("id")));
    /// # assert_eq!(query.compile::<PostgresDialect>().unwrap().sql, r#"WITH "recent" AS (SELECT "id" FROM "users" WHERE "created_at" > $1) UPDATE "orders" SET "status" = $2 WHERE "user_id" IN (SELECT "id" FROM "recent")"#);
    /// ```
    ///
    /// The generated SQL (PostgreSQL):
    ///
    /// ```sql
    /// WITH "recent" AS (SELECT "id" FROM "users" WHERE "created_at" > $1) UPDATE "orders" SET "status" = $2 WHERE "user_id" IN (SELECT "id" FROM "recent")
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
    /// let query = Update::table("orders")
    ///     .set("status", "shipped")
    ///     .with(("tree", ["id"]), tree)
    ///     .with_recursive()
    ///     .where_(col("category_id").in_(Select::from("tree").select("id")));
    /// # assert_eq!(query.compile::<PostgresDialect>().unwrap().sql, r#"WITH RECURSIVE "tree"("id") AS (SELECT "id" FROM "categories" WHERE "id" = $1 UNION ALL SELECT "categories"."id" FROM "tree" INNER JOIN "categories" ON "categories"."parent_id" = "tree"."id") UPDATE "orders" SET "status" = $2 WHERE "category_id" IN (SELECT "id" FROM "tree")"#);
    /// ```
    ///
    /// The generated SQL (PostgreSQL):
    ///
    /// ```sql
    /// WITH RECURSIVE "tree"("id") AS (SELECT "id" FROM "categories" WHERE "id" = $1 UNION ALL SELECT "categories"."id" FROM "tree" INNER JOIN "categories" ON "categories"."parent_id" = "tree"."id") UPDATE "orders" SET "status" = $2 WHERE "category_id" IN (SELECT "id" FROM "tree")
    /// ```
    pub fn with_recursive(mut self) -> Self {
        self.node.with.get_or_insert_with(empty_with).recursive = Some(true);
        self
    }

    // ----- Assignments

    /// Adds tables that the assignments and conditions can read, with `FROM`. Repeated calls append. PostgreSQL and SQLite.
    ///
    /// ### Example
    ///
    /// ```
    /// use uniquery::builder::*;
    /// # use uniquery::compiler::PostgresDialect;
    ///
    /// let query = Update::table("person")
    ///     .from("pet")
    ///     .set("pet_name", col("pet.name"))
    ///     .where_(col("pet.owner_id").eq(col("person.id")));
    /// # assert_eq!(query.compile::<PostgresDialect>().unwrap().sql, r#"UPDATE "person" SET "pet_name" = "pet"."name" FROM "pet" WHERE "pet"."owner_id" = "person"."id""#);
    /// ```
    ///
    /// The generated SQL (PostgreSQL):
    ///
    /// ```sql
    /// UPDATE "person" SET "pet_name" = "pet"."name" FROM "pet" WHERE "pet"."owner_id" = "person"."id"
    /// ```
    pub fn from(mut self, tables: impl IntoTables) -> Self {
        self.node
            .from
            .get_or_insert_with(|| FromNode { froms: Vec::new() })
            .froms
            .extend(tables.into_tables());
        self
    }

    /// Assigns a value or expression to a column with `SET`. Repeated calls append.
    ///
    /// ### Example
    ///
    /// ```
    /// use uniquery::builder::*;
    /// # use uniquery::compiler::PostgresDialect;
    ///
    /// let query = Update::table("accounts")
    ///     .set("balance", col("balance").sub(100))
    ///     .set("updated_by", "billing")
    ///     .where_(col("id").eq(7));
    /// # assert_eq!(query.compile::<PostgresDialect>().unwrap().sql, r#"UPDATE "accounts" SET "balance" = "balance" - $1, "updated_by" = $2 WHERE "id" = $3"#);
    /// ```
    ///
    /// The generated SQL (PostgreSQL):
    ///
    /// ```sql
    /// UPDATE "accounts" SET "balance" = "balance" - $1, "updated_by" = $2 WHERE "id" = $3
    /// ```
    pub fn set(mut self, column: impl IntoExpr, value: impl IntoValue) -> Self {
        self.node
            .updates
            .get_or_insert_with(Vec::new)
            .push(ColumnUpdateNode {
                column: Box::new(column.into_expr().into()),
                value: Box::new(value.into_value().into()),
            });
        self
    }

    // ----- Joins

    /// Adds a `Join` value, which can be built once and shared between queries. In `UPDATE`, call `from` first.
    ///
    /// ### Example
    ///
    /// ```
    /// use uniquery::builder::*;
    /// # use uniquery::compiler::PostgresDialect;
    ///
    /// let region = Join::left("regions", col("regions.id").eq(col("customers.region_id")));
    /// let query = Update::table("orders")
    ///     .set("status", "shipped")
    ///     .from("customers")
    ///     .join(region)
    ///     .where_(col("orders.customer_id").eq(col("customers.id")));
    /// # assert_eq!(query.compile::<PostgresDialect>().unwrap().sql, r#"UPDATE "orders" SET "status" = $1 FROM "customers" LEFT JOIN "regions" ON "regions"."id" = "customers"."region_id" WHERE "orders"."customer_id" = "customers"."id""#);
    /// ```
    ///
    /// The generated SQL (PostgreSQL):
    ///
    /// ```sql
    /// UPDATE "orders" SET "status" = $1 FROM "customers" LEFT JOIN "regions" ON "regions"."id" = "customers"."region_id" WHERE "orders"."customer_id" = "customers"."id"
    /// ```
    pub fn join(mut self, join: Join) -> Self {
        self.node
            .joins
            .get_or_insert_with(Vec::new)
            .push(join.into());
        self
    }

    /// Adds an `INNER JOIN`, keeping only rows with a match. Repeated calls append. In `UPDATE`, call `from` first.
    ///
    /// ### Example
    ///
    /// ```
    /// use uniquery::builder::*;
    /// # use uniquery::compiler::PostgresDialect;
    ///
    /// let query = Update::table("orders")
    ///     .set("status", "shipped")
    ///     .from("customers")
    ///     .inner_join("regions", col("regions.id").eq(col("customers.region_id")))
    ///     .where_(col("orders.customer_id").eq(col("customers.id")));
    /// # assert_eq!(query.compile::<PostgresDialect>().unwrap().sql, r#"UPDATE "orders" SET "status" = $1 FROM "customers" INNER JOIN "regions" ON "regions"."id" = "customers"."region_id" WHERE "orders"."customer_id" = "customers"."id""#);
    /// ```
    ///
    /// The generated SQL (PostgreSQL):
    ///
    /// ```sql
    /// UPDATE "orders" SET "status" = $1 FROM "customers" INNER JOIN "regions" ON "regions"."id" = "customers"."region_id" WHERE "orders"."customer_id" = "customers"."id"
    /// ```
    pub fn inner_join(self, table: impl IntoTable, on: impl Into<Expr>) -> Self {
        self.join(Join::inner(table, on))
    }

    /// Adds a `LEFT JOIN`, keeping rows that have no match. Repeated calls append. In `UPDATE`, call `from` first.
    ///
    /// ### Example
    ///
    /// ```
    /// use uniquery::builder::*;
    /// # use uniquery::compiler::PostgresDialect;
    ///
    /// let query = Update::table("orders")
    ///     .set("status", "shipped")
    ///     .from("customers")
    ///     .left_join("regions", col("regions.id").eq(col("customers.region_id")))
    ///     .where_(col("orders.customer_id").eq(col("customers.id")));
    /// # assert_eq!(query.compile::<PostgresDialect>().unwrap().sql, r#"UPDATE "orders" SET "status" = $1 FROM "customers" LEFT JOIN "regions" ON "regions"."id" = "customers"."region_id" WHERE "orders"."customer_id" = "customers"."id""#);
    /// ```
    ///
    /// The generated SQL (PostgreSQL):
    ///
    /// ```sql
    /// UPDATE "orders" SET "status" = $1 FROM "customers" LEFT JOIN "regions" ON "regions"."id" = "customers"."region_id" WHERE "orders"."customer_id" = "customers"."id"
    /// ```
    pub fn left_join(self, table: impl IntoTable, on: impl Into<Expr>) -> Self {
        self.join(Join::left(table, on))
    }

    /// Adds a `RIGHT JOIN`, keeping every row of the joined table. SQLite needs 3.39 or later. Repeated calls append. In `UPDATE`, call `from` first.
    ///
    /// ### Example
    ///
    /// ```
    /// use uniquery::builder::*;
    /// # use uniquery::compiler::PostgresDialect;
    ///
    /// let query = Update::table("orders")
    ///     .set("status", "shipped")
    ///     .from("customers")
    ///     .right_join("regions", col("regions.id").eq(col("customers.region_id")))
    ///     .where_(col("orders.customer_id").eq(col("customers.id")));
    /// # assert_eq!(query.compile::<PostgresDialect>().unwrap().sql, r#"UPDATE "orders" SET "status" = $1 FROM "customers" RIGHT JOIN "regions" ON "regions"."id" = "customers"."region_id" WHERE "orders"."customer_id" = "customers"."id""#);
    /// ```
    ///
    /// The generated SQL (PostgreSQL):
    ///
    /// ```sql
    /// UPDATE "orders" SET "status" = $1 FROM "customers" RIGHT JOIN "regions" ON "regions"."id" = "customers"."region_id" WHERE "orders"."customer_id" = "customers"."id"
    /// ```
    pub fn right_join(self, table: impl IntoTable, on: impl Into<Expr>) -> Self {
        self.join(Join::right(table, on))
    }

    /// Adds a `FULL JOIN`, keeping unmatched rows of both sides. Not supported by MySQL. Repeated calls append. In `UPDATE`, call `from` first.
    ///
    /// ### Example
    ///
    /// ```
    /// use uniquery::builder::*;
    /// # use uniquery::compiler::PostgresDialect;
    ///
    /// let query = Update::table("orders")
    ///     .set("status", "shipped")
    ///     .from("customers")
    ///     .full_join("regions", col("regions.id").eq(col("customers.region_id")))
    ///     .where_(col("orders.customer_id").eq(col("customers.id")));
    /// # assert_eq!(query.compile::<PostgresDialect>().unwrap().sql, r#"UPDATE "orders" SET "status" = $1 FROM "customers" FULL JOIN "regions" ON "regions"."id" = "customers"."region_id" WHERE "orders"."customer_id" = "customers"."id""#);
    /// ```
    ///
    /// The generated SQL (PostgreSQL):
    ///
    /// ```sql
    /// UPDATE "orders" SET "status" = $1 FROM "customers" FULL JOIN "regions" ON "regions"."id" = "customers"."region_id" WHERE "orders"."customer_id" = "customers"."id"
    /// ```
    pub fn full_join(self, table: impl IntoTable, on: impl Into<Expr>) -> Self {
        self.join(Join::full(table, on))
    }

    /// Adds a `CROSS JOIN`, pairing every row with every row. Repeated calls append. In `UPDATE`, call `from` first.
    ///
    /// ### Example
    ///
    /// ```
    /// use uniquery::builder::*;
    /// # use uniquery::compiler::PostgresDialect;
    ///
    /// let query = Update::table("orders")
    ///     .set("status", "shipped")
    ///     .from("customers")
    ///     .cross_join("settings")
    ///     .where_(col("orders.customer_id").eq(col("customers.id")));
    /// # assert_eq!(query.compile::<PostgresDialect>().unwrap().sql, r#"UPDATE "orders" SET "status" = $1 FROM "customers" CROSS JOIN "settings" WHERE "orders"."customer_id" = "customers"."id""#);
    /// ```
    ///
    /// The generated SQL (PostgreSQL):
    ///
    /// ```sql
    /// UPDATE "orders" SET "status" = $1 FROM "customers" CROSS JOIN "settings" WHERE "orders"."customer_id" = "customers"."id"
    /// ```
    pub fn cross_join(self, table: impl IntoTable) -> Self {
        self.join(Join::cross(table))
    }

    /// Adds an `INNER JOIN LATERAL`, whose subquery may read earlier tables. Not supported by SQLite. In `UPDATE`, call `from` first.
    ///
    /// ### Example
    ///
    /// ```
    /// use uniquery::builder::*;
    /// # use uniquery::compiler::PostgresDialect;
    ///
    /// let latest = Select::from("audits")
    ///     .select("id")
    ///     .where_(col("audits.owner_id").eq(col("customers.id")))
    ///     .limit(1);
    /// let query = Update::table("orders")
    ///     .set("status", "shipped")
    ///     .from("customers")
    ///     .inner_join_lateral(latest.as_("a"), lit(true))
    ///     .where_(col("orders.customer_id").eq(col("customers.id")));
    /// # assert_eq!(query.compile::<PostgresDialect>().unwrap().sql, r#"UPDATE "orders" SET "status" = $1 FROM "customers" INNER JOIN LATERAL (SELECT "id" FROM "audits" WHERE "audits"."owner_id" = "customers"."id" LIMIT $2) AS "a" ON TRUE WHERE "orders"."customer_id" = "customers"."id""#);
    /// ```
    ///
    /// The generated SQL (PostgreSQL):
    ///
    /// ```sql
    /// UPDATE "orders" SET "status" = $1 FROM "customers" INNER JOIN LATERAL (SELECT "id" FROM "audits" WHERE "audits"."owner_id" = "customers"."id" LIMIT $2) AS "a" ON TRUE WHERE "orders"."customer_id" = "customers"."id"
    /// ```
    pub fn inner_join_lateral(self, table: impl IntoTable, on: impl Into<Expr>) -> Self {
        self.join(Join::inner_lateral(table, on))
    }

    /// Adds a `LEFT JOIN LATERAL`. Use `lit(true)` for an unconditional join. Not supported by SQLite. In `UPDATE`, call `from` first.
    ///
    /// ### Example
    ///
    /// ```
    /// use uniquery::builder::*;
    /// # use uniquery::compiler::PostgresDialect;
    ///
    /// let latest = Select::from("audits")
    ///     .select("id")
    ///     .where_(col("audits.owner_id").eq(col("customers.id")))
    ///     .limit(1);
    /// let query = Update::table("orders")
    ///     .set("status", "shipped")
    ///     .from("customers")
    ///     .left_join_lateral(latest.as_("a"), lit(true))
    ///     .where_(col("orders.customer_id").eq(col("customers.id")));
    /// # assert_eq!(query.compile::<PostgresDialect>().unwrap().sql, r#"UPDATE "orders" SET "status" = $1 FROM "customers" LEFT JOIN LATERAL (SELECT "id" FROM "audits" WHERE "audits"."owner_id" = "customers"."id" LIMIT $2) AS "a" ON TRUE WHERE "orders"."customer_id" = "customers"."id""#);
    /// ```
    ///
    /// The generated SQL (PostgreSQL):
    ///
    /// ```sql
    /// UPDATE "orders" SET "status" = $1 FROM "customers" LEFT JOIN LATERAL (SELECT "id" FROM "audits" WHERE "audits"."owner_id" = "customers"."id" LIMIT $2) AS "a" ON TRUE WHERE "orders"."customer_id" = "customers"."id"
    /// ```
    pub fn left_join_lateral(self, table: impl IntoTable, on: impl Into<Expr>) -> Self {
        self.join(Join::left_lateral(table, on))
    }

    /// Adds a `CROSS JOIN LATERAL`. Not supported by SQLite. In `UPDATE`, call `from` first.
    ///
    /// ### Example
    ///
    /// ```
    /// use uniquery::builder::*;
    /// # use uniquery::compiler::PostgresDialect;
    ///
    /// let latest = Select::from("audits")
    ///     .select("id")
    ///     .where_(col("audits.owner_id").eq(col("customers.id")))
    ///     .limit(1);
    /// let query = Update::table("orders")
    ///     .set("status", "shipped")
    ///     .from("customers")
    ///     .cross_join_lateral(latest.as_("a"))
    ///     .where_(col("orders.customer_id").eq(col("customers.id")));
    /// # assert_eq!(query.compile::<PostgresDialect>().unwrap().sql, r#"UPDATE "orders" SET "status" = $1 FROM "customers" CROSS JOIN LATERAL (SELECT "id" FROM "audits" WHERE "audits"."owner_id" = "customers"."id" LIMIT $2) AS "a" WHERE "orders"."customer_id" = "customers"."id""#);
    /// ```
    ///
    /// The generated SQL (PostgreSQL):
    ///
    /// ```sql
    /// UPDATE "orders" SET "status" = $1 FROM "customers" CROSS JOIN LATERAL (SELECT "id" FROM "audits" WHERE "audits"."owner_id" = "customers"."id" LIMIT $2) AS "a" WHERE "orders"."customer_id" = "customers"."id"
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
    /// let query = Update::table("orders")
    ///     .set("status", "shipped")
    ///     .where_(col("paid_at").is_not_null())
    ///     .where_(col("region").eq("eu").or(col("region").eq("uk")));
    /// # assert_eq!(query.compile::<PostgresDialect>().unwrap().sql, r#"UPDATE "orders" SET "status" = $1 WHERE "paid_at" IS NOT NULL AND ("region" = $2 OR "region" = $3)"#);
    /// ```
    ///
    /// The generated SQL (PostgreSQL):
    ///
    /// ```sql
    /// UPDATE "orders" SET "status" = $1 WHERE "paid_at" IS NOT NULL AND ("region" = $2 OR "region" = $3)
    /// ```
    pub fn where_(mut self, condition: impl Into<Expr>) -> Self {
        add_where(&mut self.node.filter, condition);
        self
    }

    /// Orders the rows with `ORDER BY`. Repeated calls append. In `UPDATE` and `DELETE` only MySQL accepts it.
    ///
    /// ### Example
    ///
    /// ```
    /// use uniquery::builder::*;
    /// # use uniquery::compiler::MysqlDialect;
    ///
    /// let query = Update::table("orders")
    ///     .set("status", "shipped")
    ///     .where_(col("paid_at").is_not_null())
    ///     .order_by((col("created_at").desc(), "id"));
    /// # assert_eq!(query.compile::<MysqlDialect>().unwrap().sql, r#"UPDATE `orders` SET `status` = ? WHERE `paid_at` IS NOT NULL ORDER BY `created_at` DESC, `id`"#);
    /// ```
    ///
    /// The generated SQL (MySQL):
    ///
    /// ```sql
    /// UPDATE `orders` SET `status` = ? WHERE `paid_at` IS NOT NULL ORDER BY `created_at` DESC, `id`
    /// ```
    pub fn order_by(mut self, items: impl IntoSortKeys) -> Self {
        push_order_by(&mut self.node.order_by, items);
        self
    }

    /// Caps the number of rows with `LIMIT`. Replaces an earlier limit. In `UPDATE` and `DELETE` only MySQL accepts it.
    ///
    /// ### Example
    ///
    /// ```
    /// use uniquery::builder::*;
    /// # use uniquery::compiler::MysqlDialect;
    ///
    /// let query = Update::table("orders")
    ///     .set("status", "shipped")
    ///     .where_(col("paid_at").is_not_null())
    ///     .limit(100);
    /// # assert_eq!(query.compile::<MysqlDialect>().unwrap().sql, r#"UPDATE `orders` SET `status` = ? WHERE `paid_at` IS NOT NULL LIMIT ?"#);
    /// ```
    ///
    /// The generated SQL (MySQL):
    ///
    /// ```sql
    /// UPDATE `orders` SET `status` = ? WHERE `paid_at` IS NOT NULL LIMIT ?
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
    /// let query = Update::table("orders")
    ///     .set("status", "shipped")
    ///     .where_(col("id").eq(7))
    ///     .returning("id");
    /// # assert_eq!(query.compile::<PostgresDialect>().unwrap().sql, r#"UPDATE "orders" SET "status" = $1 WHERE "id" = $2 RETURNING "id""#);
    /// ```
    ///
    /// The generated SQL (PostgreSQL):
    ///
    /// ```sql
    /// UPDATE "orders" SET "status" = $1 WHERE "id" = $2 RETURNING "id"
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
    /// let query = Update::table("orders")
    ///     .set("status", "shipped")
    ///     .where_(col("id").eq(7))
    ///     .explain();
    /// # assert_eq!(query.compile::<PostgresDialect>().unwrap().sql, r#"EXPLAIN UPDATE "orders" SET "status" = $1 WHERE "id" = $2"#);
    /// ```
    ///
    /// The generated SQL (PostgreSQL):
    ///
    /// ```sql
    /// EXPLAIN UPDATE "orders" SET "status" = $1 WHERE "id" = $2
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
    /// let query = Update::table("orders")
    ///     .set("status", "shipped")
    ///     .where_(col("id").eq(7))
    ///     .explain_format(ExplainFormat::Json);
    /// # assert_eq!(query.compile::<PostgresDialect>().unwrap().sql, r#"EXPLAIN (FORMAT JSON) UPDATE "orders" SET "status" = $1 WHERE "id" = $2"#);
    /// ```
    ///
    /// The generated SQL (PostgreSQL):
    ///
    /// ```sql
    /// EXPLAIN (FORMAT JSON) UPDATE "orders" SET "status" = $1 WHERE "id" = $2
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
    /// let query = Update::table("orders")
    ///     .set("status", "shipped")
    ///     .where_(col("id").eq(7))
    ///     .explain_analyze();
    /// # assert_eq!(query.compile::<PostgresDialect>().unwrap().sql, r#"EXPLAIN (ANALYZE) UPDATE "orders" SET "status" = $1 WHERE "id" = $2"#);
    /// ```
    ///
    /// The generated SQL (PostgreSQL):
    ///
    /// ```sql
    /// EXPLAIN (ANALYZE) UPDATE "orders" SET "status" = $1 WHERE "id" = $2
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
    /// let query = Update::table("orders")
    ///     .set("status", "shipped")
    ///     .where_(col("id").eq(7))
    ///     .modifier("-- requested by billing");
    /// # assert_eq!(query.compile::<PostgresDialect>().unwrap().sql, r#"UPDATE "orders" SET "status" = $1 WHERE "id" = $2 -- requested by billing"#);
    /// ```
    ///
    /// The generated SQL (PostgreSQL):
    ///
    /// ```sql
    /// UPDATE "orders" SET "status" = $1 WHERE "id" = $2 -- requested by billing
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
    /// let changed = Update::table("orders")
    ///     .set("status", "shipped")
    ///     .where_(col("id").eq(7))
    ///     .returning("id");
    /// let query = Select::from("changed")
    ///     .with("changed", changed.materialized())
    ///     .select(count_all());
    /// # assert_eq!(query.compile::<PostgresDialect>().unwrap().sql, r#"WITH "changed" AS MATERIALIZED (UPDATE "orders" SET "status" = $1 WHERE "id" = $2 RETURNING "id") SELECT count(*) FROM "changed""#);
    /// ```
    ///
    /// The generated SQL (PostgreSQL):
    ///
    /// ```sql
    /// WITH "changed" AS MATERIALIZED (UPDATE "orders" SET "status" = $1 WHERE "id" = $2 RETURNING "id") SELECT count(*) FROM "changed"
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
    /// let changed = Update::table("orders")
    ///     .set("status", "shipped")
    ///     .where_(col("id").eq(7))
    ///     .returning("id");
    /// let query = Select::from("changed")
    ///     .with("changed", changed.not_materialized())
    ///     .select(count_all());
    /// # assert_eq!(query.compile::<PostgresDialect>().unwrap().sql, r#"WITH "changed" AS NOT MATERIALIZED (UPDATE "orders" SET "status" = $1 WHERE "id" = $2 RETURNING "id") SELECT count(*) FROM "changed""#);
    /// ```
    ///
    /// The generated SQL (PostgreSQL):
    ///
    /// ```sql
    /// WITH "changed" AS NOT MATERIALIZED (UPDATE "orders" SET "status" = $1 WHERE "id" = $2 RETURNING "id") SELECT count(*) FROM "changed"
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
    /// let query = Update::table("orders")
    ///     .set("status", "shipped")
    ///     .where_(col("id").eq(7));
    /// let compiled = query.compile::<PostgresDialect>().unwrap();
    /// # assert_eq!(compiled.sql, r#"UPDATE "orders" SET "status" = $1 WHERE "id" = $2"#);
    /// ```
    ///
    /// The generated SQL (PostgreSQL):
    ///
    /// ```sql
    /// UPDATE "orders" SET "status" = $1 WHERE "id" = $2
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
    /// let node = Update::table("orders")
    ///     .set("status", "shipped")
    ///     .where_(col("id").eq(7));
    /// # assert_eq!(node.compile::<PostgresDialect>().unwrap().sql, r#"UPDATE "orders" SET "status" = $1 WHERE "id" = $2"#);
    /// ```
    ///
    /// The generated SQL (PostgreSQL):
    ///
    /// ```sql
    /// UPDATE "orders" SET "status" = $1 WHERE "id" = $2
    /// ```
    pub fn build(self) -> UpdateQueryNode {
        self.node
    }
}

// -------------------- Conversions --------------------

impl From<Update> for OperationNode {
    fn from(builder: Update) -> Self {
        builder.node.into()
    }
}

/// Re-enters the builder from a node, to inspect or extend it.
impl From<UpdateQueryNode> for Update {
    fn from(node: UpdateQueryNode) -> Self {
        Self { node }
    }
}

impl From<Update> for Cte {
    fn from(builder: Update) -> Self {
        Cte::new(builder.node.into())
    }
}
