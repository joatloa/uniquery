use crate::node::*;

#[derive(Debug, Clone, PartialEq)]
pub struct CteBuilder {
    node: CommonTableExpressionNode,
}
impl CteBuilder {
    pub fn new(table: impl Into<TableNode>, expression: impl Into<OperationNode>) -> Self {
        Self {
            node: CommonTableExpressionNode {
                name: CommonTableExpressionNameNode {
                    table: table.into(),
                    columns: None,
                },
                materialized: None,
                expression: Box::new(expression.into()),
            },
        }
    }
    pub fn columns<I, C>(mut self, columns: I) -> Self
    where
        I: IntoIterator<Item = C>,
        C: Into<ColumnNode>,
    {
        self.node.name.columns = Some(columns.into_iter().map(Into::into).collect());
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

impl From<CteBuilder> for CommonTableExpressionNode {
    fn from(builder: CteBuilder) -> Self {
        builder.into_operation_node()
    }
}

impl From<CteBuilder> for WithNode {
    fn from(builder: CteBuilder) -> Self {
        Self {
            expressions: vec![builder.into_operation_node()],
            recursive: None,
        }
    }
}
