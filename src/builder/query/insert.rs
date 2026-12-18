use crate::node::{
    ColumnNode, ExplainNode, InsertQueryNode, OnConflictNode, OnDuplicateKeyNode, OperationNode,
    ReturningNode, TableNode, ValuesNode, WithNode,
};
#[derive(Debug, Clone, PartialEq)]
pub struct InsertQueryBuilder {
    node: InsertQueryNode,
}
impl InsertQueryBuilder {
    pub fn into(table: TableNode) -> Self {
        Self {
            node: InsertQueryNode {
                into: Some(table),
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
    pub fn columns(mut self, columns: impl IntoIterator<Item = ColumnNode>) -> Self {
        self.node.columns = Some(columns.into_iter().collect());
        self
    }
    pub fn values(mut self, values: ValuesNode) -> Self {
        self.node.values = Some(Box::new(values.into()));
        self.node.default_values = Some(false);
        self
    }
    pub fn values_node(mut self, values: OperationNode) -> Self {
        self.node.values = Some(Box::new(values));
        self.node.default_values = Some(false);
        self
    }
    pub fn default_values(mut self) -> Self {
        self.node.default_values = Some(true);
        self
    }
    pub fn returning(mut self, returning: ReturningNode) -> Self {
        self.node.returning = Some(returning);
        self
    }
    pub fn on_conflict(mut self, conflict: OnConflictNode) -> Self {
        self.node.on_conflict = Some(conflict);
        self
    }
    pub fn on_duplicate_key(mut self, duplicate: OnDuplicateKeyNode) -> Self {
        self.node.on_duplicate_key = Some(duplicate);
        self
    }
    pub fn with(mut self, with: WithNode) -> Self {
        self.node.with = Some(with);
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
    pub fn to_operation_node(&self) -> &InsertQueryNode {
        &self.node
    }
    pub fn into_operation_node(self) -> InsertQueryNode {
        self.node
    }
}
