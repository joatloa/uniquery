use super::{
    cte::{Cte, IntoCteName, empty_with, push_cte},
    select::Select,
    shared::{analyze, explain_node, push_end_modifier, push_returning},
};
use crate::{
    builder::{
        convert::*,
        expr::{Expr, add_where},
    },
    compiler::{CompileError, CompiledQuery, DialectKind, SqlCompiler},
    node::*,
};

// -------------------- Insert --------------------

/// An `INSERT` statement.
///
/// ```
/// use uniquery::builder::Insert;
/// let query = Insert::into("users")
///     .columns(("name", "age"))
///     .values(("Ada", 36))
///     .values(("Linus", 55))
///     .returning("id");
/// # let _ = query;
/// ```
#[derive(Debug, Clone, PartialEq)]
pub struct Insert {
    node: InsertQueryNode,
}

fn update(column: impl IntoExpr, value: impl IntoValue) -> ColumnUpdateNode {
    ColumnUpdateNode {
        column: Box::new(column.into_expr().into()),
        value: Box::new(value.into_value().into()),
    }
}

impl Insert {
    // ----- Construction

    /// Creates an `INSERT INTO` statement for a table. Add rows with `values`, `rows`, `from_select` or `default_values`.
    ///
    /// ### Example
    ///
    /// ```
    /// use uniquery::builder::*;
    /// # use uniquery::compiler::PostgresDialect;
    ///
    /// let query = Insert::into("public.users")
    ///     .columns(("email", "name"))
    ///     .values(("ada@example.com", "Ada"));
    /// # assert_eq!(query.compile::<PostgresDialect>().unwrap().sql, r#"INSERT INTO "public"."users" ("email", "name") VALUES ($1, $2)"#);
    /// ```
    ///
    /// The generated SQL (PostgreSQL):
    ///
    /// ```sql
    /// INSERT INTO "public"."users" ("email", "name") VALUES ($1, $2)
    /// ```
    pub fn into(table: impl Into<TableNode>) -> Self {
        Self {
            node: InsertQueryNode {
                into: Some(table.into()),
                columns: None,
                values: None,
                returning: None,
                on_conflict: None,
                on_duplicate_key: None,
                with: None,
                or_action: None,
                replace: None,
                explain: None,
                default_values: None,
                end_modifiers: None,
                top: None,
                output: None,
            },
        }
    }

    // ----- Common Table Expressions

    /// Adds a common table expression to the `INSERT` with `WITH`. Repeated calls append. A name can list its columns: `("recent", ["id"])`.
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
    /// let query = Insert::into("events")
    ///     .columns(("user_id", "kind"))
    ///     .values((7, "login"))
    ///     .with("recent", recent)
    ///     .on_conflict("user_id")
    ///     .do_nothing();
    /// # assert_eq!(query.compile::<PostgresDialect>().unwrap().sql, r#"WITH "recent" AS (SELECT "id" FROM "users" WHERE "created_at" > $1) INSERT INTO "events" ("user_id", "kind") VALUES ($2, $3) ON CONFLICT ("user_id") DO NOTHING"#);
    /// ```
    ///
    /// The generated SQL (PostgreSQL):
    ///
    /// ```sql
    /// WITH "recent" AS (SELECT "id" FROM "users" WHERE "created_at" > $1) INSERT INTO "events" ("user_id", "kind") VALUES ($2, $3) ON CONFLICT ("user_id") DO NOTHING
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
    /// let query = Insert::into("events")
    ///     .columns(("user_id", "kind"))
    ///     .values((7, "login"))
    ///     .with(("tree", ["id"]), tree)
    ///     .with_recursive();
    /// # assert_eq!(query.compile::<PostgresDialect>().unwrap().sql, r#"WITH RECURSIVE "tree"("id") AS (SELECT "id" FROM "categories" WHERE "id" = $1 UNION ALL SELECT "categories"."id" FROM "tree" INNER JOIN "categories" ON "categories"."parent_id" = "tree"."id") INSERT INTO "events" ("user_id", "kind") VALUES ($2, $3)"#);
    /// ```
    ///
    /// The generated SQL (PostgreSQL):
    ///
    /// ```sql
    /// WITH RECURSIVE "tree"("id") AS (SELECT "id" FROM "categories" WHERE "id" = $1 UNION ALL SELECT "categories"."id" FROM "tree" INNER JOIN "categories" ON "categories"."parent_id" = "tree"."id") INSERT INTO "events" ("user_id", "kind") VALUES ($2, $3)
    /// ```
    pub fn with_recursive(mut self) -> Self {
        self.node.with.get_or_insert_with(empty_with).recursive = Some(true);
        self
    }

