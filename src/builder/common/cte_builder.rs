use crate::node::{
    ColumnNode, CommonTableExpressionNameNode, CommonTableExpressionNode, OperationNode, TableNode,
};

#[derive(Debug, Clone, PartialEq)]
pub struct CteBuilder {
    node: CommonTableExpressionNode,
}
impl CteBuilder {
    pub fn new(table: TableNode, expression: OperationNode) -> Self {
        Self {
            node: CommonTableExpressionNode {
                name: CommonTableExpressionNameNode {
                    table,
                    columns: None,
                },
                materialized: None,
                expression: Box::new(expression),
            },
        }
    }
    pub fn columns(mut self, columns: impl IntoIterator<Item = ColumnNode>) -> Self {
        self.node.name.columns = Some(columns.into_iter().collect());
        self
    }
    pub fn materialized(mut self) -> Self {
        self.node.materialized = Some(true);
        self
    }
    pub fn not_materialized(mut self) -> Self {
        self.node.materialized = Some(false);
        self
    }
    pub fn to_operation_node(&self) -> &CommonTableExpressionNode {
        &self.node
    }
    pub fn into_operation_node(self) -> CommonTableExpressionNode {
        self.node
    }
}
