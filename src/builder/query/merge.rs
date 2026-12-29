use std::marker::PhantomData;

use super::{
    cte::{Cte, IntoCteName, empty_with, push_cte},
    shared::{analyze, explain_node, push_end_modifier, push_returning},
};
use crate::{
    builder::{
        convert::*,
        expr::{Expr, and_into, table},
    },
    compiler::{CompileError, CompiledQuery, DialectKind, SqlCompiler},
    node::*,
};

// -------------------- Merge --------------------

/// A `MERGE` statement. PostgreSQL 15 or later; not supported by SQLite or
/// MySQL.
///
/// ```
/// use uniquery::builder::{Merge, expr::col};
/// let query = Merge::into("stock")
///     .using("delivery", col("stock.id").eq(col("delivery.id")))
///     .when_matched()
///     .then_update(|u| u.set("count", col("delivery.count")))
///     .when_not_matched()
///     .then_insert(("id", "count"), (col("delivery.id"), col("delivery.count")));
/// # let _ = query;
/// ```
#[derive(Debug, Clone, PartialEq)]
pub struct Merge {
    node: MergeQueryNode,
}

impl Merge {
    // ----- Construction

    /// Creates a `MERGE INTO` statement for a target table, which may carry an alias. PostgreSQL 15 or later; not supported by SQLite or MySQL.
    ///
    /// ### Example
    ///
    /// ```
    /// use uniquery::builder::*;
    /// # use uniquery::compiler::PostgresDialect;
    ///
    /// let query = Merge::into("stock as s")
    ///     .using("deliveries as d", col("s.sku").eq(col("d.sku")))
    ///     .when_matched()
    ///     .then_update(|update| update.set("quantity", col("d.quantity")));
    /// # assert_eq!(query.compile::<PostgresDialect>().unwrap().sql, r#"MERGE INTO "stock" AS "s" USING "deliveries" AS "d" ON "s"."sku" = "d"."sku" WHEN MATCHED THEN UPDATE SET "quantity" = "d"."quantity""#);
    /// ```
    ///
    /// The generated SQL (PostgreSQL):
    ///
    /// ```sql
    /// MERGE INTO "stock" AS "s" USING "deliveries" AS "d" ON "s"."sku" = "d"."sku" WHEN MATCHED THEN UPDATE SET "quantity" = "d"."quantity"
    /// ```
    pub fn into(target: impl IntoTable) -> Self {
        let target = match target.into_table() {
            OperationNode::TableNode(table) => MergeTargetNode::Table(table),
            OperationNode::AliasNode(alias) => MergeTargetNode::Alias(alias),
            // Not a table: an empty name, which `compile_query` rejects.
            _ => MergeTargetNode::Table(table("")),
        };
        Self {
            node: MergeQueryNode {
                into: target,
                using: None,
                whens: None,
                with: None,
                top: None,
                returning: None,
                output: None,
                explain: None,
                end_modifiers: None,
            },
        }
    }

    // ----- Common Table Expressions

    /// Adds a common table expression to the `MERGE` with `WITH`. Repeated calls append. A name can list its columns: `("recent", ["id"])`.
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
    /// let query = Merge::into("stock")
    ///     .using("deliveries", col("stock.sku").eq(col("deliveries.sku")))
    ///     .when_matched()
    ///     .then_update(|update| update.set("quantity", col("deliveries.quantity")))
    ///     .with("recent", recent);
    /// # assert_eq!(query.compile::<PostgresDialect>().unwrap().sql, r#"WITH "recent" AS (SELECT "id" FROM "users" WHERE "created_at" > $1) MERGE INTO "stock" USING "deliveries" ON "stock"."sku" = "deliveries"."sku" WHEN MATCHED THEN UPDATE SET "quantity" = "deliveries"."quantity""#);
    /// ```
    ///
    /// The generated SQL (PostgreSQL):
    ///
    /// ```sql
    /// WITH "recent" AS (SELECT "id" FROM "users" WHERE "created_at" > $1) MERGE INTO "stock" USING "deliveries" ON "stock"."sku" = "deliveries"."sku" WHEN MATCHED THEN UPDATE SET "quantity" = "deliveries"."quantity"
    /// ```
    pub fn with(mut self, name: impl IntoCteName, query: impl Into<Cte>) -> Self {
        push_cte(&mut self.node.with, name, query.into());
        self
    }

