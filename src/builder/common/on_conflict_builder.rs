use crate::node::*;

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
    pub fn columns<I, C>(mut self, columns: I) -> Self
    where
        I: IntoIterator<Item = C>,
        C: Into<ColumnNode>,
    {
        self.node.columns = Some(columns.into_iter().map(Into::into).collect());
        self
    }
    pub fn constraint(mut self, name: impl Into<String>) -> Self {
        self.node.constraint = Some(IdentifierNode { name: name.into() });
        self
    }
    pub fn index_expression(mut self, expression: impl Into<OperationNode>) -> Self {
        self.node.index_expression = Some(Box::new(expression.into()));
        self
    }
    pub fn index_where(mut self, filter: impl Into<OperationNode>) -> Self {
        self.node.index_where = Some(WhereNode {
            filter: Box::new(filter.into()),
        });
        self
    }
    pub fn do_nothing(mut self) -> Self {
        self.node.do_nothing = Some(true);
        self
    }
    pub fn do_update<I, U>(mut self, updates: I) -> Self
    where
        I: IntoIterator<Item = U>,
        U: Into<ColumnUpdateNode>,
    {
        self.node.do_nothing = Some(false);
        self.node.updates = Some(updates.into_iter().map(Into::into).collect());
        self
    }
    pub fn update_where(mut self, filter: impl Into<OperationNode>) -> Self {
        self.node.update_where = Some(WhereNode {
            filter: Box::new(filter.into()),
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

impl From<OnConflictBuilder> for OnConflictNode {
    fn from(builder: OnConflictBuilder) -> Self {
        builder.into_operation_node()
    }
}