    // ----- Rows

    /// Names the columns that receive values. Repeated calls append. Column names cannot be qualified with a table.
    ///
    /// ### Example
    ///
    /// ```
    /// use uniquery::builder::*;
    /// # use uniquery::compiler::PostgresDialect;
    ///
    /// let query = Insert::into("products")
    ///     .columns(("sku", "name", "price"))
    ///     .values(("A-1", "Lamp", 4500));
    /// # assert_eq!(query.compile::<PostgresDialect>().unwrap().sql, r#"INSERT INTO "products" ("sku", "name", "price") VALUES ($1, $2, $3)"#);
    /// ```
    ///
    /// The generated SQL (PostgreSQL):
    ///
    /// ```sql
    /// INSERT INTO "products" ("sku", "name", "price") VALUES ($1, $2, $3)
    /// ```
    pub fn columns(mut self, columns: impl IntoExprs) -> Self {
        self.node
            .columns
            .get_or_insert_with(Vec::new)
            .extend(columns.into_exprs().into_iter().map(Expr::into_column_name));
        self
    }

    /// Adds one row, in the order of `columns`. Each call adds another row. Replaces rows set by `from_select`.
    ///
    /// ### Example
    ///
    /// ```
    /// use uniquery::builder::*;
    /// # use uniquery::compiler::PostgresDialect;
    ///
    /// let query = Insert::into("users")
    ///     .columns(("name", "age"))
    ///     .values(("Ada", 36))
    ///     .values(("Linus", 55));
    /// # assert_eq!(query.compile::<PostgresDialect>().unwrap().sql, r#"INSERT INTO "users" ("name", "age") VALUES ($1, $2), ($3, $4)"#);
    /// ```
    ///
    /// The generated SQL (PostgreSQL):
    ///
    /// ```sql
    /// INSERT INTO "users" ("name", "age") VALUES ($1, $2), ($3, $4)
    /// ```
    pub fn values(mut self, row: impl IntoValues) -> Self {
        let row = ValuesItemNode::ValueList(ValueListNode {
            values: row.into_values().into_iter().map(Into::into).collect(),
        });
        match self.node.values.as_deref_mut() {
            Some(OperationNode::ValuesNode(values)) => values.values.push(row),
            _ => self.node.values = Some(Box::new(ValuesNode { values: vec![row] }.into())),
        }
        self.node.default_values = None;
        self
    }

    /// Adds many rows at once from any iterator. Appends to earlier rows.
    ///
    /// ### Example
    ///
    /// ```
    /// use uniquery::builder::*;
    /// # use uniquery::compiler::PostgresDialect;
    ///
    /// let tags = vec![("rust", 1), ("sql", 2)];
    /// let query = Insert::into("tags").columns(("name", "position")).rows(tags);
    /// # assert_eq!(query.compile::<PostgresDialect>().unwrap().sql, r#"INSERT INTO "tags" ("name", "position") VALUES ($1, $2), ($3, $4)"#);
    /// ```
    ///
    /// The generated SQL (PostgreSQL):
    ///
    /// ```sql
    /// INSERT INTO "tags" ("name", "position") VALUES ($1, $2), ($3, $4)
    /// ```
    pub fn rows(self, rows: impl IntoIterator<Item = impl IntoValues>) -> Self {
        rows.into_iter().fold(self, Self::values)
    }

