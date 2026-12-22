use crate::node::*;

#[derive(Debug, Clone, PartialEq)]
pub struct InsertQueryBuilder {
    node: InsertQueryNode,
}

impl InsertQueryBuilder {
    // ---------- Construction

    /// Starts an INSERT statement for the supplied target table.
    ///
    /// # Example
    /// ```rust,ignore
    /// let builder = InsertQueryBuilder::into("users");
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

    // ---------- Columns

    /// Sets the target columns for the INSERT statement.
    ///
    /// # Example
    /// ```rust,ignore
    /// let builder = builder.columns(["name", "age"]);
    /// ```
    pub fn columns<I, C>(mut self, columns: I) -> Self
    where
        I: IntoIterator<Item = C>,
        C: Into<ColumnNode>,
    {
        self.node.columns = Some(columns.into_iter().map(Into::into).collect());
        self
    }

    // ---------- Values

    /// Sets the VALUES node used by the INSERT statement.
    ///
    /// # Example
    /// ```rust,ignore
    /// let configured = builder.values(/* arguments */);
    /// ```
    pub fn values(mut self, values: ValuesNode) -> Self {
        self.node.values = Some(Box::new(values.into()));
        self.node.default_values = Some(false);
        self
    }

    /// Appends one row of values to the INSERT statement.
    ///
    /// # Example
    /// ```rust,ignore
    /// let query = builder.values_row(["Ada", 32]);
    /// ```
    pub fn values_row<I, V>(mut self, values: I) -> Self
    where
        I: IntoIterator<Item = V>,
        V: Into<ValueNode>,
    {
        let row = ValuesItemNode::ValueList(ValueListNode {
            values: values
                .into_iter()
                .map(|value| value.into().into())
                .collect(),
        });

        self.values_node_mut().values.push(row);
        self.node.default_values = Some(false);

        self
    }

    /// Appends one row of arbitrary expressions, such as casts, to the INSERT
    /// statement. Plain values can be mixed in with `val(..).into()`.
    ///
    /// # Example
    /// ```rust
    /// use uniquery::{
    ///     builder::InsertQueryBuilder,
    ///     node::{ColumnDataType, OperationNode, expression::cast, value::val},
    /// };
    ///
    /// let row: [OperationNode; 2] = [
    ///     val("Ada").into(),
    ///     cast(val("2026-01-02 03:04:05"), ColumnDataType::Timestamp).into(),
    /// ];
    /// let query = InsertQueryBuilder::into("users")
    ///     .columns(["name", "created_at"])
    ///     .values_row_expressions(row);
    /// ```
    pub fn values_row_expressions<I, V>(mut self, values: I) -> Self
    where
        I: IntoIterator<Item = V>,
        V: Into<OperationNode>,
    {
        let row = ValuesItemNode::ValueList(ValueListNode {
            values: values.into_iter().map(Into::into).collect(),
        });

        self.values_node_mut().values.push(row);
        self.node.default_values = Some(false);

        self
    }

    /// Appends multiple rows of values to the INSERT statement.
    ///
    /// # Example
    /// ```rust,ignore
    /// let query = builder.values_rows([["Ada", 32], ["Lin", 28]]);
    /// ```
    pub fn values_rows<I, R, V>(mut self, rows: I) -> Self
    where
        I: IntoIterator<Item = R>,
        R: IntoIterator<Item = V>,
        V: Into<ValueNode>,
    {
        self.values_node_mut()
            .values
            .extend(rows.into_iter().map(|row| {
                ValuesItemNode::ValueList(ValueListNode {
                    values: row.into_iter().map(|value| value.into().into()).collect(),
                })
            }));

        self.node.default_values = Some(false);

        self
    }

    /// Sets the VALUES expression from an existing operation node.
    ///
    /// # Example
    /// ```rust,ignore
    /// let configured = builder.values_node(/* arguments */);
    /// ```
    pub fn values_node(mut self, values: impl Into<OperationNode>) -> Self {
        self.node.values = Some(Box::new(values.into()));
        self.node.default_values = Some(false);
        self
    }