    /// Turns the `WITH` clause into `WITH RECURSIVE`. **PostgreSQL does not accept this for `MERGE`**; use `with` instead.
    pub fn with_recursive(mut self) -> Self {
        self.node.with.get_or_insert_with(empty_with).recursive = Some(true);
        self
    }

    // ----- Source and Branches

    /// Sets the source of the rows and the condition that matches them to the target. The source can be a table or a subquery. Replaces an earlier source.
    ///
    /// ### Example
    ///
    /// ```
    /// use uniquery::builder::*;
    /// # use uniquery::compiler::PostgresDialect;
    ///
    /// let totals = Select::from("deliveries")
    ///     .select(("sku", sum("quantity").as_("quantity")))
    ///     .group_by("sku");
    /// let query = Merge::into("stock")
    ///     .using(totals.as_("d"), col("stock.sku").eq(col("d.sku")))
    ///     .when_matched()
    ///     .then_update(|update| update.set("quantity", col("d.quantity")));
    /// # assert_eq!(query.compile::<PostgresDialect>().unwrap().sql, r#"MERGE INTO "stock" USING (SELECT "sku", sum("quantity") AS "quantity" FROM "deliveries" GROUP BY "sku") AS "d" ON "stock"."sku" = "d"."sku" WHEN MATCHED THEN UPDATE SET "quantity" = "d"."quantity""#);
    /// ```
    ///
    /// The generated SQL (PostgreSQL):
    ///
    /// ```sql
    /// MERGE INTO "stock" USING (SELECT "sku", sum("quantity") AS "quantity" FROM "deliveries" GROUP BY "sku") AS "d" ON "stock"."sku" = "d"."sku" WHEN MATCHED THEN UPDATE SET "quantity" = "d"."quantity"
    /// ```
    pub fn using(mut self, source: impl IntoTable, on: impl Into<Expr>) -> Self {
        self.node.using = Some(JoinNode {
            join_type: JoinType::Using,
            table: Box::new(source.into_table()),
            on: Some(OnNode {
                on: Box::new(on.into().into()),
            }),
        });
        self
    }

    fn when<K>(self, not: bool, by_source: bool) -> MergeWhen<K> {
        MergeWhen {
            merge: self,
            condition: MatchedNode { not, by_source }.into(),
            kind: PhantomData,
        }
    }

    /// Starts a `WHEN MATCHED` branch for source rows that have a target row. Finish it with `then_update`, `then_delete` or `then_do_nothing`.
    ///
    /// ### Example
    ///
    /// ```
    /// use uniquery::builder::*;
    /// # use uniquery::compiler::PostgresDialect;
    ///
    /// let query = Merge::into("prices")
    ///     .using("new_prices", col("prices.sku").eq(col("new_prices.sku")))
    ///     .when_matched()
    ///     .then_update(|update| update.set("amount", col("new_prices.amount")));
    /// # assert_eq!(query.compile::<PostgresDialect>().unwrap().sql, r#"MERGE INTO "prices" USING "new_prices" ON "prices"."sku" = "new_prices"."sku" WHEN MATCHED THEN UPDATE SET "amount" = "new_prices"."amount""#);
    /// ```
    ///
    /// The generated SQL (PostgreSQL):
    ///
    /// ```sql
    /// MERGE INTO "prices" USING "new_prices" ON "prices"."sku" = "new_prices"."sku" WHEN MATCHED THEN UPDATE SET "amount" = "new_prices"."amount"
    /// ```
    pub fn when_matched(self) -> MergeWhen<Matched> {
        self.when(false, false)
    }

