use crate::node::*;
#[derive(Debug, Clone, PartialEq)]
pub struct DeleteQueryBuilder {
    node: DeleteQueryNode,
}
impl DeleteQueryBuilder {
    pub fn new(from: FromNode) -> Self {
        Self {
            node: DeleteQueryNode {
                from,
                using: None,
                joins: None,
                filter: None,
                returning: None,
                with: None,
                order_by: None,
                limit: None,
                explain: None,
                end_modifiers: None,
                top: None,
                output: None,
            },
        }
    }
    pub fn from(source: impl Into<TableNode>) -> Self {
        Self::new(FromNode {
            froms: vec![source.into().into()],
        })
    }
    pub fn from_node(source: impl Into<OperationNode>) -> Self {
        Self::new(FromNode {
            froms: vec![source.into()],
        })
    }
    pub fn using<I, T>(mut self, tables: I) -> Self
    where
        I: IntoIterator<Item = T>,
        T: Into<TableNode>,
    {
        self.node.using = Some(UsingNode {
            tables: tables
                .into_iter()
                .map(|table| table.into().into())
                .collect(),
        });
        self
    }
    pub fn using_nodes(mut self, tables: impl IntoIterator<Item = OperationNode>) -> Self {
        self.node.using = Some(UsingNode {
            tables: tables.into_iter().collect(),
        });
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
    pub fn to_operation_node(&self) -> &DeleteQueryNode {
        &self.node
    }
    pub fn into_operation_node(self) -> DeleteQueryNode {
        self.node
    }
}

impl From<DeleteQueryBuilder> for OperationNode {
    fn from(builder: DeleteQueryBuilder) -> Self {
        builder.into_operation_node().into()
    }
}
