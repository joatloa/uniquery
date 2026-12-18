use crate::node::{
    ColumnNode, ColumnUpdateNode, IdentifierNode, OnConflictNode, OperationNode, WhereNode,
};

#[derive(Debug, Clone, PartialEq)]
pub struct OnConflictBuilder {
    node: OnConflictNode,
}
impl Default for OnConflictBuilder {
    fn default() -> Self {
        Self::new()
    }
}
impl OnConflictBuilder {
    pub fn new() -> Self {
        Self {
            node: OnConflictNode {
                columns: None,
                constraint: None,
                index_expression: None,
                index_where: None,
                updates: None,
                update_where: None,
                do_nothing: None,
            },
        }
    }
    pub fn columns(mut self, columns: impl IntoIterator<Item = ColumnNode>) -> Self {
        self.node.columns = Some(columns.into_iter().collect());
        self
    }
    pub fn constraint(mut self, name: impl Into<String>) -> Self {
        self.node.constraint = Some(IdentifierNode { name: name.into() });
        self
    }
    pub fn index_expression(mut self, expression: OperationNode) -> Self {
        self.node.index_expression = Some(Box::new(expression));
        self
    }
    pub fn index_where(mut self, filter: OperationNode) -> Self {
        self.node.index_where = Some(WhereNode {
            filter: Box::new(filter),
        });
        self
    }
    pub fn do_nothing(mut self) -> Self {
        self.node.do_nothing = Some(true);
        self
    }
    pub fn do_update(mut self, updates: impl IntoIterator<Item = ColumnUpdateNode>) -> Self {
        self.node.do_nothing = Some(false);
        self.node.updates = Some(updates.into_iter().collect());
        self
    }
    pub fn update_where(mut self, filter: OperationNode) -> Self {
        self.node.update_where = Some(WhereNode {
            filter: Box::new(filter),
        });
        self
    }
    pub fn to_operation_node(&self) -> &OnConflictNode {
        &self.node
    }
    pub fn into_operation_node(self) -> OnConflictNode {
        self.node
    }
}
