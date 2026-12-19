use crate::node::*;
#[derive(Debug, Clone, PartialEq)]
pub struct UpdateQueryBuilder {
    node: UpdateQueryNode,
}
impl UpdateQueryBuilder {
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
    pub fn from(mut self, source: impl Into<TableNode>) -> Self {
        self.node
            .from
            .get_or_insert_with(|| FromNode { froms: Vec::new() })
            .froms
            .push(source.into().into());
        self
    }
    pub fn from_node(mut self, source: impl Into<OperationNode>) -> Self {
        self.node
            .from
            .get_or_insert_with(|| FromNode { froms: Vec::new() })
            .froms
            .push(source.into());
        self
    }
    pub fn join(mut self, join: impl Into<JoinNode>) -> Self {
        self.node
            .joins
            .get_or_insert_with(Vec::new)
            .push(join.into());
        self
    }
    pub fn where_(mut self, filter: impl Into<OperationNode>) -> Self {
        self.node.filter = Some(WhereNode {
            filter: Box::new(filter.into()),
        });
        self
    }
    pub fn set(mut self, update: impl Into<ColumnUpdateNode>) -> Self {
        self.node
            .updates
            .get_or_insert_with(Vec::new)
            .push(update.into());
        self
    }
    /// Sets a column to a parameterized value.
    pub fn set_value(self, column: impl Into<ReferenceNode>, value: impl Into<ValueNode>) -> Self {
        self.set(ColumnUpdateNode {
            column: Box::new(column.into().into()),
            value: Box::new(value.into().into()),
        })
    }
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
    pub fn returning(mut self, returning: ReturningNode) -> Self {
        self.node.returning = Some(returning);
        self
    }
    pub fn with(mut self, with: impl Into<WithNode>) -> Self {
        self.node.with = Some(with.into());
        self
    }
    pub fn order_by(mut self, item: impl Into<OrderByItemNode>) -> Self {
        self.node
            .order_by
            .get_or_insert_with(|| OrderByNode { items: Vec::new() })
            .items
            .push(item.into());
        self
    }
    pub fn limit(mut self, limit: impl Into<ValueNode>) -> Self {
        self.node.limit = Some(LimitNode {
            limit: Box::new(limit.into().into()),
        });
        self
    }
    pub fn limit_expr(mut self, limit: impl Into<OperationNode>) -> Self {
        self.node.limit = Some(LimitNode {
            limit: Box::new(limit.into()),
        });
        self
    }
    pub fn explain(mut self, explain: ExplainNode) -> Self {
        self.node.explain = Some(explain);
        self
    }
    /// Adds a comparison with a parameterized right-hand-side value.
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
    pub fn to_operation_node(&self) -> &UpdateQueryNode {
        &self.node
    }
    pub fn into_operation_node(self) -> UpdateQueryNode {
        self.node
    }
}

impl From<UpdateQueryBuilder> for OperationNode {
    fn from(builder: UpdateQueryBuilder) -> Self {
        builder.into_operation_node().into()
    }
}