    /// Inserts the result of a query instead of literal rows. Replaces any rows.
    ///
    /// ### Example
    ///
    /// ```
    /// use uniquery::builder::*;
    /// # use uniquery::compiler::PostgresDialect;
    ///
    /// let expired = Select::from("sessions")
    ///     .select(("id", "user_id"))
    ///     .where_(col("expired").eq(true));
    /// let query = Insert::into("session_archive")
    ///     .columns(("id", "user_id"))
    ///     .from_select(expired);
    /// # assert_eq!(query.compile::<PostgresDialect>().unwrap().sql, r#"INSERT INTO "session_archive" ("id", "user_id") SELECT "id", "user_id" FROM "sessions" WHERE "expired" = $1"#);
    /// ```
    ///
    /// The generated SQL (PostgreSQL):
    ///
    /// ```sql
    /// INSERT INTO "session_archive" ("id", "user_id") SELECT "id", "user_id" FROM "sessions" WHERE "expired" = $1
    /// ```
    pub fn from_select(mut self, select: Select) -> Self {
        self.node.values = Some(Box::new(select.into()));
        self.node.default_values = None;
        self
    }

    /// Inserts one row made of column defaults, with `DEFAULT VALUES`. Replaces any rows. Not supported by MySQL.
    ///
    /// ### Example
    ///
    /// ```
    /// use uniquery::builder::*;
    /// # use uniquery::compiler::PostgresDialect;
    ///
    /// let query = Insert::into("visits").default_values().returning("id");
    /// # assert_eq!(query.compile::<PostgresDialect>().unwrap().sql, r#"INSERT INTO "visits" DEFAULT VALUES RETURNING "id""#);
    /// ```
    ///
    /// The generated SQL (PostgreSQL):
    ///
    /// ```sql
    /// INSERT INTO "visits" DEFAULT VALUES RETURNING "id"
    /// ```
    pub fn default_values(mut self) -> Self {
        self.node.values = None;
        self.node.default_values = Some(true);
        self
    }

    // ----- Conflict Handling

    /// Turns the statement into `REPLACE INTO`, which deletes a conflicting row before inserting. SQLite and MySQL only.
    ///
    /// ### Example
    ///
    /// ```
    /// use uniquery::builder::*;
    /// # use uniquery::compiler::MysqlDialect;
    ///
    /// let query = Insert::into("settings")
    ///     .replace()
    ///     .columns(("name", "value"))
    ///     .values(("theme", "dark"));
    /// # assert_eq!(query.compile::<MysqlDialect>().unwrap().sql, r#"REPLACE INTO `settings` (`name`, `value`) VALUES (?, ?)"#);
    /// ```
    ///
    /// The generated SQL (MySQL):
    ///
    /// ```sql
    /// REPLACE INTO `settings` (`name`, `value`) VALUES (?, ?)
    /// ```
    pub fn replace(mut self) -> Self {
        self.node.replace = Some(true);
        self
    }

    /// Skips rows that violate a constraint: `INSERT OR IGNORE` on SQLite, `INSERT IGNORE` on MySQL. On PostgreSQL use `on_conflict(..).do_nothing()`.
    ///
    /// ### Example
    ///
    /// ```
    /// use uniquery::builder::*;
    /// # use uniquery::compiler::SqliteDialect;
    ///
    /// let query = Insert::into("tags")
    ///     .or_ignore()
    ///     .columns("name")
    ///     .values("rust");
    /// # assert_eq!(query.compile::<SqliteDialect>().unwrap().sql, r#"INSERT OR IGNORE INTO "tags" ("name") VALUES (?)"#);
    /// ```
    ///
    /// The generated SQL (SQLite):
    ///
    /// ```sql
    /// INSERT OR IGNORE INTO "tags" ("name") VALUES (?)
    /// ```
    pub fn or_ignore(mut self) -> Self {
        self.node.or_action = Some(OrActionNode {
            action: "ignore".into(),
        });
        self
    }