    /// Configures the INSERT statement to use DEFAULT VALUES.
    ///
    /// # Example
    /// ```rust,ignore
    /// let query = builder.default_values();
    /// ```
    pub fn default_values(mut self) -> Self {
        self.node.default_values = Some(true);
        self
    }

    // ---------- Returning

    /// Sets the RETURNING clause.
    ///
    /// # Example
    /// ```rust,ignore
    /// let configured = builder.returning(/* arguments */);
    /// ```
    pub fn returning(mut self, returning: ReturningNode) -> Self {
        self.node.returning = Some(returning);
        self
    }

    /// Sets RETURNING from multiple selections.
    ///
    /// # Example
    /// ```rust,ignore
    /// let query = builder.returning_many(["id", "name"]);
    /// ```
    pub fn returning_many<I, S>(mut self, selections: I) -> Self
    where
        I: IntoIterator<Item = S>,
        S: Into<SelectionNode>,
    {
        self.node.returning = Some(ReturningNode {
            selections: selections.into_iter().map(Into::into).collect(),
        });
        self
    }

    // ---------- Conflict Handling

    /// Sets the ON CONFLICT clause.
    ///
    /// # Example
    /// ```rust,ignore
    /// let configured = builder.on_conflict(/* arguments */);
    /// ```
    pub fn on_conflict(mut self, conflict: impl Into<OnConflictNode>) -> Self {
        self.node.on_conflict = Some(conflict.into());
        self
    }

    /// Sets the ON DUPLICATE KEY clause.
    ///
    /// # Example
    /// ```rust,ignore
    /// let configured = builder.on_duplicate_key(/* arguments */);
    /// ```
    pub fn on_duplicate_key(mut self, duplicate: OnDuplicateKeyNode) -> Self {
        self.node.on_duplicate_key = Some(duplicate);
        self
    }

    // ---------- Common Table Expressions

    /// Sets the WITH clause from an existing WithNode.
    ///
    /// # Example
    /// ```rust,ignore
    /// let configured = builder.with(/* arguments */);
    /// ```
    pub fn with(mut self, with: impl Into<WithNode>) -> Self {
        self.node.with = Some(with.into());
        self
    }

    // ---------- Statement Options

    /// Enables the REPLACE insert modifier.
    ///
    /// # Example
    /// ```rust,ignore
    /// let query = builder.replace();
    /// ```
    pub fn replace(mut self) -> Self {
        self.node.replace = Some(true);
        self
    }

    /// Sets the EXPLAIN options for the statement.
    ///
    /// # Example
    /// ```rust,ignore
    /// let configured = builder.explain(/* arguments */);
    /// ```
    pub fn explain(mut self, explain: ExplainNode) -> Self {
        self.node.explain = Some(explain);
        self
    }

    // ---------- Node Access

    /// Borrows the operation node currently being built.
    ///
    /// # Example
    /// ```rust,ignore
    /// let node = builder.inner();
    /// ```
    pub fn inner(&self) -> &InsertQueryNode {
        &self.node
    }

    /// Consumes the builder and returns its operation node.
    ///
    /// # Example
    /// ```rust,ignore
    /// let node = builder.into_inner();
    /// ```
    pub fn into_inner(self) -> InsertQueryNode {
        self.node
    }

    // ---------- Internal Helpers

    fn values_node_mut(&mut self) -> &mut ValuesNode {
        let values = self
            .node
            .values
            .get_or_insert_with(|| Box::new(ValuesNode { values: Vec::new() }.into()));

        match values.as_mut() {
            OperationNode::ValuesNode(values) => values,
            _ => unreachable!("insert query values must contain a ValuesNode"),
        }
    }
}

// ---------- Conversions

impl From<InsertQueryBuilder> for OperationNode {
    fn from(builder: InsertQueryBuilder) -> Self {
        builder.into_inner().into()
    }
}