    /// Starts a `WHEN NOT MATCHED` branch for source rows with no target row. Finish it with `then_insert` or `then_do_nothing`.
    ///
    /// ### Example
    ///
    /// ```
    /// use uniquery::builder::*;
    /// # use uniquery::compiler::PostgresDialect;
    ///
    /// let query = Merge::into("contacts")
    ///     .using("imports", col("contacts.email").eq(col("imports.email")))
    ///     .when_not_matched()
    ///     .then_insert("email", col("imports.email"));
    /// # assert_eq!(query.compile::<PostgresDialect>().unwrap().sql, r#"MERGE INTO "contacts" USING "imports" ON "contacts"."email" = "imports"."email" WHEN NOT MATCHED THEN INSERT ("email") VALUES ("imports"."email")"#);
    /// ```
    ///
    /// The generated SQL (PostgreSQL):
    ///
    /// ```sql
    /// MERGE INTO "contacts" USING "imports" ON "contacts"."email" = "imports"."email" WHEN NOT MATCHED THEN INSERT ("email") VALUES ("imports"."email")
    /// ```
    ///
    /// Deleting needs a target row, so this does not compile:
    ///
    /// ```compile_fail
    /// use uniquery::builder::*;
    /// Merge::into("a").when_not_matched().then_delete();
    /// ```
    pub fn when_not_matched(self) -> MergeWhen<NotMatched> {
        self.when(true, false)
    }

    /// Starts a `WHEN NOT MATCHED BY SOURCE` branch for target rows with no source row. PostgreSQL 17 or later.
    ///
    /// ### Example
    ///
    /// ```
    /// use uniquery::builder::*;
    /// # use uniquery::compiler::PostgresDialect;
    ///
    /// let query = Merge::into("catalog")
    ///     .using("feed", col("catalog.sku").eq(col("feed.sku")))
    ///     .when_not_matched_by_source()
    ///     .then_delete();
    /// # assert_eq!(query.compile::<PostgresDialect>().unwrap().sql, r#"MERGE INTO "catalog" USING "feed" ON "catalog"."sku" = "feed"."sku" WHEN NOT MATCHED BY SOURCE THEN DELETE"#);
    /// ```
    ///
    /// The generated SQL (PostgreSQL):
    ///
    /// ```sql
    /// MERGE INTO "catalog" USING "feed" ON "catalog"."sku" = "feed"."sku" WHEN NOT MATCHED BY SOURCE THEN DELETE
    /// ```
    pub fn when_not_matched_by_source(self) -> MergeWhen<Matched> {
        self.when(true, true)
    }

    // ----- Returning