    /// Replaces rows that violate a constraint with `INSERT OR REPLACE`. SQLite only; on MySQL use `replace`.
    ///
    /// ### Example
    ///
    /// ```
    /// use uniquery::builder::*;
    /// # use uniquery::compiler::SqliteDialect;
    ///
    /// let query = Insert::into("settings")
    ///     .or_replace()
    ///     .columns(("name", "value"))
    ///     .values(("theme", "dark"));
    /// # assert_eq!(query.compile::<SqliteDialect>().unwrap().sql, r#"INSERT OR REPLACE INTO "settings" ("name", "value") VALUES (?, ?)"#);
    /// ```
    ///
    /// The generated SQL (SQLite):
    ///
    /// ```sql
    /// INSERT OR REPLACE INTO "settings" ("name", "value") VALUES (?, ?)
    /// ```
    pub fn or_replace(mut self) -> Self {
        self.node.or_action = Some(OrActionNode {
            action: "replace".into(),
        });
        self
    }

    /// Like `on_conflict`, for a unique index over an expression such as `lower(email)`. PostgreSQL and SQLite.
    ///
    /// ### Example
    ///
    /// ```
    /// use uniquery::builder::*;
    /// # use uniquery::compiler::PostgresDialect;
    ///
    /// let query = Insert::into("users")
    ///     .columns("email")
    ///     .values("Ada@example.com")
    ///     .on_conflict_expr(function("lower", "email"))
    ///     .do_nothing();
    /// # assert_eq!(query.compile::<PostgresDialect>().unwrap().sql, r#"INSERT INTO "users" ("email") VALUES ($1) ON CONFLICT (lower("email")) DO NOTHING"#);
    /// ```
    ///
    /// The generated SQL (PostgreSQL):
    ///
    /// ```sql
    /// INSERT INTO "users" ("email") VALUES ($1) ON CONFLICT (lower("email")) DO NOTHING
    /// ```
    pub fn on_conflict_expr(self, expression: impl IntoExpr) -> InsertConflict {
        let mut conflict = InsertConflict::new(self, None, None);
        conflict.node.index_expression = Some(Box::new(expression.into_expr().into()));
        conflict
    }

    /// Starts an `ON CONFLICT (columns)` clause. Finish it with `do_nothing` or `do_update`. Replaces an earlier conflict clause. PostgreSQL and SQLite.
    ///
    /// ### Example
    ///
    /// ```
    /// use uniquery::builder::*;
    /// # use uniquery::compiler::PostgresDialect;
    ///
    /// let query = Insert::into("users")
    ///     .columns(("email", "name"))
    ///     .values(("ada@example.com", "Ada"))
    ///     .on_conflict("email")
    ///     .do_update(|update| update.set("name", col("excluded.name")));
    /// # assert_eq!(query.compile::<PostgresDialect>().unwrap().sql, r#"INSERT INTO "users" ("email", "name") VALUES ($1, $2) ON CONFLICT ("email") DO UPDATE SET "name" = "excluded"."name""#);
    /// ```
    ///
    /// The generated SQL (PostgreSQL):
    ///
    /// ```sql
    /// INSERT INTO "users" ("email", "name") VALUES ($1, $2) ON CONFLICT ("email") DO UPDATE SET "name" = "excluded"."name"
    /// ```
    pub fn on_conflict(self, columns: impl IntoExprs) -> InsertConflict {
        let columns = columns
            .into_exprs()
            .into_iter()
            .map(Expr::into_column_name)
            .collect();
        InsertConflict::new(self, Some(columns), None)
    }

    /// Names the conflicting constraint with `ON CONFLICT ON CONSTRAINT`. Replaces an earlier conflict clause. PostgreSQL only.
    ///
    /// ### Example
    ///
    /// ```
    /// use uniquery::builder::*;
    /// # use uniquery::compiler::PostgresDialect;
    ///
    /// let query = Insert::into("users")
    ///     .columns("email")
    ///     .values("ada@example.com")
    ///     .on_constraint("users_email_key")
    ///     .do_nothing();
    /// # assert_eq!(query.compile::<PostgresDialect>().unwrap().sql, r#"INSERT INTO "users" ("email") VALUES ($1) ON CONFLICT ON CONSTRAINT "users_email_key" DO NOTHING"#);
    /// ```
    ///
    /// The generated SQL (PostgreSQL):
    ///
    /// ```sql
    /// INSERT INTO "users" ("email") VALUES ($1) ON CONFLICT ON CONSTRAINT "users_email_key" DO NOTHING
    /// ```
    pub fn on_constraint(self, name: impl Into<String>) -> InsertConflict {
        let name = IdentifierNode { name: name.into() };
        InsertConflict::new(self, None, Some(name))
    }

