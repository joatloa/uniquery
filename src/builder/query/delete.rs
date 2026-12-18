use crate::node::{
    DeleteQueryNode, ExplainNode, FromNode, JoinNode, LimitNode, OperationNode, OrderByItemNode,
    OrderByNode, ReturningNode, UsingNode, WhereNode, WithNode,
};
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
    pub fn from(source: OperationNode) -> Self {
        Self::new(FromNode {
            froms: vec![source],
        })
    }
    pub fn using(mut self, tables: impl IntoIterator<Item = OperationNode>) -> Self {
        self.node.using = Some(UsingNode {
            tables: tables.into_iter().collect(),
        });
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
    pub fn to_operation_node(&self) -> &DeleteQueryNode {
        &self.node
    }
    pub fn into_operation_node(self) -> DeleteQueryNode {
        self.node
    }
}