    /// Returns columns or expressions from the affected rows with `RETURNING`. Repeated calls append. Not supported by MySQL. `MERGE` needs PostgreSQL 17 for it.
    ///
    /// ### Example
    ///
    /// ```
    /// use uniquery::builder::*;
    /// # use uniquery::compiler::PostgresDialect;
    ///
    /// let query = Merge::into("stock")
    ///     .using("deliveries", col("stock.sku").eq(col("deliveries.sku")))
    ///     .when_matched()
    ///     .then_update(|update| update.set("quantity", col("deliveries.quantity")))
    ///     .returning("stock.quantity");
    /// # assert_eq!(query.compile::<PostgresDialect>().unwrap().sql, r#"MERGE INTO "stock" USING "deliveries" ON "stock"."sku" = "deliveries"."sku" WHEN MATCHED THEN UPDATE SET "quantity" = "deliveries"."quantity" RETURNING "stock"."quantity""#);
    /// ```
    ///
    /// The generated SQL (PostgreSQL):
    ///
    /// ```sql
    /// MERGE INTO "stock" USING "deliveries" ON "stock"."sku" = "deliveries"."sku" WHEN MATCHED THEN UPDATE SET "quantity" = "deliveries"."quantity" RETURNING "stock"."quantity"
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
    /// let query = Merge::into("stock")
    ///     .using("deliveries", col("stock.sku").eq(col("deliveries.sku")))
    ///     .when_matched()
    ///     .then_update(|update| update.set("quantity", col("deliveries.quantity")))
    ///     .explain();
    /// # assert_eq!(query.compile::<PostgresDialect>().unwrap().sql, r#"EXPLAIN MERGE INTO "stock" USING "deliveries" ON "stock"."sku" = "deliveries"."sku" WHEN MATCHED THEN UPDATE SET "quantity" = "deliveries"."quantity""#);
    /// ```
    ///
    /// The generated SQL (PostgreSQL):
    ///
    /// ```sql
    /// EXPLAIN MERGE INTO "stock" USING "deliveries" ON "stock"."sku" = "deliveries"."sku" WHEN MATCHED THEN UPDATE SET "quantity" = "deliveries"."quantity"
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
    /// let query = Merge::into("stock")
    ///     .using("deliveries", col("stock.sku").eq(col("deliveries.sku")))
    ///     .when_matched()
    ///     .then_update(|update| update.set("quantity", col("deliveries.quantity")))
    ///     .explain_format(ExplainFormat::Json);
    /// # assert_eq!(query.compile::<PostgresDialect>().unwrap().sql, r#"EXPLAIN (FORMAT JSON) MERGE INTO "stock" USING "deliveries" ON "stock"."sku" = "deliveries"."sku" WHEN MATCHED THEN UPDATE SET "quantity" = "deliveries"."quantity""#);
    /// ```
    ///
    /// The generated SQL (PostgreSQL):
    ///
    /// ```sql
    /// EXPLAIN (FORMAT JSON) MERGE INTO "stock" USING "deliveries" ON "stock"."sku" = "deliveries"."sku" WHEN MATCHED THEN UPDATE SET "quantity" = "deliveries"."quantity"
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
    /// let query = Merge::into("stock")
    ///     .using("deliveries", col("stock.sku").eq(col("deliveries.sku")))
    ///     .when_matched()
    ///     .then_update(|update| update.set("quantity", col("deliveries.quantity")))
    ///     .explain_analyze();
    /// # assert_eq!(query.compile::<PostgresDialect>().unwrap().sql, r#"EXPLAIN (ANALYZE) MERGE INTO "stock" USING "deliveries" ON "stock"."sku" = "deliveries"."sku" WHEN MATCHED THEN UPDATE SET "quantity" = "deliveries"."quantity""#);
    /// ```
    ///
    /// The generated SQL (PostgreSQL):
    ///
    /// ```sql
    /// EXPLAIN (ANALYZE) MERGE INTO "stock" USING "deliveries" ON "stock"."sku" = "deliveries"."sku" WHEN MATCHED THEN UPDATE SET "quantity" = "deliveries"."quantity"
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
    /// let query = Merge::into("stock")
    ///     .using("deliveries", col("stock.sku").eq(col("deliveries.sku")))
    ///     .when_matched()
    ///     .then_update(|update| update.set("quantity", col("deliveries.quantity")))
    ///     .modifier("-- requested by billing");
    /// # assert_eq!(query.compile::<PostgresDialect>().unwrap().sql, r#"MERGE INTO "stock" USING "deliveries" ON "stock"."sku" = "deliveries"."sku" WHEN MATCHED THEN UPDATE SET "quantity" = "deliveries"."quantity" -- requested by billing"#);
    /// ```
    ///
    /// The generated SQL (PostgreSQL):
    ///
    /// ```sql
    /// MERGE INTO "stock" USING "deliveries" ON "stock"."sku" = "deliveries"."sku" WHEN MATCHED THEN UPDATE SET "quantity" = "deliveries"."quantity" -- requested by billing
    /// ```
    pub fn modifier(mut self, sql: impl Into<String>) -> Self {
        push_end_modifier(&mut self.node.end_modifiers, sql);
        self
    }

