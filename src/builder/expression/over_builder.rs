use crate::{
    builder::{convert::IntoColumns, expr::Expr},
    node::*,
};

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

    /// Appends ORDER BY expressions to the window. Repeated calls append.
    pub fn order_by(mut self, items: impl IntoColumns) -> Self {
        self.over_node
            .order_by
            .get_or_insert_with(|| OrderByNode { items: Vec::new() })
            .items
            .extend(
                items
                    .into_columns()
                    .into_iter()
                    .map(Expr::into_order_by_item),
            );
        self
    }
    /// Appends PARTITION BY expressions to the window. Repeated calls append.
    pub fn partition_by(mut self, items: impl IntoColumns) -> Self {
        self.over_node
            .partition_by
            .get_or_insert_with(|| PartitionByNode { items: Vec::new() })
            .items
            .extend(
                items
                    .into_columns()
                    .into_iter()
                    .map(|expression| PartitionByItemNode {
                        partition_by: SimpleReferenceExpressionNode::Expression(Box::new(
                            expression.into(),
                        )),
                    }),
            );
        self
    }

    // ---------- Operation Node Access

    /// Consumes the builder and returns its operation node.
    ///
    /// # Example
    /// ```rust,ignore
    /// let node = builder.build();
    /// ```
    pub fn build(self) -> OverNode {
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

impl From<OverBuilder> for OverNode {
    fn from(builder: OverBuilder) -> Self {
        builder.build()
    }
}