    /// Updates the existing row when a unique key already exists, with `ON DUPLICATE KEY UPDATE`. Repeated calls append. MySQL only.
    ///
    /// ### Example
    ///
    /// ```
    /// use uniquery::builder::*;
    /// # use uniquery::compiler::MysqlDialect;
    ///
    /// let query = Insert::into("page_views")
    ///     .columns(("page", "views"))
    ///     .values(("/home", 1))
    ///     .on_duplicate_key_update("views", col("views").add(1));
    /// # assert_eq!(query.compile::<MysqlDialect>().unwrap().sql, r#"INSERT INTO `page_views` (`page`, `views`) VALUES (?, ?) ON DUPLICATE KEY UPDATE `views` = `views` + ?"#);
    /// ```
    ///
    /// The generated SQL (MySQL):
    ///
    /// ```sql
    /// INSERT INTO `page_views` (`page`, `views`) VALUES (?, ?) ON DUPLICATE KEY UPDATE `views` = `views` + ?
    /// ```
    pub fn on_duplicate_key_update(mut self, column: impl IntoExpr, value: impl IntoValue) -> Self {
        self.node
            .on_duplicate_key
            .get_or_insert_with(|| OnDuplicateKeyNode {
                updates: Vec::new(),
            })
            .updates
            .push(update(column, value));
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
    /// let query = Insert::into("events")
    ///     .columns(("user_id", "kind"))
    ///     .values((7, "login"))
    ///     .returning("id");
    /// # assert_eq!(query.compile::<PostgresDialect>().unwrap().sql, r#"INSERT INTO "events" ("user_id", "kind") VALUES ($1, $2) RETURNING "id""#);
    /// ```
    ///
    /// The generated SQL (PostgreSQL):
    ///
    /// ```sql
    /// INSERT INTO "events" ("user_id", "kind") VALUES ($1, $2) RETURNING "id"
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
    /// let query = Insert::into("events")
    ///     .columns(("user_id", "kind"))
    ///     .values((7, "login"))
    ///     .explain();
    /// # assert_eq!(query.compile::<PostgresDialect>().unwrap().sql, r#"EXPLAIN INSERT INTO "events" ("user_id", "kind") VALUES ($1, $2)"#);
    /// ```
    ///
    /// The generated SQL (PostgreSQL):
    ///
    /// ```sql
    /// EXPLAIN INSERT INTO "events" ("user_id", "kind") VALUES ($1, $2)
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
    /// let query = Insert::into("events")
    ///     .columns(("user_id", "kind"))
    ///     .values((7, "login"))
    ///     .explain_format(ExplainFormat::Json);
    /// # assert_eq!(query.compile::<PostgresDialect>().unwrap().sql, r#"EXPLAIN (FORMAT JSON) INSERT INTO "events" ("user_id", "kind") VALUES ($1, $2)"#);
    /// ```
    ///
    /// The generated SQL (PostgreSQL):
    ///
    /// ```sql
    /// EXPLAIN (FORMAT JSON) INSERT INTO "events" ("user_id", "kind") VALUES ($1, $2)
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
    /// let query = Insert::into("events")
    ///     .columns(("user_id", "kind"))
    ///     .values((7, "login"))
    ///     .explain_analyze();
    /// # assert_eq!(query.compile::<PostgresDialect>().unwrap().sql, r#"EXPLAIN (ANALYZE) INSERT INTO "events" ("user_id", "kind") VALUES ($1, $2)"#);
    /// ```
    ///
    /// The generated SQL (PostgreSQL):
    ///
    /// ```sql
    /// EXPLAIN (ANALYZE) INSERT INTO "events" ("user_id", "kind") VALUES ($1, $2)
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
    /// let query = Insert::into("events")
    ///     .columns(("user_id", "kind"))
    ///     .values((7, "login"))
    ///     .modifier("-- requested by billing");
    /// # assert_eq!(query.compile::<PostgresDialect>().unwrap().sql, r#"INSERT INTO "events" ("user_id", "kind") VALUES ($1, $2) -- requested by billing"#);
    /// ```
    ///
    /// The generated SQL (PostgreSQL):
    ///
    /// ```sql
    /// INSERT INTO "events" ("user_id", "kind") VALUES ($1, $2) -- requested by billing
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
    /// let changed = Insert::into("events")
    ///     .columns(("user_id", "kind"))
    ///     .values((7, "login"))
    ///     .returning("id");
    /// let query = Select::from("changed")
    ///     .with("changed", changed.materialized())
    ///     .select(count_all());
    /// # assert_eq!(query.compile::<PostgresDialect>().unwrap().sql, r#"WITH "changed" AS MATERIALIZED (INSERT INTO "events" ("user_id", "kind") VALUES ($1, $2) RETURNING "id") SELECT count(*) FROM "changed""#);
    /// ```
    ///
    /// The generated SQL (PostgreSQL):
    ///
    /// ```sql
    /// WITH "changed" AS MATERIALIZED (INSERT INTO "events" ("user_id", "kind") VALUES ($1, $2) RETURNING "id") SELECT count(*) FROM "changed"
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
    /// let changed = Insert::into("events")
    ///     .columns(("user_id", "kind"))
    ///     .values((7, "login"))
    ///     .returning("id");
    /// let query = Select::from("changed")
    ///     .with("changed", changed.not_materialized())
    ///     .select(count_all());
    /// # assert_eq!(query.compile::<PostgresDialect>().unwrap().sql, r#"WITH "changed" AS NOT MATERIALIZED (INSERT INTO "events" ("user_id", "kind") VALUES ($1, $2) RETURNING "id") SELECT count(*) FROM "changed""#);
    /// ```
    ///
    /// The generated SQL (PostgreSQL):
    ///
    /// ```sql
    /// WITH "changed" AS NOT MATERIALIZED (INSERT INTO "events" ("user_id", "kind") VALUES ($1, $2) RETURNING "id") SELECT count(*) FROM "changed"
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
    /// let query = Insert::into("events")
    ///     .columns(("user_id", "kind"))
    ///     .values((7, "login"));
    /// let compiled = query.compile::<PostgresDialect>().unwrap();
    /// # assert_eq!(compiled.sql, r#"INSERT INTO "events" ("user_id", "kind") VALUES ($1, $2)"#);
    /// ```
    ///
    /// The generated SQL (PostgreSQL):
    ///
    /// ```sql
    /// INSERT INTO "events" ("user_id", "kind") VALUES ($1, $2)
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
    /// let node = Insert::into("events")
    ///     .columns(("user_id", "kind"))
    ///     .values((7, "login"));
    /// # assert_eq!(node.compile::<PostgresDialect>().unwrap().sql, r#"INSERT INTO "events" ("user_id", "kind") VALUES ($1, $2)"#);
    /// ```
    ///
    /// The generated SQL (PostgreSQL):
    ///
    /// ```sql
    /// INSERT INTO "events" ("user_id", "kind") VALUES ($1, $2)
    /// ```
    pub fn build(self) -> InsertQueryNode {
        self.node
    }
}

// -------------------- Conversions --------------------

impl From<Insert> for OperationNode {
    fn from(builder: Insert) -> Self {
        builder.node.into()
    }
}

/// Re-enters the builder from a node, to inspect or extend it.
impl From<InsertQueryNode> for Insert {
    fn from(node: InsertQueryNode) -> Self {
        Self { node }
    }
}

impl From<Insert> for Cte {
    fn from(builder: Insert) -> Self {
        Cte::new(builder.node.into())
    }
}

// -------------------- ON CONFLICT --------------------

/// An `ON CONFLICT` clause waiting for its action.
#[derive(Debug, Clone, PartialEq)]
#[must_use = "finish with do_nothing or do_update"]
pub struct InsertConflict {
    insert: Insert,
    node: OnConflictNode,
}

impl InsertConflict {
    fn new(
        insert: Insert,
        columns: Option<Vec<ColumnNode>>,
        constraint: Option<IdentifierNode>,
    ) -> Self {
        Self {
            insert,
            node: OnConflictNode {
                columns,
                constraint,
                index_expression: None,
                index_where: None,
                updates: None,
                update_where: None,
                do_nothing: None,
            },
        }
    }

