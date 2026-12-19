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
    pub fn from(mut self, source: impl Into<TableNode>) -> Self {
        self.node
            .from
            .get_or_insert_with(|| FromNode { froms: Vec::new() })
            .froms
            .push(source.into().into());
        self
    }
    /// Adds a subquery or another already-constructed FROM operation node.
    pub fn from_node(mut self, source: impl Into<OperationNode>) -> Self {
        self.node
            .from
            .get_or_insert_with(|| FromNode { froms: Vec::new() })
            .froms
            .push(source.into());
        self
    }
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
    pub fn distinct_on_exprs<I, E>(mut self, expressions: I) -> Self
    where
        I: IntoIterator<Item = E>,
        E: Into<OperationNode>,
    {
        self.node.distinct_on = Some(expressions.into_iter().map(Into::into).collect());
        self
    }
    pub fn select(mut self, selection: impl Into<SelectionNode>) -> Self {
        self.node
            .selections
            .get_or_insert_with(Vec::new)
            .push(selection.into());
        self
    }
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
    pub fn select_all(mut self) -> Self {
        self.node
            .selections
            .get_or_insert_with(Vec::new)
            .push(SelectionNode {
                selection: SelectionExpressionNode::SelectAll(SelectAllNode),
            });
        self
    }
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
    /// Adds a comparison where the right-hand side is treated as a SQL value.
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

    /// Adds a comparison where both operands are column references.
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
    pub fn where_node(mut self, filter: WhereNode) -> Self {
        self.node.filter = Some(filter);
        self
    }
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
    pub fn having(mut self, expression: impl Into<OperationNode>) -> Self {
        self.node.having = Some(HavingNode {
            having: Box::new(expression.into()),
        });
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
    pub fn limit(mut self, expression: impl Into<ValueNode>) -> Self {
        self.node.limit = Some(LimitNode {
            limit: Box::new(expression.into().into()),
        });
        self
    }
    pub fn limit_expr(mut self, expression: impl Into<OperationNode>) -> Self {
        self.node.limit = Some(LimitNode {
            limit: Box::new(expression.into()),
        });
        self
    }
    pub fn offset(mut self, expression: impl Into<ValueNode>) -> Self {
        self.node.offset = Some(OffsetNode {
            offset: Box::new(expression.into().into()),
        });
        self
    }
    pub fn offset_expr(mut self, expression: impl Into<OperationNode>) -> Self {
        self.node.offset = Some(OffsetNode {
            offset: Box::new(expression.into()),
        });
        self
    }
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
    pub fn with(mut self, with: impl Into<WithNode>) -> Self {
        self.node.with = Some(with.into());
        self
    }
    pub fn set_operation(mut self, operation: SetOperationNode) -> Self {
        self.node
            .set_operations
            .get_or_insert_with(Vec::new)
            .push(operation);
        self
    }
    pub fn fetch(mut self, fetch: FetchNode) -> Self {
        self.node.fetch = Some(fetch);
        self
    }
    pub fn modifier_front(mut self, modifier: SelectModifierNode) -> Self {
        self.node
            .front_modifiers
            .get_or_insert_with(Vec::new)
            .push(modifier);
        self
    }
    pub fn modifier_end(mut self, modifier: SelectModifierNode) -> Self {
        self.node
            .end_modifiers
            .get_or_insert_with(Vec::new)
            .push(modifier);
        self
    }
    pub fn to_operation_node(&self) -> &SelectQueryNode {
        &self.node
    }
    pub fn into_operation_node(self) -> SelectQueryNode {
        self.node
    }
}

impl From<SelectQueryBuilder> for OperationNode {
    fn from(builder: SelectQueryBuilder) -> Self {
        builder.into_operation_node().into()
    }
}
