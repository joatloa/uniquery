use crate::node::*;

#[derive(Debug, Clone, PartialEq)]
pub struct CteBuilder {
    node: CommonTableExpressionNode,
}

impl CteBuilder {
    // ---------- Construction

    /// Creates a builder from the supplied node or required input.
    ///
    /// # Example
    /// ```rust,ignore
    /// let builder = CteBuilder::new(/* required input */);
    /// ```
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

    // ---------- Columns and Values

    /// Sets the CTE column names.
    ///
    /// # Example
    /// ```rust,ignore
    /// let builder = builder.columns(["name", "age"]);
    /// ```
    pub fn columns<I, C>(mut self, columns: I) -> Self
    where
        I: IntoIterator<Item = C>,
        C: Into<ColumnNode>,
    {
        self.node.name.columns = Some(columns.into_iter().map(Into::into).collect());
        self
    }

    // ---------- Common Table Expressions

    /// Marks the CTE as MATERIALIZED.
    ///
    /// # Example
    /// ```rust,ignore
    /// let cte = builder.materialized();
    /// ```
    pub fn materialized(mut self) -> Self {
        self.node.materialized = Some(true);
        self
    }
    /// Marks the CTE as NOT MATERIALIZED.
    ///
    /// # Example
    /// ```rust,ignore
    /// let cte = builder.not_materialized();
    /// ```
    pub fn not_materialized(mut self) -> Self {
        self.node.materialized = Some(false);
        self
    }

    // ---------- Operation Node Access

    /// Borrows the operation node currently being built.
    ///
    /// # Example
    /// ```rust,ignore
    /// let node = builder.to_operation_node();
    /// ```
    pub fn to_operation_node(&self) -> &CommonTableExpressionNode {
        &self.node
    }
    /// Consumes the builder and returns its operation node.
    ///
    /// # Example
    /// ```rust,ignore
    /// let node = builder.into_operation_node();
    /// ```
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
