//! Methods that several statements share. `$new` is the constructor used in the
//! generated examples.

/// A compiling example built around one method call.
macro_rules! example {
    ($new:expr, $call:literal) => {
        concat!(
            "```\nuse uniquery::builder::{expr::col, *};\nlet query = ",
            $new,
            $call,
            ";\n# let _ = (query, col(\"a\"));\n```"
        )
    };
}

/// `with`, `with_recursive`, `explain`, CTE conversion and `build`.
macro_rules! statement {
    ($ty:ident, $node:ty, $new:expr) => {
        impl $ty {
            /// Adds a common table expression. Appends.
            ///
            #[doc = example!($new, ".with((\"recent\", [\"id\"]), Select::from(\"b\").select(\"id\"))")]
            pub fn with(mut self, name: impl IntoCteName, query: impl Into<Cte>) -> Self {
                push_cte(&mut self.node.with, name, query.into());
                self
            }

            /// Makes the `WITH` clause `RECURSIVE`. Repeating it changes nothing.
            ///
            #[doc = example!($new, ".with_recursive()")]
            pub fn with_recursive(mut self) -> Self {
                self.node.with.get_or_insert_with(empty_with).recursive = Some(true);
                self
            }

            /// Prefixes `EXPLAIN`. Replaces an earlier `explain*` call.
            ///
            #[doc = example!($new, ".explain()")]
            pub fn explain(mut self) -> Self {
                self.node.explain.get_or_insert_with(|| ExplainNode {
                    format: None,
                    options: None,
                });
                self
            }

            /// `EXPLAIN` with an output format. Combines with `explain_analyze`.
            pub fn explain_format(mut self, format: ExplainFormat) -> Self {
                self = self.explain();
                if let Some(explain) = self.node.explain.as_mut() {
                    explain.format = Some(format);
                }
                self
            }

            /// Compiles the statement for a dialect, e.g. `.compile::<PostgresDialect>()`.
            pub fn compile<D: SqlCompiler>(&self) -> Result<CompiledQuery, CompileError> {
                D::compile_query(&self.node.clone().into())
            }

            /// `EXPLAIN ANALYZE`, which runs the statement. Replaces an earlier
            /// `explain*` call. Not supported by SQLite.
            ///
            #[doc = example!($new, ".explain_analyze()")]
            pub fn explain_analyze(mut self) -> Self {
                let analyze = RawNode {
                    sql_fragments: vec!["ANALYZE".into()],
                    parameters: Vec::new(),
                };
                self = self.explain();
                if let Some(explain) = self.node.explain.as_mut() {
                    explain.options = Some(Box::new(analyze.into()));
                }
                self
            }

            /// Uses this statement as an `AS MATERIALIZED` CTE body.
            /// PostgreSQL and SQLite.
            ///
            #[doc = example!($new, ".materialized()")]
            pub fn materialized(self) -> Cte {
                let mut cte = Cte::from(self);
                cte.materialized = Some(true);
                cte
            }

            /// Uses this statement as an `AS NOT MATERIALIZED` CTE body.
            /// PostgreSQL and SQLite.
            ///
            #[doc = example!($new, ".not_materialized()")]
            pub fn not_materialized(self) -> Cte {
                let mut cte = Cte::from(self);
                cte.materialized = Some(false);
                cte
            }

            /// Returns the finished node.
            ///
            #[doc = example!($new, ".build()")]
            pub fn build(self) -> $node {
                self.node
            }
        }

        impl From<$ty> for OperationNode {
            fn from(builder: $ty) -> Self {
                builder.node.into()
            }
        }

        /// Re-enters the builder from a node, to inspect or extend it.
        impl From<$node> for $ty {
            fn from(node: $node) -> Self {
                Self { node }
            }
        }

        impl From<$ty> for Cte {
            fn from(builder: $ty) -> Self {
                Cte::new(builder.node.into())
            }
        }
    };
}

macro_rules! end_modifier {
    ($ty:ident) => {
        impl $ty {
            /// Appends raw SQL at the end of the statement. Never pass user input.
            pub fn modifier(mut self, sql: impl Into<String>) -> Self {
                let raw = RawNode {
                    sql_fragments: vec![sql.into()],
                    parameters: Vec::new(),
                };
                self.node
                    .end_modifiers
                    .get_or_insert_with(Vec::new)
                    .push(raw.into());
                self
            }
        }
    };
}

macro_rules! returning {
    ($ty:ident, $new:expr) => {
        impl $ty {
            /// `RETURNING`. Appends. Not supported by MySQL.
            ///
            #[doc = example!($new, ".returning((\"id\", col(\"name\").as_(\"n\")))")]
            pub fn returning(mut self, selections: impl IntoSelections) -> Self {
                self.node
                    .returning
                    .get_or_insert_with(|| ReturningNode {
                        selections: Vec::new(),
                    })
                    .selections
                    .extend(selections.into_selections());
                self
            }
        }
    };
}