    /// Gives the predicate of a partial unique index, so that it can be chosen as the conflict target. Repeated calls are joined with `AND`.
    ///
    /// ### Example
    ///
    /// ```
    /// use uniquery::builder::*;
    /// # use uniquery::compiler::PostgresDialect;
    ///
    /// let query = Insert::into("users")
    ///     .columns("email")
    ///     .values("ada@example.com")
    ///     .on_conflict("email")
    ///     .where_(col("deleted_at").is_null())
    ///     .do_nothing();
    /// # assert_eq!(query.compile::<PostgresDialect>().unwrap().sql, r#"INSERT INTO "users" ("email") VALUES ($1) ON CONFLICT ("email") WHERE "deleted_at" IS NULL DO NOTHING"#);
    /// ```
    ///
    /// The generated SQL (PostgreSQL):
    ///
    /// ```sql
    /// INSERT INTO "users" ("email") VALUES ($1) ON CONFLICT ("email") WHERE "deleted_at" IS NULL DO NOTHING
    /// ```
    pub fn where_(mut self, condition: impl Into<Expr>) -> Self {
        add_where(&mut self.node.index_where, condition);
        self
    }

    /// Skips the conflicting row with `DO NOTHING`.
    ///
    /// ### Example
    ///
    /// ```
    /// use uniquery::builder::*;
    /// # use uniquery::compiler::PostgresDialect;
    ///
    /// let query = Insert::into("likes")
    ///     .columns(("user_id", "post_id"))
    ///     .values((1, 42))
    ///     .on_conflict(("user_id", "post_id"))
    ///     .do_nothing();
    /// # assert_eq!(query.compile::<PostgresDialect>().unwrap().sql, r#"INSERT INTO "likes" ("user_id", "post_id") VALUES ($1, $2) ON CONFLICT ("user_id", "post_id") DO NOTHING"#);
    /// ```
    ///
    /// The generated SQL (PostgreSQL):
    ///
    /// ```sql
    /// INSERT INTO "likes" ("user_id", "post_id") VALUES ($1, $2) ON CONFLICT ("user_id", "post_id") DO NOTHING
    /// ```
    pub fn do_nothing(mut self) -> Insert {
        self.node.do_nothing = Some(true);
        self.finish()
    }

