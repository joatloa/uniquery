use crate::node::*;

#[derive(Debug, Clone, PartialEq)]
pub struct SelectQueryBuilder {
    node: SelectQueryNode,
}

impl Default for SelectQueryBuilder {
    fn default() -> Self {
        Self::new()
    }
}

impl SelectQueryBuilder {
    // ---------- Construction

    /// Creates a builder from the supplied node or required input.
    ///
    /// # Example
    /// ```rust,ignore
    /// let builder = SelectQueryBuilder::new(/* required input */);
    /// ```
    pub fn new() -> Self {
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
    /// Adds multiple operation-node sources to the FROM clause.
    ///
    /// # Example
    /// ```rust,ignore
    /// let query = builder.from_many(["users", "accounts"]);
    /// ```
    pub fn from_many<I, S>(mut self, sources: I) -> Self
    where
        I: IntoIterator<Item = S>,
        S: Into<OperationNode>,
    {
        self.node
            .from
            .get_or_insert_with(|| FromNode { froms: Vec::new() })
            .froms
            .extend(sources.into_iter().map(Into::into));
        self
    }
    /// Adds multiple tables to the FROM clause.
    ///
    /// # Example
    /// ```rust,ignore
    /// let query = builder.from_tables(["users", "accounts"]);
    /// ```
    pub fn from_tables<I, T>(mut self, sources: I) -> Self
    where
        I: IntoIterator<Item = T>,
        T: Into<TableNode>,
    {
        self.node
            .from
            .get_or_insert_with(|| FromNode { froms: Vec::new() })
            .froms
            .extend(sources.into_iter().map(|source| source.into().into()));
        self
    }

    // ---------- Selection and Modifiers

    /// Sets DISTINCT ON expressions from operation nodes.
    ///
    /// # Example
    /// ```rust,ignore
    /// let configured = builder.distinct_on_exprs(/* arguments */);
    /// ```
    pub fn distinct_on_exprs<I, E>(mut self, expressions: I) -> Self
    where
        I: IntoIterator<Item = E>,
        E: Into<OperationNode>,
    {
        self.node.distinct_on = Some(expressions.into_iter().map(Into::into).collect());
        self
    }
    /// Appends one selection to the SELECT list.
    ///
    /// # Example
    /// ```rust,ignore
    /// let query = builder.select("id");
    /// ```
    pub fn select(mut self, selection: impl Into<SelectionNode>) -> Self {
        self.node
            .selections
            .get_or_insert_with(Vec::new)
            .push(selection.into());
        self
    }
    /// Appends multiple selections to the SELECT list.
    ///
    /// # Example
    /// ```rust,ignore
    /// let query = builder.select_many(["id", "name"]);
    /// ```
    pub fn select_many<I, S>(mut self, selections: I) -> Self
    where
        I: IntoIterator<Item = S>,
        S: Into<SelectionNode>,
    {
        self.node
            .selections
            .get_or_insert_with(Vec::new)
            .extend(selections.into_iter().map(Into::into));
        self
    }
    /// Appends an unqualified `*` selection.
    ///
    /// # Example
    /// ```rust,ignore
    /// let query = builder.select_all();
    /// ```
    pub fn select_all(mut self) -> Self {
        self.node
            .selections
            .get_or_insert_with(Vec::new)
            .push(SelectionNode {
                selection: SelectionExpressionNode::SelectAll(SelectAllNode),
            });
        self
    }
    /// Appends a qualified `table.*` selection.
    ///
    /// # Example
    /// ```rust,ignore
    /// let configured = builder.select_all_from(/* arguments */);
    /// ```
    pub fn select_all_from(mut self, table: impl Into<TableNode>) -> Self {
        let reference = ReferenceNode {
            column: ReferenceColumnNode::SelectAll(SelectAllNode),
            table: Some(table.into()),
        };
        self.node
            .selections
            .get_or_insert_with(Vec::new)
            .push(SelectionNode {
                selection: SelectionExpressionNode::Reference(reference),
            });
        self
    }
    /// Marks the aggregate expression as DISTINCT.
    ///
    /// # Example
    /// ```rust,ignore
    /// let expression = builder.distinct();
    /// ```
    pub fn distinct(mut self) -> Self {
        self.node
            .front_modifiers
            .get_or_insert_with(Vec::new)
            .push(SelectModifierNode {
                modifier: Some(SelectModifier::Distinct),
                raw_modifier: None,
                of: None,
            });
        self
    }
    /// Sets the DISTINCT ON reference expressions.
    ///
    /// # Example
    /// ```rust,ignore
    /// let configured = builder.distinct_on(/* arguments */);
    /// ```
    pub fn distinct_on<I, E>(mut self, expressions: I) -> Self
    where
        I: IntoIterator<Item = E>,
        E: Into<ReferenceNode>,
    {
        self.node.distinct_on = Some(
            expressions
                .into_iter()
                .map(|value| value.into().into())
                .collect(),
        );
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
            values: values.into_iter().map(|v| v.into().into()).collect(),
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
            values: values.into_iter().map(|v| v.into().into()).collect(),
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
    /// Adds an IS NOT NULL predicate.
    ///
    /// # Example
    /// ```rust,ignore
    /// let query = builder.where_is_not_null(col("deleted_at"));
    /// ```
    pub fn where_is_not_null(self, left: impl Into<ReferenceNode>) -> Self {
        self.where_(BinaryOperationNode {
            left_operand: Box::new(left.into().into()),
            operator: Box::new(
                OperatorNode {
                    operator: Operator::IsNot,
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
    /// Adds a HAVING comparison against a value.
    ///
    /// # Example
    /// ```rust,ignore
    /// let query = builder.having_compare(col("age"), Operator::Gt, val(18));
    /// ```
    pub fn having_compare(
        mut self,
        left: impl Into<ReferenceNode>,
        operator: Operator,
        right: impl Into<ValueNode>,
    ) -> Self {
        self.node.having = Some(HavingNode {
            having: Box::new(
                BinaryOperationNode {
                    left_operand: Box::new(left.into().into()),
                    operator: Box::new(OperatorNode { operator }.into()),
                    right_operand: Box::new(right.into().into()),
                }
                .into(),
            ),
        });
        self
    }
    /// Sets the WHERE clause from an existing WhereNode.
    ///
    /// # Example
    /// ```rust,ignore
    /// let configured = builder.where_node(/* arguments */);
    /// ```
    pub fn where_node(mut self, filter: WhereNode) -> Self {
        self.node.filter = Some(filter);
        self
    }
    /// Sets the HAVING expression.
    ///
    /// # Example
    /// ```rust,ignore
    /// let configured = builder.having(/* arguments */);
    /// ```
    pub fn having(mut self, expression: impl Into<OperationNode>) -> Self {
        self.node.having = Some(HavingNode {
            having: Box::new(expression.into()),
        });
        self
    }

    // ---------- Ordering and Grouping

    /// Appends a reference to the GROUP BY clause.
    ///
    /// # Example
    /// ```rust,ignore
    /// let configured = builder.group_by(/* arguments */);
    /// ```
    pub fn group_by(mut self, expression: impl Into<ReferenceNode>) -> Self {
        self.node
            .group_by
            .get_or_insert_with(|| GroupByNode { items: Vec::new() })
            .items
            .push(GroupByItemNode {
                group_by: Box::new(expression.into().into()),
            });
        self
    }
    /// Appends an arbitrary operation expression to GROUP BY.
    ///
    /// # Example
    /// ```rust,ignore
    /// let configured = builder.group_by_expr(/* arguments */);
    /// ```
    pub fn group_by_expr(mut self, expression: impl Into<OperationNode>) -> Self {
        self.node
            .group_by
            .get_or_insert_with(|| GroupByNode { items: Vec::new() })
            .items
            .push(GroupByItemNode {
                group_by: Box::new(expression.into()),
            });
        self
    }
    /// Appends multiple operation expressions to GROUP BY.
    ///
    /// # Example
    /// ```rust,ignore
    /// let configured = builder.group_by_exprs(/* arguments */);
    /// ```
    pub fn group_by_exprs<I, E>(mut self, expressions: I) -> Self
    where
        I: IntoIterator<Item = E>,
        E: Into<OperationNode>,
    {
        self.node
            .group_by
            .get_or_insert_with(|| GroupByNode { items: Vec::new() })
            .items
            .extend(expressions.into_iter().map(|expression| GroupByItemNode {
                group_by: Box::new(expression.into()),
            }));
        self
    }
    /// Appends multiple references to GROUP BY.
    ///
    /// # Example
    /// ```rust,ignore
    /// let configured = builder.group_by_many(/* arguments */);
    /// ```
    pub fn group_by_many<I, E>(mut self, expressions: I) -> Self
    where
        I: IntoIterator<Item = E>,
        E: Into<ReferenceNode>,
    {
        self.node
            .group_by
            .get_or_insert_with(|| GroupByNode { items: Vec::new() })
            .items
            .extend(expressions.into_iter().map(|e| GroupByItemNode {
                group_by: Box::new(e.into().into()),
            }));
        self
    }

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
    /// Appends multiple ORDER BY items.
    ///
    /// # Example
    /// ```rust,ignore
    /// let query = builder.order_by_many([OrderByItemBuilder::new(col("created_at")).desc()]);
    /// ```
    pub fn order_by_many<I, O>(mut self, items: I) -> Self
    where
        I: IntoIterator<Item = O>,
        O: Into<OrderByItemNode>,
    {
        self.node
            .order_by
            .get_or_insert_with(|| OrderByNode { items: Vec::new() })
            .items
            .extend(items.into_iter().map(Into::into));
        self
    }

    // ---------- Statement Options

    /// Sets the LIMIT value.
    ///
    /// # Example
    /// ```rust,ignore
    /// let configured = builder.limit(/* arguments */);
    /// ```
    pub fn limit(mut self, expression: impl Into<ValueNode>) -> Self {
        self.node.limit = Some(LimitNode {
            limit: Box::new(expression.into().into()),
        });
        self
    }
    /// Sets LIMIT from an arbitrary operation expression.
    ///
    /// # Example
    /// ```rust,ignore
    /// let configured = builder.limit_expr(/* arguments */);
    /// ```
    pub fn limit_expr(mut self, expression: impl Into<OperationNode>) -> Self {
        self.node.limit = Some(LimitNode {
            limit: Box::new(expression.into()),
        });
        self
    }
    /// Sets the OFFSET value.
    ///
    /// # Example
    /// ```rust,ignore
    /// let configured = builder.offset(/* arguments */);
    /// ```
    pub fn offset(mut self, expression: impl Into<ValueNode>) -> Self {
        self.node.offset = Some(OffsetNode {
            offset: Box::new(expression.into().into()),
        });
        self
    }
    /// Sets OFFSET from an arbitrary operation expression.
    ///
    /// # Example
    /// ```rust,ignore
    /// let configured = builder.offset_expr(/* arguments */);
    /// ```
    pub fn offset_expr(mut self, expression: impl Into<OperationNode>) -> Self {
        self.node.offset = Some(OffsetNode {
            offset: Box::new(expression.into()),
        });
        self
    }

    // ---------- Common Table Expressions

    /// Appends a common table expression to the WITH clause.
    ///
    /// # Example
    /// ```rust,ignore
    /// let configured = builder.with_cte(/* arguments */);
    /// ```
    pub fn with_cte(mut self, expression: impl Into<CommonTableExpressionNode>) -> Self {
        self.node
            .with
            .get_or_insert_with(|| WithNode {
                expressions: Vec::new(),
                recursive: None,
            })
            .expressions
            .push(expression.into());
        self
    }
    /// Marks the WITH clause as recursive.
    ///
    /// # Example
    /// ```rust,ignore
    /// let query = builder.with_recursive();
    /// ```
    pub fn with_recursive(mut self) -> Self {
        self.node
            .with
            .get_or_insert_with(|| WithNode {
                expressions: Vec::new(),
                recursive: None,
            })
            .recursive = Some(true);
        self
    }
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

    // ---------- Configuration

    /// Appends a set operation such as UNION or INTERSECT.
    ///
    /// # Example
    /// ```rust,ignore
    /// let configured = builder.set_operation(/* arguments */);
    /// ```
    pub fn set_operation(mut self, operation: SetOperationNode) -> Self {
        self.node
            .set_operations
            .get_or_insert_with(Vec::new)
            .push(operation);
        self
    }

    // ---------- Query Modifiers

    /// Sets the FETCH clause.
    ///
    /// # Example
    /// ```rust,ignore
    /// let configured = builder.fetch(/* arguments */);
    /// ```
    pub fn fetch(mut self, fetch: FetchNode) -> Self {
        self.node.fetch = Some(fetch);
        self
    }
    /// Appends a modifier rendered before the main SELECT clauses.
    ///
    /// # Example
    /// ```rust,ignore
    /// let configured = builder.modifier_front(/* arguments */);
    /// ```
    pub fn modifier_front(mut self, modifier: SelectModifierNode) -> Self {
        self.node
            .front_modifiers
            .get_or_insert_with(Vec::new)
            .push(modifier);
        self
    }
    /// Appends a modifier rendered at the end of the statement.
    ///
    /// # Example
    /// ```rust,ignore
    /// let configured = builder.modifier_end(/* arguments */);
    /// ```
    pub fn modifier_end(mut self, modifier: SelectModifierNode) -> Self {
        self.node
            .end_modifiers
            .get_or_insert_with(Vec::new)
            .push(modifier);
        self
    }

    // ---------- Operation Node Access

    /// Borrows the operation node currently being built.
    ///
    /// # Example
    /// ```rust,ignore
    /// let node = builder.to_operation_node();
    /// ```
    pub fn to_operation_node(&self) -> &SelectQueryNode {
        &self.node
    }
    /// Consumes the builder and returns its operation node.
    ///
    /// # Example
    /// ```rust,ignore
    /// let node = builder.into_operation_node();
    /// ```
    pub fn into_operation_node(self) -> SelectQueryNode {
        self.node
    }
}

impl From<SelectQueryBuilder> for OperationNode {
    fn from(builder: SelectQueryBuilder) -> Self {
        builder.into_operation_node().into()
    }
}
