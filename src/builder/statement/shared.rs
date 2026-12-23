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
                self.node.explain = Some(ExplainNode {
                    format: None,
                    options: None,
                });
                self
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
                self.node.explain = Some(ExplainNode {
                    format: None,
                    options: Some(Box::new(analyze.into())),
                });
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

        impl From<$ty> for Cte {
            fn from(builder: $ty) -> Self {
                Cte::new(builder.node.into())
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
            pub fn returning(mut self, selections: impl IntoColumns) -> Self {
                self.node
                    .returning
                    .get_or_insert_with(|| ReturningNode {
                        selections: Vec::new(),
                    })
                    .selections
                    .extend(
                        selections
                            .into_columns()
                            .into_iter()
                            .map(Expr::into_selection),
                    );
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
            pub fn $name(mut self, table: impl IntoTable, on: Expr) -> Self {
                self.node.joins.get_or_insert_with(Vec::new).push(JoinNode {
                    join_type: JoinType::$kind,
                    table: Box::new(table.into_table().into()),
                    on: Some(OnNode {
                        on: Box::new(on.into()),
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
            pub fn where_(mut self, condition: Expr) -> Self {
                add_where(&mut self.node.filter, condition);
                self
            }

            /// `ORDER BY`. Appends. In `UPDATE` and `DELETE` only MySQL and
            /// some SQLite builds accept it.
            ///
            #[doc = example!($new, ".order_by((col(\"a\").desc(), \"b\"))")]
            pub fn order_by(mut self, items: impl IntoColumns) -> Self {
                self.node
                    .order_by
                    .get_or_insert_with(|| OrderByNode { items: Vec::new() })
                    .items
                    .extend(
                        items
                            .into_columns()
                            .into_iter()
                            .map(Expr::into_order_by_item),
                    );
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
                    table: Box::new(table.into_table().into()),
                    on: None,
                });
                self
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