    /// Makes this statement the body of a common table expression marked `AS MATERIALIZED`, so it is computed once and stored. PostgreSQL only: SQLite accepts only queries inside `WITH`. Needs PostgreSQL 17, for `RETURNING`.
    ///
    /// ### Example
    ///
    /// ```
    /// use uniquery::builder::*;
    /// # use uniquery::compiler::PostgresDialect;
    ///
    /// let changed = Merge::into("stock")
    ///     .using("deliveries", col("stock.sku").eq(col("deliveries.sku")))
    ///     .when_matched()
    ///     .then_update(|update| update.set("quantity", col("deliveries.quantity")))
    ///     .returning("stock.sku");
    /// let query = Select::from("changed")
    ///     .with("changed", changed.materialized())
    ///     .select(count_all());
    /// # assert_eq!(query.compile::<PostgresDialect>().unwrap().sql, r#"WITH "changed" AS MATERIALIZED (MERGE INTO "stock" USING "deliveries" ON "stock"."sku" = "deliveries"."sku" WHEN MATCHED THEN UPDATE SET "quantity" = "deliveries"."quantity" RETURNING "stock"."sku") SELECT count(*) FROM "changed""#);
    /// ```
    ///
    /// The generated SQL (PostgreSQL):
    ///
    /// ```sql
    /// WITH "changed" AS MATERIALIZED (MERGE INTO "stock" USING "deliveries" ON "stock"."sku" = "deliveries"."sku" WHEN MATCHED THEN UPDATE SET "quantity" = "deliveries"."quantity" RETURNING "stock"."sku") SELECT count(*) FROM "changed"
    /// ```
    pub fn materialized(self) -> Cte {
        Cte::from(self).with_materialized(true)
    }

    /// Makes this statement the body of a common table expression marked `AS NOT MATERIALIZED`, so it is marked as such, although PostgreSQL ignores the mark on a statement that changes data. PostgreSQL only: SQLite accepts only queries inside `WITH`. Needs PostgreSQL 17, for `RETURNING`.
    ///
    /// ### Example
    ///
    /// ```
    /// use uniquery::builder::*;
    /// # use uniquery::compiler::PostgresDialect;
    ///
    /// let changed = Merge::into("stock")
    ///     .using("deliveries", col("stock.sku").eq(col("deliveries.sku")))
    ///     .when_matched()
    ///     .then_update(|update| update.set("quantity", col("deliveries.quantity")))
    ///     .returning("stock.sku");
    /// let query = Select::from("changed")
    ///     .with("changed", changed.not_materialized())
    ///     .select(count_all());
    /// # assert_eq!(query.compile::<PostgresDialect>().unwrap().sql, r#"WITH "changed" AS NOT MATERIALIZED (MERGE INTO "stock" USING "deliveries" ON "stock"."sku" = "deliveries"."sku" WHEN MATCHED THEN UPDATE SET "quantity" = "deliveries"."quantity" RETURNING "stock"."sku") SELECT count(*) FROM "changed""#);
    /// ```
    ///
    /// The generated SQL (PostgreSQL):
    ///
    /// ```sql
    /// WITH "changed" AS NOT MATERIALIZED (MERGE INTO "stock" USING "deliveries" ON "stock"."sku" = "deliveries"."sku" WHEN MATCHED THEN UPDATE SET "quantity" = "deliveries"."quantity" RETURNING "stock"."sku") SELECT count(*) FROM "changed"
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
    /// let query = Merge::into("stock")
    ///     .using("deliveries", col("stock.sku").eq(col("deliveries.sku")))
    ///     .when_matched()
    ///     .then_update(|update| update.set("quantity", col("deliveries.quantity")));
    /// let compiled = query.compile::<PostgresDialect>().unwrap();
    /// # assert_eq!(compiled.sql, r#"MERGE INTO "stock" USING "deliveries" ON "stock"."sku" = "deliveries"."sku" WHEN MATCHED THEN UPDATE SET "quantity" = "deliveries"."quantity""#);
    /// ```
    ///
    /// The generated SQL (PostgreSQL):
    ///
    /// ```sql
    /// MERGE INTO "stock" USING "deliveries" ON "stock"."sku" = "deliveries"."sku" WHEN MATCHED THEN UPDATE SET "quantity" = "deliveries"."quantity"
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
    /// let node = Merge::into("stock")
    ///     .using("deliveries", col("stock.sku").eq(col("deliveries.sku")))
    ///     .when_matched()
    ///     .then_update(|update| update.set("quantity", col("deliveries.quantity")));
    /// # assert_eq!(node.compile::<PostgresDialect>().unwrap().sql, r#"MERGE INTO "stock" USING "deliveries" ON "stock"."sku" = "deliveries"."sku" WHEN MATCHED THEN UPDATE SET "quantity" = "deliveries"."quantity""#);
    /// ```
    ///
    /// The generated SQL (PostgreSQL):
    ///
    /// ```sql
    /// MERGE INTO "stock" USING "deliveries" ON "stock"."sku" = "deliveries"."sku" WHEN MATCHED THEN UPDATE SET "quantity" = "deliveries"."quantity"
    /// ```
    pub fn build(self) -> MergeQueryNode {
        self.node
    }
}

