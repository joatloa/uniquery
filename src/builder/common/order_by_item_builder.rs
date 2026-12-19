use crate::node::*;

/// Fluent construction of a single ORDER BY item.
#[derive(Debug, Clone, PartialEq)]
pub struct OrderByItemBuilder {
    node: OrderByItemNode,
}

impl OrderByItemBuilder {
    // ---------- Construction

    /// Creates a builder from the supplied node or required input.
    ///
    /// # Example
    /// ```rust,ignore
    /// let builder = OrderByItemBuilder::new(/* required input */);
    /// ```
    pub fn new(expression: impl Into<ReferenceNode>) -> Self {
        Self {
            node: OrderByItemNode {
                order_by: Box::new(expression.into().into()),
                direction: None,
                nulls: None,
                collation: None,
            },
        }
    }

    // ---------- Configuration

    /// Creates an ordering item from an arbitrary operation expression.
    ///
    /// # Example
    /// ```rust,ignore
    /// let item = OrderByItemBuilder::new_expression(expression);
    /// ```
    pub fn new_expression(expression: impl Into<OperationNode>) -> Self {
        Self {
            node: OrderByItemNode {
                order_by: Box::new(expression.into()),
                direction: None,
                nulls: None,
                collation: None,
            },
        }
    }

    // ---------- Ordering and Grouping

    /// Sets ascending sort direction.
    ///
    /// # Example
    /// ```rust,ignore
    /// let item = OrderByItemBuilder::new(col("created_at")).asc();
    /// ```
    pub fn asc(mut self) -> Self {
        self.node.direction = Some(Box::new(
            RawNode {
                sql_fragments: vec!["asc".into()],
                parameters: Vec::new(),
            }
            .into(),
        ));
        self
    }
    /// Sets descending sort direction.
    ///
    /// # Example
    /// ```rust,ignore
    /// let item = OrderByItemBuilder::new(col("created_at")).desc();
    /// ```
    pub fn desc(mut self) -> Self {
        self.node.direction = Some(Box::new(
            RawNode {
                sql_fragments: vec!["desc".into()],
                parameters: Vec::new(),
            }
            .into(),
        ));
        self
    }
    /// Places NULL values before non-NULL values.
    ///
    /// # Example
    /// ```rust,ignore
    /// let item = OrderByItemBuilder::new(col("created_at")).nulls_first();
    /// ```
    pub fn nulls_first(mut self) -> Self {
        self.node.nulls = Some(NullsOrder::First);
        self
    }
    /// Places NULL values after non-NULL values.
    ///
    /// # Example
    /// ```rust,ignore
    /// let item = OrderByItemBuilder::new(col("created_at")).nulls_last();
    /// ```
    pub fn nulls_last(mut self) -> Self {
        self.node.nulls = Some(NullsOrder::Last);
        self
    }
    /// Sets the collation used by this ordering item.
    ///
    /// # Example
    /// ```rust,ignore
    /// let configured = builder.collate(/* arguments */);
    /// ```
    pub fn collate(mut self, collation: impl Into<CollateNode>) -> Self {
        self.node.collation = Some(collation.into());
        self
    }

    // ---------- Operation Node Access

    /// Borrows the operation node currently being built.
    ///
    /// # Example
    /// ```rust,ignore
    /// let node = builder.to_operation_node();
    /// ```
    pub fn to_operation_node(&self) -> &OrderByItemNode {
        &self.node
    }
    /// Consumes the builder and returns its operation node.
    ///
    /// # Example
    /// ```rust,ignore
    /// let node = builder.into_operation_node();
    /// ```
    pub fn into_operation_node(self) -> OrderByItemNode {
        self.node
    }
}

impl From<OrderByItemBuilder> for OrderByItemNode {
    fn from(builder: OrderByItemBuilder) -> Self {
        builder.into_operation_node()
    }
}
