use std::marker::PhantomData;

use super::cte::{Cte, IntoCteName, empty_with, push_cte};
use crate::{
    builder::{
        convert::*,
        expr::{Expr, and_into, table},
    },
    compiler::{CompileError, CompiledQuery, SqlCompiler},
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
end_modifier!(Merge);

impl Merge {
    /// Starts a `MERGE INTO` a table.
    ///
    /// ```
    /// use uniquery::builder::Merge;
    /// let query = Merge::into("a");
    /// # let _ = query;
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

    /// `USING source ON condition`. Replaces an earlier source.
    ///
    /// ```
    /// use uniquery::builder::{Merge, expr::col};
    /// let query = Merge::into("a").using("b", col("a.id").eq(col("b.id")));
    /// # let _ = query;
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

    /// `WHEN MATCHED`: update, delete or do nothing.
    pub fn when_matched(self) -> MergeWhen<Matched> {
        self.when(false, false)
    }

    /// `WHEN NOT MATCHED`: insert or do nothing.
    ///
    /// ```compile_fail
    /// use uniquery::builder::*;
    /// Merge::into("a").when_not_matched().then_delete();
    /// ```
    pub fn when_not_matched(self) -> MergeWhen<NotMatched> {
        self.when(true, false)
    }

    /// `WHEN NOT MATCHED BY SOURCE`: update, delete or do nothing
    /// (PostgreSQL 17, SQL Server).
    pub fn when_not_matched_by_source(self) -> MergeWhen<Matched> {
        self.when(true, true)
    }
}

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
/// Marker: the branch has an existing target row.
#[derive(Debug, Clone, PartialEq)]
pub enum Matched {}

/// Marker: the branch has no target row yet.
#[derive(Debug, Clone, PartialEq)]
pub enum NotMatched {}

#[derive(Debug, Clone, PartialEq)]
#[must_use = "finish with a then_* method"]
pub struct MergeWhen<K> {
    merge: Merge,
    condition: OperationNode,
    kind: PhantomData<K>,
}

impl<K> MergeWhen<K> {
    /// Adds a condition to this branch.
    ///
    /// ```
    /// use uniquery::builder::{expr::col, *};
    /// let query = Merge::into("a").when_matched().and(col("id").gt(1)).then_delete();
    /// # let _ = (query, col("id"));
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

    /// `THEN DO NOTHING`.
    ///
    /// ```
    /// use uniquery::builder::{expr::col, *};
    /// let query = Merge::into("a").when_matched().then_do_nothing();
    /// # let _ = (query, col("id"));
    /// ```
    pub fn then_do_nothing(self) -> Merge {
        self.finish(Action::default().end("DO NOTHING"))
    }
}

impl MergeWhen<Matched> {
    /// `THEN UPDATE SET ...`.
    ///
    /// ```
    /// use uniquery::builder::{expr::col, *};
    /// let query = Merge::into("a").when_matched().then_update(|u| u.set("x", 1));
    /// # let _ = (query, col("id"));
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

    /// `THEN DELETE`. Only valid after `when_matched`.
    ///
    /// ```
    /// use uniquery::builder::Merge;
    /// let query = Merge::into("a").when_matched().then_delete();
    /// # let _ = query;
    /// ```
    pub fn then_delete(self) -> Merge {
        self.finish(Action::default().end("DELETE"))
    }
}

impl MergeWhen<NotMatched> {
    /// `THEN INSERT (...) VALUES (...)`.
    ///
    /// ```
    /// use uniquery::builder::{expr::col, *};
    /// let query = Merge::into("a").when_not_matched().then_insert("id", col("s.id"));
    /// # let _ = (query, col("id"));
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
    pub fn set(mut self, column: impl IntoExpr, value: impl IntoValue) -> Self {
        self.updates.push(ColumnUpdateNode {
            column: Box::new(column.into_expr().into()),
            value: Box::new(value.into_value().into()),
        });
        self
    }
}