// -------------------- Conversions --------------------

impl From<Merge> for OperationNode {
    fn from(builder: Merge) -> Self {
        builder.node.into()
    }
}

/// Re-enters the builder from a node, to inspect or extend it.
impl From<MergeQueryNode> for Merge {
    fn from(node: MergeQueryNode) -> Self {
        Self { node }
    }
}

impl From<Merge> for Cte {
    fn from(builder: Merge) -> Self {
        Cte::new(builder.node.into())
    }
}

// -------------------- WHEN Branches --------------------

#[derive(Default)]
struct Action {
    sql: Vec<String>,
    nodes: Vec<OperationNode>,
}

impl Action {
    fn push(&mut self, sql: &str, node: impl Into<OperationNode>) {
        self.sql.push(sql.to_owned());
        self.nodes.push(node.into());
    }

    fn end(mut self, sql: &str) -> RawNode {
        self.sql.push(sql.to_owned());
        RawNode {
            sql_fragments: self.sql,
            parameters: self.nodes,
        }
    }
}

/// Marker: the branch has an existing target row.
#[derive(Debug, Clone, PartialEq)]
pub enum Matched {}

/// Marker: the branch has no target row yet.
#[derive(Debug, Clone, PartialEq)]
pub enum NotMatched {}

/// A `WHEN` branch waiting for its action.
#[derive(Debug, Clone, PartialEq)]
#[must_use = "finish with a then_* method"]
pub struct MergeWhen<K> {
    merge: Merge,
    condition: OperationNode,
    kind: PhantomData<K>,
}

impl<K> MergeWhen<K> {
    /// Adds a condition to the current branch with `AND`. Repeated calls add more conditions.
    ///
    /// ### Example
    ///
    /// ```
    /// use uniquery::builder::*;
    /// # use uniquery::compiler::PostgresDialect;
    ///
    /// let query = Merge::into("stock")
    ///     .using("deliveries", col("stock.sku").eq(col("deliveries.sku")))
    ///     .when_matched()
    ///     .and(col("deliveries.quantity").eq(0))
    ///     .then_delete();
    /// # assert_eq!(query.compile::<PostgresDialect>().unwrap().sql, r#"MERGE INTO "stock" USING "deliveries" ON "stock"."sku" = "deliveries"."sku" WHEN MATCHED AND "deliveries"."quantity" = $1 THEN DELETE"#);
    /// ```
    ///
    /// The generated SQL (PostgreSQL):
    ///
    /// ```sql
    /// MERGE INTO "stock" USING "deliveries" ON "stock"."sku" = "deliveries"."sku" WHEN MATCHED AND "deliveries"."quantity" = $1 THEN DELETE
    /// ```
    pub fn and(mut self, condition: impl Into<Expr>) -> Self {
        self.condition = and_into(Some(self.condition), condition.into());
        self
    }

