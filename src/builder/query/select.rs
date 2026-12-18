use crate::node::{
    FetchNode, FromNode, GroupByItemNode, GroupByNode, HavingNode, JoinNode, LimitNode, OffsetNode,
    OperationNode, OrderByItemNode, OrderByNode, SelectModifierNode, SelectQueryNode,
    SelectionNode, SetOperationNode, WhereNode, WithNode,
};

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
    pub fn from(mut self, source: OperationNode) -> Self {
        self.node
            .from
            .get_or_insert_with(|| FromNode { froms: Vec::new() })
            .froms
            .push(source);
        self
    }
    pub fn from_many(mut self, sources: impl IntoIterator<Item = OperationNode>) -> Self {
        self.node
            .from
            .get_or_insert_with(|| FromNode { froms: Vec::new() })
            .froms
            .extend(sources);
        self
    }
    pub fn select(mut self, selection: SelectionNode) -> Self {
        self.node
            .selections
            .get_or_insert_with(Vec::new)
            .push(selection);
        self
    }
    pub fn select_many(mut self, selections: impl IntoIterator<Item = SelectionNode>) -> Self {
        self.node
            .selections
            .get_or_insert_with(Vec::new)
            .extend(selections);
        self
    }
    pub fn select_all(mut self) -> Self {
        self.node
            .selections
            .get_or_insert_with(Vec::new)
            .push(SelectionNode {
                selection: crate::node::SelectionExpressionNode::SelectAll(
                    crate::node::SelectAllNode,
                ),
            });
        self
    }
    pub fn distinct(mut self) -> Self {
        self.node
            .front_modifiers
            .get_or_insert_with(Vec::new)
            .push(SelectModifierNode {
                modifier: Some(crate::node::SelectModifier::Distinct),
                raw_modifier: None,
                of: None,
            });
        self
    }
    pub fn distinct_on(mut self, expressions: impl IntoIterator<Item = OperationNode>) -> Self {
        self.node.distinct_on = Some(expressions.into_iter().collect());
        self
    }
    pub fn join(mut self, join: JoinNode) -> Self {
        self.node.joins.get_or_insert_with(Vec::new).push(join);
        self
    }
    pub fn where_(mut self, filter: OperationNode) -> Self {
        self.node.filter = Some(WhereNode {
            filter: Box::new(filter),
        });
        self
    }
    pub fn where_node(mut self, filter: WhereNode) -> Self {
        self.node.filter = Some(filter);
        self
    }
    pub fn group_by(mut self, expression: OperationNode) -> Self {
        self.node
            .group_by
            .get_or_insert_with(|| GroupByNode { items: Vec::new() })
            .items
            .push(GroupByItemNode {
                group_by: Box::new(expression),
            });
        self
    }
    pub fn group_by_many(mut self, expressions: impl IntoIterator<Item = OperationNode>) -> Self {
        self.node
            .group_by
            .get_or_insert_with(|| GroupByNode { items: Vec::new() })
            .items
            .extend(expressions.into_iter().map(|e| GroupByItemNode {
                group_by: Box::new(e),
            }));
        self
    }
    pub fn having(mut self, expression: OperationNode) -> Self {
        self.node.having = Some(HavingNode {
            having: Box::new(expression),
        });
        self
    }
    pub fn order_by(mut self, item: OrderByItemNode) -> Self {
        self.node
            .order_by
            .get_or_insert_with(|| OrderByNode { items: Vec::new() })
            .items
            .push(item);
        self
    }
    pub fn order_by_many(mut self, items: impl IntoIterator<Item = OrderByItemNode>) -> Self {
        self.node
            .order_by
            .get_or_insert_with(|| OrderByNode { items: Vec::new() })
            .items
            .extend(items);
        self
    }
    pub fn limit(mut self, expression: OperationNode) -> Self {
        self.node.limit = Some(LimitNode {
            limit: Box::new(expression),
        });
        self
    }
    pub fn offset(mut self, expression: OperationNode) -> Self {
        self.node.offset = Some(OffsetNode {
            offset: Box::new(expression),
        });
        self
    }
    pub fn with(mut self, with: WithNode) -> Self {
        self.node.with = Some(with);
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
