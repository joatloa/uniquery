use crate::node::*;

#[derive(Debug, Clone, PartialEq)]
pub struct InsertQueryBuilder {
    node: InsertQueryNode,
}

impl InsertQueryBuilder {
    // ---------- Construction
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
    pub fn columns<I, C>(mut self, columns: I) -> Self
    where
        I: IntoIterator<Item = C>,
        C: Into<ColumnNode>,
    {
        self.node.columns = Some(columns.into_iter().map(Into::into).collect());
        self
    }

    // ---------- Values
    pub fn values(mut self, values: ValuesNode) -> Self {
        self.node.values = Some(Box::new(values.into()));
        self.node.default_values = Some(false);
        self
    }

    /// Inserts one row from any iterator of values convertible to `ValueNode`.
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

    /// Inserts multiple rows. Each inner iterator represents one row.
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

    pub fn values_node(mut self, values: impl Into<OperationNode>) -> Self {
        self.node.values = Some(Box::new(values.into()));
        self.node.default_values = Some(false);
        self
    }

    pub fn default_values(mut self) -> Self {
        self.node.default_values = Some(true);
        self
    }

    // ---------- Returning
    pub fn returning(mut self, returning: ReturningNode) -> Self {
        self.node.returning = Some(returning);
        self
    }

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
    pub fn on_conflict(mut self, conflict: impl Into<OnConflictNode>) -> Self {
        self.node.on_conflict = Some(conflict.into());
        self
    }

    pub fn on_duplicate_key(mut self, duplicate: OnDuplicateKeyNode) -> Self {
        self.node.on_duplicate_key = Some(duplicate);
        self
    }

    // ---------- Modifiers
    pub fn with(mut self, with: impl Into<WithNode>) -> Self {
        self.node.with = Some(with.into());
        self
    }

    pub fn replace(mut self) -> Self {
        self.node.replace = Some(true);
        self
    }

    pub fn explain(mut self, explain: ExplainNode) -> Self {
        self.node.explain = Some(explain);
        self
    }

    // ---------- Operation Node
    pub fn to_operation_node(&self) -> &InsertQueryNode {
        &self.node
    }

    pub fn into_operation_node(self) -> InsertQueryNode {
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

// -------------------- Conversions --------------------

impl From<InsertQueryBuilder> for OperationNode {
    fn from(builder: InsertQueryBuilder) -> Self {
        builder.into_operation_node().into()
    }
}