    fn finish(mut self, action: RawNode) -> Merge {
        self.merge
            .node
            .whens
            .get_or_insert_with(Vec::new)
            .push(WhenNode {
                condition: Box::new(self.condition),
                result: Some(Box::new(action.into())),
            });
        self.merge
    }

    /// Leaves the row alone with `DO NOTHING`, usually to exclude cases from a later branch.
    ///
    /// ### Example
    ///
    /// ```
    /// use uniquery::builder::*;
    /// # use uniquery::compiler::PostgresDialect;
    ///
    /// let query = Merge::into("contacts")
    ///     .using("imports", col("contacts.email").eq(col("imports.email")))
    ///     .when_matched()
    ///     .then_do_nothing()
    ///     .when_not_matched()
    ///     .then_insert("email", col("imports.email"));
    /// # assert_eq!(query.compile::<PostgresDialect>().unwrap().sql, r#"MERGE INTO "contacts" USING "imports" ON "contacts"."email" = "imports"."email" WHEN MATCHED THEN DO NOTHING WHEN NOT MATCHED THEN INSERT ("email") VALUES ("imports"."email")"#);
    /// ```
    ///
    /// The generated SQL (PostgreSQL):
    ///
    /// ```sql
    /// MERGE INTO "contacts" USING "imports" ON "contacts"."email" = "imports"."email" WHEN MATCHED THEN DO NOTHING WHEN NOT MATCHED THEN INSERT ("email") VALUES ("imports"."email")
    /// ```
    pub fn then_do_nothing(self) -> Merge {
        self.finish(Action::default().end("DO NOTHING"))
    }
}

impl MergeWhen<Matched> {
    /// Updates the matched target row. The closure lists the assignments, and at least one is required.
    ///
    /// ### Example
    ///
    /// ```
    /// use uniquery::builder::*;
    /// # use uniquery::compiler::PostgresDialect;
    ///
    /// let query = Merge::into("stock")
    ///     .using("deliveries", col("stock.sku").eq(col("deliveries.sku")))
    ///     .when_matched()
    ///     .then_update(|update| {
    ///         update.set("quantity", col("stock.quantity").add(col("deliveries.quantity")))
    ///     });
    /// # assert_eq!(query.compile::<PostgresDialect>().unwrap().sql, r#"MERGE INTO "stock" USING "deliveries" ON "stock"."sku" = "deliveries"."sku" WHEN MATCHED THEN UPDATE SET "quantity" = "stock"."quantity" + "deliveries"."quantity""#);
    /// ```
    ///
    /// The generated SQL (PostgreSQL):
    ///
    /// ```sql
    /// MERGE INTO "stock" USING "deliveries" ON "stock"."sku" = "deliveries"."sku" WHEN MATCHED THEN UPDATE SET "quantity" = "stock"."quantity" + "deliveries"."quantity"
    /// ```
    pub fn then_update(self, build: impl FnOnce(MergeUpdate) -> MergeUpdate) -> Merge {
        let update = build(MergeUpdate {
            updates: Vec::new(),
        });
        let mut action = Action::default();
        if update.updates.is_empty() {
            // Nothing to set: an empty name, which `compile_query` rejects.
            action.push(
                "UPDATE SET ",
                IdentifierNode {
                    name: String::new(),
                },
            );
        }
        let mut separator = "UPDATE SET ";
        for update in update.updates {
            action.push(separator, update);
            separator = ", ";
        }
        self.finish(action.end(""))
    }

    /// Deletes the matched target row. Not available in a `WHEN NOT MATCHED` branch.
    ///
    /// ### Example
    ///
    /// ```
    /// use uniquery::builder::*;
    /// # use uniquery::compiler::PostgresDialect;
    ///
    /// let query = Merge::into("subscriptions")
    ///     .using("cancellations", col("subscriptions.id").eq(col("cancellations.id")))
    ///     .when_matched()
    ///     .then_delete();
    /// # assert_eq!(query.compile::<PostgresDialect>().unwrap().sql, r#"MERGE INTO "subscriptions" USING "cancellations" ON "subscriptions"."id" = "cancellations"."id" WHEN MATCHED THEN DELETE"#);
    /// ```
    ///
    /// The generated SQL (PostgreSQL):
    ///
    /// ```sql
    /// MERGE INTO "subscriptions" USING "cancellations" ON "subscriptions"."id" = "cancellations"."id" WHEN MATCHED THEN DELETE
    /// ```
    pub fn then_delete(self) -> Merge {
        self.finish(Action::default().end("DELETE"))
    }
}

