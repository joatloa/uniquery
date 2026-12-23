use super::cte::{Cte, IntoCteName, empty_with, push_cte};
use crate::{
    builder::{
        convert::*,
        expr::{Expr, add_where, and_into},
    },
    node::*,
};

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

statement!(Select, SelectQueryNode, "Select::from(\"a\")");
filtering!(Select, "Select::from(\"a\")");

impl Select {
    /// A `SELECT` with no `FROM`.
    ///
    /// ```
    /// use uniquery::builder::{Select, expr::val};
    /// let query = Select::new().select(val(1));
    /// # let _ = query;
    /// ```
    pub fn new() -> Self {
        Self::default()
    }

    /// Starts a `SELECT` from one or more tables.
    ///
    /// ```
    /// use uniquery::builder::Select;
    /// let query = Select::from(("users", "teams")).select("users.id");
    /// # let _ = query;
    /// ```
    pub fn from(tables: impl IntoTables) -> Self {
        let mut select = Self::new();
        select.node.from = Some(FromNode {
            froms: tables.into_tables().into_iter().map(Into::into).collect(),
        });
        select
    }

    /// Adds selections. Appends. At least one is required.
    ///
    /// ```
    /// use uniquery::builder::{Select, expr::{all, col}};
    /// let query = Select::from("a").select(("id", col("name").as_("n")));
    /// let everything = Select::from("a").select(all());
    /// # let _ = (query, everything);
    /// ```
    pub fn select(mut self, selections: impl IntoColumns) -> Self {
        self.node.selections.get_or_insert_with(Vec::new).extend(
            selections
                .into_columns()
                .into_iter()
                .map(Expr::into_selection),
        );
        self
    }

    /// `DISTINCT`. Repeating it changes nothing.
    ///
    /// ```
    /// use uniquery::builder::Select;
    /// let query = Select::from("a").select("team").distinct();
    /// # let _ = query;
    /// ```
    pub fn distinct(mut self) -> Self {
        self.node.front_modifiers = Some(vec![SelectModifierNode {
            modifier: Some(SelectModifier::Distinct),
            raw_modifier: None,
            of: None,
        }]);
        self
    }

    /// `DISTINCT ON`. Replaces an earlier call. PostgreSQL only.
    ///
    /// ```
    /// use uniquery::builder::Select;
    /// let query = Select::from("a").select("id").distinct_on("team");
    /// # let _ = query;
    /// ```
    pub fn distinct_on(mut self, expressions: impl IntoColumns) -> Self {
        self.node.distinct_on = Some(
            expressions
                .into_columns()
                .into_iter()
                .map(Into::into)
                .collect(),
        );
        self
    }

    /// `GROUP BY`. Appends.
    ///
    /// ```
    /// use uniquery::builder::Select;
    /// let query = Select::from("a").select("team").group_by("team");
    /// # let _ = query;
    /// ```
    pub fn group_by(mut self, expressions: impl IntoColumns) -> Self {
        self.node
            .group_by
            .get_or_insert_with(|| GroupByNode { items: Vec::new() })
            .items
            .extend(
                expressions
                    .into_columns()
                    .into_iter()
                    .map(|e| GroupByItemNode {
                        group_by: Box::new(e.into()),
                    }),
            );
        self
    }

    /// `HAVING`. Repeated calls join with `AND`.
    ///
    /// ```
    /// use uniquery::builder::{Select, expr::col};
    /// let query = Select::from("a").select("team").group_by("team").having(col("team").ne("x"));
    /// # let _ = query;
    /// ```
    pub fn having(mut self, condition: Expr) -> Self {
        let existing = self.node.having.take().map(|node| *node.having);
        self.node.having = Some(HavingNode {
            having: Box::new(and_into(existing, condition)),
        });
        self
    }

    /// `OFFSET`. Replaces an earlier offset. SQLite and MySQL also need a
    /// `limit`.
    ///
    /// ```
    /// use uniquery::builder::Select;
    /// let query = Select::from("a").select("id").limit(10).offset(20);
    /// # let _ = query;
    /// ```
    pub fn offset(mut self, rows: impl IntoValue) -> Self {
        self.node.offset = Some(OffsetNode {
            offset: Box::new(rows.into_value().into()),
        });
        self
    }

    fn fetch(mut self, rows: impl IntoValue, modifier: FetchModifier) -> Self {
        let row_count = match rows.into_value().0 {
            OperationNode::ValueNode(value) => value,
            _ => panic!("FETCH row count must be a value"),
        };
        self.node.fetch = Some(FetchNode {
            row_count,
            modifier,
        });
        self
    }

