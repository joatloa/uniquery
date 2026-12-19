use crate::node::*;

#[derive(Debug, Clone, PartialEq)]
pub struct OverBuilder {
    over_node: OverNode,
}

impl OverBuilder {
    // ---------- Construction

    /// Creates a builder from the supplied node or required input.
    ///
    /// # Example
    /// ```rust,ignore
    /// let builder = OverBuilder::new(/* required input */);
    /// ```
    pub fn new(over_node: OverNode) -> Self {
        Self { over_node }
    }

    // ---------- Ordering and Grouping

    /// Appends one ORDER BY item.
    ///
    /// # Example
    /// ```rust,ignore
    /// let query = builder.order_by(OrderByItemBuilder::new(col("created_at")).desc());
    /// ```
    pub fn order_by(mut self, item: impl Into<OrderByItemNode>) -> Self {
        self.over_node
            .order_by
            .get_or_insert_with(|| OrderByNode { items: Vec::new() })
            .items
            .push(item.into());

        self
    }
    /// Appends multiple ORDER BY items.
    ///
    /// # Example
    /// ```rust,ignore
    /// let query = builder.order_by_many([OrderByItemBuilder::new(col("created_at")).desc()]);
    /// ```
    pub fn order_by_many<I, O>(mut self, items: I) -> Self
    where
        I: IntoIterator<Item = O>,
        O: Into<OrderByItemNode>,
    {
        self.over_node
            .order_by
            .get_or_insert_with(|| OrderByNode { items: Vec::new() })
            .items
            .extend(items.into_iter().map(Into::into));

        self
    }
    /// Removes all ORDER BY items currently configured.
    ///
    /// # Example
    /// ```rust,ignore
    /// let window = builder.clear_order_by();
    /// ```
    pub fn clear_order_by(mut self) -> Self {
        self.over_node.order_by = None;
        self
    }
    /// Appends one PARTITION BY item.
    ///
    /// # Example
    /// ```rust,ignore
    /// let window = builder.partition_by(col("department"));
    /// ```
    pub fn partition_by(mut self, item: impl Into<PartitionByItemNode>) -> Self {
        self.over_node
            .partition_by
            .get_or_insert_with(|| PartitionByNode { items: Vec::new() })
            .items
            .push(item.into());

        self
    }
    /// Appends multiple PARTITION BY items.
    ///
    /// # Example
    /// ```rust,ignore
    /// let window = builder.partition_by_many([col("department"), col("team")]);
    /// ```
    pub fn partition_by_many<I, P>(mut self, items: I) -> Self
    where
        I: IntoIterator<Item = P>,
        P: Into<PartitionByItemNode>,
    {
        self.over_node
            .partition_by
            .get_or_insert_with(|| PartitionByNode { items: Vec::new() })
            .items
            .extend(items.into_iter().map(Into::into));

        self
    }

    // ---------- Expression Modifiers

    /// Passes the current builder to a closure and returns the closure result.
    ///
    /// # Example
    /// ```rust,ignore
    /// let result = builder.call(|builder| builder.into_operation_node());
    /// ```
    pub fn call<T>(self, func: impl FnOnce(Self) -> T) -> T {
        func(self)
    }

    // ---------- Operation Node Access

    /// Borrows the operation node currently being built.
    ///
    /// # Example
    /// ```rust,ignore
    /// let node = builder.to_operation_node();
    /// ```
    pub fn to_operation_node(&self) -> &OverNode {
        &self.over_node
    }
    /// Consumes the builder and returns its operation node.
    ///
    /// # Example
    /// ```rust,ignore
    /// let node = builder.into_operation_node();
    /// ```
    pub fn into_operation_node(self) -> OverNode {
        self.over_node
    }
}

impl Default for OverBuilder {
    fn default() -> Self {
        Self {
            over_node: OverNode {
                order_by: None,
                partition_by: None,
            },
        }
    }
}
