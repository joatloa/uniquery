use super::cte::{Cte, IntoCteName, empty_with, push_cte};
use crate::{
    builder::{
        convert::*,
        expr::{Expr, and_into},
    },
    node::*,
};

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

statement!(Merge, MergeQueryNode, "Merge::into(\"a\")");
returning!(Merge, "Merge::into(\"a\")");

impl Merge {
    /// Starts a `MERGE INTO` a table.
    ///
    /// ```
    /// use uniquery::builder::Merge;
    /// let query = Merge::into("a");
    /// # let _ = query;
    /// ```
    pub fn into(target: impl IntoTable) -> Self {
        let target = match target.into_table().0 {
            OperationNode::TableNode(table) => MergeTargetNode::Table(table),
            OperationNode::AliasNode(alias) => MergeTargetNode::Alias(alias),
            _ => unreachable!("IntoTable must produce a table or aliased table"),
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

    /// `USING source ON condition`. Replaces an earlier source.
    ///
    /// ```
    /// use uniquery::builder::{Merge, expr::col};
    /// let query = Merge::into("a").using("b", col("a.id").eq(col("b.id")));
    /// # let _ = query;
    /// ```
    pub fn using(mut self, source: impl IntoTable, on: Expr) -> Self {
        self.node.using = Some(JoinNode {
            join_type: JoinType::Using,
            table: Box::new(source.into_table().into()),
            on: Some(OnNode {
                on: Box::new(on.into()),
            }),
        });
        self
    }

    fn when(self, not: bool) -> MergeWhen {
        let matched = MatchedNode {
            not,
            by_source: false,
        };
        MergeWhen {
            merge: self,
            condition: matched.into(),
            not_matched: not,
        }
    }

    /// Starts a `WHEN MATCHED` branch. Branches append.
    ///
    /// ```
    /// use uniquery::builder::Merge;
    /// let query = Merge::into("a").when_matched().then_delete();
    /// # let _ = query;
    /// ```
    pub fn when_matched(self) -> MergeWhen {
        self.when(false)
    }

    /// Starts a `WHEN NOT MATCHED` branch. Branches append.
    ///
    /// ```
    /// use uniquery::builder::Merge;
    /// let query = Merge::into("a").when_not_matched().then_do_nothing();
    /// # let _ = query;
    /// ```
    pub fn when_not_matched(self) -> MergeWhen {
        self.when(true)
    }
}

/// SQL text interleaved with the nodes that follow each piece of it.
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

/// A `WHEN` branch waiting for its action.
#[derive(Debug, Clone, PartialEq)]
#[must_use = "finish with a then_* method"]
pub struct MergeWhen {
    merge: Merge,
    condition: OperationNode,
    not_matched: bool,
}

impl MergeWhen {
    /// Narrows the branch. Repeated calls join with `AND`.
    ///
    /// ```
    /// use uniquery::builder::{Merge, expr::col};
    /// let query = Merge::into("a").when_matched().and(col("b.gone").eq(true)).then_delete();
    /// # let _ = query;
    /// ```
    pub fn and(mut self, condition: Expr) -> Self {
        self.condition = and_into(Some(self.condition), condition);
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

    /// `THEN UPDATE SET ...`. Only valid after `when_matched`.
    ///
    /// ```
    /// use uniquery::builder::Merge;
    /// let query = Merge::into("a").when_matched().then_update(|u| u.set("x", 1));
    /// # let _ = query;
    /// ```
    pub fn then_update(self, build: impl FnOnce(MergeUpdate) -> MergeUpdate) -> Merge {
        debug_assert!(!self.not_matched, "UPDATE needs when_matched");
        let update = build(MergeUpdate {
            updates: Vec::new(),
        });
        let mut action = Action::default();
        let mut separator = "UPDATE SET ";
        for update in update.updates {
            action.push(separator, update);
            separator = ", ";
        }
        self.finish(action.end(""))
    }

    /// `THEN DELETE`. Only valid after `when_matched`.
    ///
    /// ```
    /// use uniquery::builder::Merge;
    /// let query = Merge::into("a").when_matched().then_delete();
    /// # let _ = query;
    /// ```
    pub fn then_delete(self) -> Merge {
        debug_assert!(!self.not_matched, "DELETE needs when_matched");
        self.finish(Action::default().end("DELETE"))
    }

    /// `THEN INSERT (columns) VALUES (values)`. Only valid after
    /// `when_not_matched`.
    ///
    /// ```
    /// use uniquery::builder::{Merge, expr::col};
    /// let query = Merge::into("a").when_not_matched().then_insert("id", col("b.id"));
    /// # let _ = query;
    /// ```
    pub fn then_insert(self, columns: impl IntoColumns, values: impl IntoValues) -> Merge {
        debug_assert!(self.not_matched, "INSERT needs when_not_matched");
        let mut action = Action::default();
        let mut separator = "INSERT (";
        for column in columns.into_columns() {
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

    /// `THEN DO NOTHING`.
    ///
    /// ```
    /// use uniquery::builder::Merge;
    /// let query = Merge::into("a").when_matched().then_do_nothing();
    /// # let _ = query;
    /// ```
    pub fn then_do_nothing(self) -> Merge {
        self.finish(Action::default().end("DO NOTHING"))
    }
}

/// The `UPDATE` action of a merge branch.
#[derive(Debug, Clone, PartialEq)]
pub struct MergeUpdate {
    updates: Vec<ColumnUpdateNode>,
}

impl MergeUpdate {
    /// `column = value`. Appends.
    ///
    /// ```
    /// use uniquery::builder::Merge;
    /// let query = Merge::into("a").when_matched().then_update(|u| u.set("x", 1).set("y", 2));
    /// # let _ = query;
    /// ```
    pub fn set(mut self, column: impl IntoColumn, value: impl IntoValue) -> Self {
        self.updates.push(ColumnUpdateNode {
            column: Box::new(column.into_column().into()),
            value: Box::new(value.into_value().into()),
        });
        self
    }
}