    /// `FETCH NEXT n ROWS ONLY`. Replaces an earlier `fetch_*` call. Not
    /// supported by SQLite or MySQL.
    ///
    /// ```
    /// use uniquery::builder::Select;
    /// let query = Select::from("a").select("id").fetch_first(10);
    /// # let _ = query;
    /// ```
    pub fn fetch_first(self, rows: impl IntoValue) -> Self {
        self.fetch(rows, FetchModifier::Only)
    }

    /// `FETCH NEXT n ROWS WITH TIES`. Replaces an earlier `fetch_*` call.
    /// PostgreSQL only.
    ///
    /// ```
    /// use uniquery::builder::Select;
    /// let query = Select::from("a").select("id").order_by("score").fetch_first_with_ties(3);
    /// # let _ = query;
    /// ```
    pub fn fetch_first_with_ties(self, rows: impl IntoValue) -> Self {
        self.fetch(rows, FetchModifier::WithTies)
    }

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

    /// `UNION`. Appends.
    ///
    /// ```
    /// use uniquery::builder::Select;
    /// let query = Select::from("a").select("id").union(Select::from("b").select("id"));
    /// # let _ = query;
    /// ```
    pub fn union(self, other: Select) -> Self {
        self.set_operation(SetOperator::Union, false, other)
    }

    /// `UNION ALL`. Appends.
    ///
    /// ```
    /// use uniquery::builder::Select;
    /// let query = Select::from("a").select("id").union_all(Select::from("b").select("id"));
    /// # let _ = query;
    /// ```
    pub fn union_all(self, other: Select) -> Self {
        self.set_operation(SetOperator::Union, true, other)
    }

    /// `INTERSECT`. Appends. MySQL 8.0.31 or later.
    ///
    /// ```
    /// use uniquery::builder::Select;
    /// let query = Select::from("a").select("id").intersect(Select::from("b").select("id"));
    /// # let _ = query;
    /// ```
    pub fn intersect(self, other: Select) -> Self {
        self.set_operation(SetOperator::Intersect, false, other)
    }

    /// `EXCEPT`. Appends. MySQL 8.0.31 or later.
    ///
    /// ```
    /// use uniquery::builder::Select;
    /// let query = Select::from("a").select("id").except(Select::from("b").select("id"));
    /// # let _ = query;
    /// ```
    pub fn except(self, other: Select) -> Self {
        self.set_operation(SetOperator::Except, false, other)
    }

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

    /// `FOR UPDATE`. Repeating it changes nothing. Not supported by SQLite.
    ///
    /// ```
    /// use uniquery::builder::Select;
    /// let query = Select::from("a").select("id").for_update();
    /// # let _ = query;
    /// ```
    pub fn for_update(self) -> Self {
        self.lock(SelectModifier::ForUpdate)
    }

    /// `FOR SHARE`. Repeating it changes nothing. Not supported by SQLite.
    ///
    /// ```
    /// use uniquery::builder::Select;
    /// let query = Select::from("a").select("id").for_share();
    /// # let _ = query;
    /// ```
    pub fn for_share(self) -> Self {
        self.lock(SelectModifier::ForShare)
    }

    /// `SKIP LOCKED`, after a lock. Not supported by SQLite.
    ///
    /// ```
    /// use uniquery::builder::Select;
    /// let query = Select::from("a").select("id").for_update().skip_locked();
    /// # let _ = query;
    /// ```
    pub fn skip_locked(self) -> Self {
        self.lock(SelectModifier::SkipLocked)
    }

    /// `NOWAIT`, after a lock. Not supported by SQLite.
    ///
    /// ```
    /// use uniquery::builder::Select;
    /// let query = Select::from("a").select("id").for_update().no_wait();
    /// # let _ = query;
    /// ```
    pub fn no_wait(self) -> Self {
        self.lock(SelectModifier::NoWait)
    }

    /// Appends raw SQL to the end of the statement. Never pass user input.
    ///
    /// ```
    /// use uniquery::builder::Select;
    /// let query = Select::from("a").select("id").modifier("FOR KEY SHARE");
    /// # let _ = query;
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

    /// `(SELECT ...) AS alias`, for a selection, `from` or a join.
    ///
    /// ```
    /// use uniquery::builder::Select;
    /// let inner = Select::from("a").select("id").as_("t");
    /// let query = Select::from(inner).select("t.id");
    /// # let _ = query;
    /// ```
    pub fn as_(self, alias: impl Into<String>) -> Expr {
        self.into_value().as_(alias)
    }

    fn subquery(self) -> Expr {
        Expr::from(OperationNode::from(ParensNode {
            node: Box::new(self.into()),
        }))
    }
}

impl IntoColumn for Select {
    fn into_column(self) -> Expr {
        self.subquery()
    }
}
impl IntoValue for Select {
    fn into_value(self) -> Expr {
        self.subquery()
    }
}
impl IntoTable for Select {
    fn into_table(self) -> Expr {
        self.subquery()
    }
}