macro_rules! join {
    ($ty:ident, $new:expr, $name:ident, $kind:ident, $call:literal, $doc:literal) => {
        impl $ty {
            #[doc = $doc]
            ///
            #[doc = example!($new, $call)]
            pub fn $name(mut self, table: impl IntoTable, on: impl Into<Expr>) -> Self {
                self.node.joins.get_or_insert_with(Vec::new).push(JoinNode {
                    join_type: JoinType::$kind,
                    table: Box::new(table.into_table()),
                    on: Some(OnNode {
                        on: Box::new(on.into().into()),
                    }),
                });
                self
            }
        }
    };
}

/// `where_`, `order_by`, `limit` and the joins.
macro_rules! filtering {
    ($ty:ident, $new:expr) => {
        impl $ty {
            /// Filters rows. Repeated calls join with `AND`.
            ///
            #[doc = example!($new, ".where_(col(\"a\").eq(1))")]
            pub fn where_(mut self, condition: impl Into<Expr>) -> Self {
                add_where(&mut self.node.filter, condition);
                self
            }

            /// `ORDER BY`. Appends. In `UPDATE` and `DELETE` only MySQL and
            /// some SQLite builds accept it.
            ///
            #[doc = example!($new, ".order_by((col(\"a\").desc(), \"b\"))")]
            pub fn order_by(mut self, items: impl IntoSortKeys) -> Self {
                self.node
                    .order_by
                    .get_or_insert_with(|| OrderByNode { items: Vec::new() })
                    .items
                    .extend(items.into_sort_keys().into_iter().map(|key| key.0));
                self
            }

            /// `LIMIT`. Replaces an earlier limit. In `UPDATE` and `DELETE`
            /// only MySQL and some SQLite builds accept it.
            ///
            #[doc = example!($new, ".limit(10)")]
            pub fn limit(mut self, rows: impl IntoValue) -> Self {
                self.node.limit = Some(LimitNode {
                    limit: Box::new(rows.into_value().into()),
                });
                self
            }

            /// `CROSS JOIN`. Appends. `UPDATE` needs `from` and `DELETE` needs
            /// `using` before any join.
            ///
            #[doc = example!($new, ".cross_join(\"b\")")]
            pub fn cross_join(mut self, table: impl IntoTable) -> Self {
                self.node.joins.get_or_insert_with(Vec::new).push(JoinNode {
                    join_type: JoinType::CrossJoin,
                    table: Box::new(table.into_table()),
                    on: None,
                });
                self
            }
        }

        impl $ty {
            /// Appends a [`Join`](crate::builder::Join) built elsewhere.
            pub fn join(mut self, join: Join) -> Self {
                self.node
                    .joins
                    .get_or_insert_with(Vec::new)
                    .push(join.into());
                self
            }

            /// `INNER JOIN LATERAL`. Not supported by SQLite.
            pub fn inner_join_lateral(self, table: impl IntoTable, on: impl Into<Expr>) -> Self {
                self.join(Join::inner_lateral(table, on))
            }

            /// `LEFT JOIN LATERAL`. Use `lit(true)` for an unconditional join.
            pub fn left_join_lateral(self, table: impl IntoTable, on: impl Into<Expr>) -> Self {
                self.join(Join::left_lateral(table, on))
            }

            /// `CROSS JOIN LATERAL`. Not supported by SQLite.
            pub fn cross_join_lateral(self, table: impl IntoTable) -> Self {
                self.join(Join::cross_lateral(table))
            }
        }

        join!(
            $ty,
            $new,
            inner_join,
            InnerJoin,
            ".inner_join(\"b\", col(\"a.id\").eq(col(\"b.id\")))",
            "`INNER JOIN`. Appends. `UPDATE` needs `from` and `DELETE` needs `using` first."
        );
        join!(
            $ty,
            $new,
            left_join,
            LeftJoin,
            ".left_join(\"b\", col(\"a.id\").eq(col(\"b.id\")))",
            "`LEFT JOIN`. Appends. `UPDATE` needs `from` and `DELETE` needs `using` first."
        );
        join!(
            $ty,
            $new,
            right_join,
            RightJoin,
            ".right_join(\"b\", col(\"a.id\").eq(col(\"b.id\")))",
            "`RIGHT JOIN`. Appends. Needs SQLite 3.39 or later."
        );
        join!(
            $ty,
            $new,
            full_join,
            FullJoin,
            ".full_join(\"b\", col(\"a.id\").eq(col(\"b.id\")))",
            "`FULL JOIN`. Appends. Not supported by MySQL."
        );
    };
}