    /// Updates the existing row with `DO UPDATE SET`. The closure lists the assignments; `excluded` names the row that was rejected.
    ///
    /// ### Example
    ///
    /// ```
    /// use uniquery::builder::*;
    /// # use uniquery::compiler::PostgresDialect;
    ///
    /// let query = Insert::into("stock")
    ///     .columns(("sku", "quantity"))
    ///     .values(("A-1", 5))
    ///     .on_conflict("sku")
    ///     .do_update(|update| {
    ///         update.set("quantity", col("stock.quantity").add(col("excluded.quantity")))
    ///     });
    /// # assert_eq!(query.compile::<PostgresDialect>().unwrap().sql, r#"INSERT INTO "stock" ("sku", "quantity") VALUES ($1, $2) ON CONFLICT ("sku") DO UPDATE SET "quantity" = "stock"."quantity" + "excluded"."quantity""#);
    /// ```
    ///
    /// The generated SQL (PostgreSQL):
    ///
    /// ```sql
    /// INSERT INTO "stock" ("sku", "quantity") VALUES ($1, $2) ON CONFLICT ("sku") DO UPDATE SET "quantity" = "stock"."quantity" + "excluded"."quantity"
    /// ```
    pub fn do_update(mut self, build: impl FnOnce(ConflictUpdate) -> ConflictUpdate) -> Insert {
        let update = build(ConflictUpdate {
            updates: Vec::new(),
            filter: None,
        });
        self.node.updates = Some(update.updates);
        self.node.update_where = update.filter;
        self.finish()
    }