impl MergeWhen<NotMatched> {
    /// Inserts a row for a source row with no match, naming the columns and their values.
    ///
    /// ### Example
    ///
    /// ```
    /// use uniquery::builder::*;
    /// # use uniquery::compiler::PostgresDialect;
    ///
    /// let query = Merge::into("stock")
    ///     .using("deliveries", col("stock.sku").eq(col("deliveries.sku")))
    ///     .when_not_matched()
    ///     .then_insert(("sku", "quantity"), (col("deliveries.sku"), col("deliveries.quantity")));
    /// # assert_eq!(query.compile::<PostgresDialect>().unwrap().sql, r#"MERGE INTO "stock" USING "deliveries" ON "stock"."sku" = "deliveries"."sku" WHEN NOT MATCHED THEN INSERT ("sku", "quantity") VALUES ("deliveries"."sku", "deliveries"."quantity")"#);
    /// ```
    ///
    /// The generated SQL (PostgreSQL):
    ///
    /// ```sql
    /// MERGE INTO "stock" USING "deliveries" ON "stock"."sku" = "deliveries"."sku" WHEN NOT MATCHED THEN INSERT ("sku", "quantity") VALUES ("deliveries"."sku", "deliveries"."quantity")
    /// ```
    pub fn then_insert(self, columns: impl IntoExprs, values: impl IntoValues) -> Merge {
        let mut action = Action::default();
        let mut separator = "INSERT (";
        for column in columns.into_exprs() {
            action.push(separator, column.into_column_name());
            separator = ", ";
        }
        let mut separator = ") VALUES (";
        for value in values.into_values() {
            action.push(separator, value);
            separator = ", ";
        }
        self.finish(action.end(")"))
    }
}

// -------------------- UPDATE Assignments --------------------

/// The `UPDATE SET` assignments of a `WHEN` branch.
#[derive(Debug, Clone, PartialEq)]
pub struct MergeUpdate {
    updates: Vec<ColumnUpdateNode>,
}

impl MergeUpdate {
    /// Assigns a value to a column of the matched row. Repeated calls append.
    ///
    /// ### Example
    ///
    /// ```
    /// use uniquery::builder::*;
    /// # use uniquery::compiler::PostgresDialect;
    ///
    /// let query = Merge::into("stock")
    ///     .using("deliveries", col("stock.sku").eq(col("deliveries.sku")))
    ///     .when_matched()
    ///     .then_update(|update| {
    ///         update
    ///             .set("quantity", col("deliveries.quantity"))
    ///             .set("restocked", true)
    ///     });
    /// # assert_eq!(query.compile::<PostgresDialect>().unwrap().sql, r#"MERGE INTO "stock" USING "deliveries" ON "stock"."sku" = "deliveries"."sku" WHEN MATCHED THEN UPDATE SET "quantity" = "deliveries"."quantity", "restocked" = $1"#);
    /// ```
    ///
    /// The generated SQL (PostgreSQL):
    ///
    /// ```sql
    /// MERGE INTO "stock" USING "deliveries" ON "stock"."sku" = "deliveries"."sku" WHEN MATCHED THEN UPDATE SET "quantity" = "deliveries"."quantity", "restocked" = $1
    /// ```
    pub fn set(mut self, column: impl IntoExpr, value: impl IntoValue) -> Self {
        self.updates.push(ColumnUpdateNode {
            column: Box::new(column.into_expr().into()),
            value: Box::new(value.into_value().into()),
        });
        self
    }
}
