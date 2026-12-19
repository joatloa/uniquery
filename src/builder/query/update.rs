use crate::node::*;

#[derive(Debug, Clone, PartialEq)]
pub struct UpdateQueryBuilder {
    node: UpdateQueryNode,
}

impl UpdateQueryBuilder {
    // ---------- Construction

    /// Creates a builder from the supplied node or required input.
    ///
    /// # Example
    /// ```rust,ignore
    /// let builder = UpdateQueryBuilder::new(/* required input */);
    /// ```
    pub fn new(table: impl Into<TableNode>) -> Self {
        Self {
            node: UpdateQueryNode {
                table: Some(Box::new(table.into().into())),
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
    /// Creates a builder from an existing operation node.
    ///
    /// # Example
    /// ```rust,ignore
    /// let builder = UpdateQueryBuilder::new(/* required input */);
    /// ```
    pub fn new_node(table: impl Into<OperationNode>) -> Self {
        Self::new_from_operation_node(table.into())
    }
    fn new_from_operation_node(table: OperationNode) -> Self {
        Self {
            node: UpdateQueryNode {
                table: Some(Box::new(table)),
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
    /// Adds a table to the statement’s FROM clause.
    ///
    /// # Example
    /// ```rust,ignore
    /// let query = builder.from("users");
    /// ```
    pub fn from(mut self, source: impl Into<TableNode>) -> Self {
        self.node
            .from
            .get_or_insert_with(|| FromNode { froms: Vec::new() })
            .froms
            .push(source.into().into());
        self
    }
    /// Adds an arbitrary operation node to the FROM clause.
    ///
    /// # Example
    /// ```rust,ignore
    /// let configured = builder.from_node(/* arguments */);
    /// ```
    pub fn from_node(mut self, source: impl Into<OperationNode>) -> Self {
        self.node
            .from
            .get_or_insert_with(|| FromNode { froms: Vec::new() })
            .froms
            .push(source.into());
        self
    }

    // ---------- Joins

    /// Appends a JOIN clause.
    ///
    /// # Example
    /// ```rust,ignore
    /// let configured = builder.join(/* arguments */);
    /// ```
    pub fn join(mut self, join: impl Into<JoinNode>) -> Self {
        self.node
            .joins
            .get_or_insert_with(Vec::new)
            .push(join.into());
        self
    }

    // ---------- Conditions

    /// Sets the WHERE expression.
    ///
    /// # Example
    /// ```rust,ignore
    /// let query = builder.where_(col("age").gt(18));
    /// ```
    pub fn where_(mut self, filter: impl Into<OperationNode>) -> Self {
        self.node.filter = Some(WhereNode {
            filter: Box::new(filter.into()),
        });
        self
    }
    /// Adds a comparison with a value on the right-hand side.
    ///
    /// # Example
    /// ```rust,ignore
    /// let query = builder.where_compare(col("age"), Operator::Gt, val(18));
    /// ```
    pub fn where_compare(
        self,
        left: impl Into<ReferenceNode>,
        operator: Operator,
        right: impl Into<ValueNode>,
    ) -> Self {
        let expression = BinaryOperationNode {
            left_operand: Box::new(left.into().into()),
            operator: Box::new(OperatorNode { operator }.into()),
            right_operand: Box::new(right.into().into()),
        };
        self.where_(expression)
    }
    /// Adds a comparison between two column references.
    ///
    /// # Example
    /// ```rust,ignore
    /// let query = builder.where_ref(col("age"), Operator::Gt, col("minimum_age"));
    /// ```
    pub fn where_ref(
        self,
        left: impl Into<ReferenceNode>,
        operator: Operator,
        right: impl Into<ReferenceNode>,
    ) -> Self {
        let expression = BinaryOperationNode {
            left_operand: Box::new(left.into().into()),
            operator: Box::new(OperatorNode { operator }.into()),
            right_operand: Box::new(right.into().into()),
        };
        self.where_(expression)
    }
    /// Adds an IN predicate for the supplied values.
    ///
    /// # Example
    /// ```rust,ignore
    /// let query = builder.where_in(col("status"), ["active", "pending"]);
    /// ```
    pub fn where_in<I, V>(self, left: impl Into<ReferenceNode>, values: I) -> Self
    where
        I: IntoIterator<Item = V>,
        V: Into<ValueNode>,
    {
        let values = ValueListNode {
            values: values
                .into_iter()
                .map(|value| value.into().into())
                .collect(),
        };
        let expression = BinaryOperationNode {
            left_operand: Box::new(left.into().into()),
            operator: Box::new(
                OperatorNode {
                    operator: Operator::In,
                }
                .into(),
            ),
            right_operand: Box::new(values.into()),
        };
        self.where_(expression)
    }
    /// Adds a NOT IN predicate for the supplied values.
    ///
    /// # Example
    /// ```rust,ignore
    /// let query = builder.where_not_in(col("status"), ["active", "pending"]);
    /// ```
    pub fn where_not_in<I, V>(self, left: impl Into<ReferenceNode>, values: I) -> Self
    where
        I: IntoIterator<Item = V>,
        V: Into<ValueNode>,
    {
        let values = ValueListNode {
            values: values
                .into_iter()
                .map(|value| value.into().into())
                .collect(),
        };
        let expression = BinaryOperationNode {
            left_operand: Box::new(left.into().into()),
            operator: Box::new(
                OperatorNode {
                    operator: Operator::NotIn,
                }
                .into(),
            ),
            right_operand: Box::new(values.into()),
        };
        self.where_(expression)
    }
    /// Adds an IS NULL predicate.
    ///
    /// # Example
    /// ```rust,ignore
    /// let query = builder.where_is_null(col("deleted_at"));
    /// ```
    pub fn where_is_null(self, left: impl Into<ReferenceNode>) -> Self {
        self.where_(BinaryOperationNode {
            left_operand: Box::new(left.into().into()),
            operator: Box::new(
                OperatorNode {
                    operator: Operator::Is,
                }
                .into(),
            ),
            right_operand: Box::new(
                ValueNode {
                    value: SqlValue::Null,
                    immediate: Some(true),
                }
                .into(),
            ),
        })
    }

    // ---------- Updates

    /// Appends one column update.
    ///
    /// # Example
    /// ```rust,ignore
    /// let configured = builder.set(/* arguments */);
    /// ```
    pub fn set(mut self, update: impl Into<ColumnUpdateNode>) -> Self {
        self.node
            .updates
            .get_or_insert_with(Vec::new)
            .push(update.into());
        self
    }
    /// Sets a column to a value expression.
    ///
    /// # Example
    /// ```rust,ignore
    /// let configured = builder.set_value(/* arguments */);
    /// ```
    pub fn set_value(self, column: impl Into<ReferenceNode>, value: impl Into<ValueNode>) -> Self {
        self.set(ColumnUpdateNode {
            column: Box::new(column.into().into()),
            value: Box::new(value.into().into()),
        })
    }
    /// Appends multiple column updates.
    ///
    /// # Example
    /// ```rust,ignore
    /// let configured = builder.set_many(/* arguments */);
    /// ```
    pub fn set_many<I, U>(mut self, updates: I) -> Self
    where
        I: IntoIterator<Item = U>,
        U: Into<ColumnUpdateNode>,
    {
        self.node
            .updates
            .get_or_insert_with(Vec::new)
            .extend(updates.into_iter().map(Into::into));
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

    // ---------- Ordering and Grouping

    /// Appends one ORDER BY item.
    ///
    /// # Example
    /// ```rust,ignore
    /// let query = builder.order_by(OrderByItemBuilder::new(col("created_at")).desc());
    /// ```
    pub fn order_by(mut self, item: impl Into<OrderByItemNode>) -> Self {
        self.node
            .order_by
            .get_or_insert_with(|| OrderByNode { items: Vec::new() })
            .items
            .push(item.into());
        self
    }

    // ---------- Statement Options

    /// Sets the LIMIT value.
    ///
    /// # Example
    /// ```rust,ignore
    /// let configured = builder.limit(/* arguments */);
    /// ```
    pub fn limit(mut self, limit: impl Into<ValueNode>) -> Self {
        self.node.limit = Some(LimitNode {
            limit: Box::new(limit.into().into()),
        });
        self
    }
    /// Sets LIMIT from an arbitrary operation expression.
    ///
    /// # Example
    /// ```rust,ignore
    /// let configured = builder.limit_expr(/* arguments */);
    /// ```
    pub fn limit_expr(mut self, limit: impl Into<OperationNode>) -> Self {
        self.node.limit = Some(LimitNode {
            limit: Box::new(limit.into()),
        });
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

    // ---------- Operation Node Access

    /// Borrows the operation node currently being built.
    ///
    /// # Example
    /// ```rust,ignore
    /// let node = builder.to_operation_node();
    /// ```
    pub fn to_operation_node(&self) -> &UpdateQueryNode {
        &self.node
    }
    /// Consumes the builder and returns its operation node.
    ///
    /// # Example
    /// ```rust,ignore
    /// let node = builder.into_operation_node();
    /// ```
    pub fn into_operation_node(self) -> UpdateQueryNode {
        self.node
    }
}

impl From<UpdateQueryBuilder> for OperationNode {
    fn from(builder: UpdateQueryBuilder) -> Self {
        builder.into_operation_node().into()
    }
}