    fn finish(mut self) -> Insert {
        self.insert.node.on_conflict = Some(self.node);
        self.insert
    }
}

/// The `DO UPDATE` action of a conflict clause.
#[derive(Debug, Clone, PartialEq)]
pub struct ConflictUpdate {
    updates: Vec<ColumnUpdateNode>,
    filter: Option<WhereNode>,
}

impl ConflictUpdate {
    /// Assigns a value to a column of the existing row. Repeated calls append.
    ///
    /// ### Example
    ///
    /// ```
    /// use uniquery::builder::*;
    /// # use uniquery::compiler::PostgresDialect;
    ///
    /// let query = Insert::into("users")
    ///     .columns(("email", "name"))
    ///     .values(("ada@example.com", "Ada"))
    ///     .on_conflict("email")
    ///     .do_update(|update| update.set("name", "Ada").set("visits", col("users.visits").add(1)));
    /// # assert_eq!(query.compile::<PostgresDialect>().unwrap().sql, r#"INSERT INTO "users" ("email", "name") VALUES ($1, $2) ON CONFLICT ("email") DO UPDATE SET "name" = $3, "visits" = "users"."visits" + $4"#);
    /// ```
    ///
    /// The generated SQL (PostgreSQL):
    ///
    /// ```sql
    /// INSERT INTO "users" ("email", "name") VALUES ($1, $2) ON CONFLICT ("email") DO UPDATE SET "name" = $3, "visits" = "users"."visits" + $4
    /// ```
    pub fn set(mut self, column: impl IntoExpr, value: impl IntoValue) -> Self {
        self.updates.push(update(column, value));
        self
    }

    /// Updates the existing row only when the condition holds. Repeated calls are joined with `AND`.
    ///
    /// ### Example
    ///
    /// ```
    /// use uniquery::builder::*;
    /// # use uniquery::compiler::PostgresDialect;
    ///
    /// let query = Insert::into("documents")
    ///     .columns(("id", "body"))
    ///     .values((1, "draft"))
    ///     .on_conflict("id")
    ///     .do_update(|update| {
    ///         update
    ///             .set("body", col("excluded.body"))
    ///             .where_(col("documents.locked").eq(false))
    ///     });
    /// # assert_eq!(query.compile::<PostgresDialect>().unwrap().sql, r#"INSERT INTO "documents" ("id", "body") VALUES ($1, $2) ON CONFLICT ("id") DO UPDATE SET "body" = "excluded"."body" WHERE "documents"."locked" = $3"#);
    /// ```
    ///
    /// The generated SQL (PostgreSQL):
    ///
    /// ```sql
    /// INSERT INTO "documents" ("id", "body") VALUES ($1, $2) ON CONFLICT ("id") DO UPDATE SET "body" = "excluded"."body" WHERE "documents"."locked" = $3
    /// ```
    pub fn where_(mut self, condition: impl Into<Expr>) -> Self {
        add_where(&mut self.filter, condition);
        self
    }
}

// -------------------- Values --------------------

/// The `DEFAULT` keyword in place of one value, so the column default applies. SQLite has no such keyword and gets `NULL`.
///
/// ### Example
///
/// ```
/// use uniquery::builder::*;
/// # use uniquery::compiler::PostgresDialect;
///
/// let query = Insert::into("users")
///     .columns(("name", "created_at"))
///     .values(("Ada", default_value()));
/// # assert_eq!(query.compile::<PostgresDialect>().unwrap().sql, r#"INSERT INTO "users" ("name", "created_at") VALUES ($1, DEFAULT)"#);
/// ```
///
/// The generated SQL (PostgreSQL):
///
/// ```sql
/// INSERT INTO "users" ("name", "created_at") VALUES ($1, DEFAULT)
/// ```
pub fn default_value() -> Expr {
    Expr::from(OperationNode::from(DefaultInsertValueNode))
}
