use crate::node::{
    ColumnUpdateNode, ExplainNode, FromNode, JoinNode, LimitNode, OperationNode, OrderByItemNode,
    OrderByNode, ReturningNode, UpdateQueryNode, WhereNode, WithNode,
};
#[derive(Debug, Clone, PartialEq)]
pub struct UpdateQueryBuilder {
    node: UpdateQueryNode,
}
impl UpdateQueryBuilder {
    pub fn new(table: OperationNode) -> Self {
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
    pub fn from(mut self, source: OperationNode) -> Self {
        self.node
            .from
            .get_or_insert_with(|| FromNode { froms: Vec::new() })
            .froms
            .push(source);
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
    pub fn set(mut self, update: ColumnUpdateNode) -> Self {
        self.node.updates.get_or_insert_with(Vec::new).push(update);
        self
    }
    pub fn set_many(mut self, updates: impl IntoIterator<Item = ColumnUpdateNode>) -> Self {
        self.node
            .updates
            .get_or_insert_with(Vec::new)
            .extend(updates);
        self
    }
    pub fn returning(mut self, returning: ReturningNode) -> Self {
        self.node.returning = Some(returning);
        self
    }
    pub fn with(mut self, with: WithNode) -> Self {
        self.node.with = Some(with);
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
    pub fn limit(mut self, limit: OperationNode) -> Self {
        self.node.limit = Some(LimitNode {
            limit: Box::new(limit),
        });
        self
    }
    pub fn explain(mut self, explain: ExplainNode) -> Self {
        self.node.explain = Some(explain);
        self
    }
    pub fn to_operation_node(&self) -> &UpdateQueryNode {
        &self.node
    }
    pub fn into_operation_node(self) -> UpdateQueryNode {
        self.node
    }
}
