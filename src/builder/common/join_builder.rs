use crate::node::*;

#[derive(Debug, Clone, PartialEq)]
pub struct JoinBuilder {
    node: JoinNode,
}

impl JoinBuilder {
    // ---------- Construction

    /// Creates a builder from the supplied node or required input.
    ///
    /// # Example
    /// ```rust,ignore
    /// let builder = JoinBuilder::new(/* required input */);
    /// ```
    pub fn new(join_type: JoinType, table: impl Into<TableNode>) -> Self {
        Self {
            node: JoinNode {
                join_type,
                table: Box::new(table.into().into()),
                on: None,
            },
        }
    }
    /// Creates a builder from an existing operation node.
    ///
    /// # Example
    /// ```rust,ignore
    /// let builder = JoinBuilder::new(/* required input */);
    /// ```
    pub fn new_node(join_type: JoinType, table: impl Into<OperationNode>) -> Self {
        Self {
            node: JoinNode {
                join_type,
                table: Box::new(table.into()),
                on: None,
            },
        }
    }

    // ---------- Conditions

    /// Adds an ON condition to the join.
    ///
    /// # Example
    /// ```rust,ignore
    /// let configured = builder.on(/* arguments */);
    /// ```
    pub fn on(mut self, condition: impl Into<OperationNode>) -> Self {
        self.node.on = Some(OnNode {
            on: Box::new(condition.into()),
        });
        self
    }
    /// Adds an ON comparison whose right-hand side is a value.
    ///
    /// # Example
    /// ```rust,ignore
    /// let query = builder.on_compare(col("age"), Operator::Gt, val(18));
    /// ```
    pub fn on_compare(
        self,
        left: impl Into<ReferenceNode>,
        operator: Operator,
        right: impl Into<ValueNode>,
    ) -> Self {
        let condition = BinaryOperationNode {
            left_operand: Box::new(left.into().into()),
            operator: Box::new(OperatorNode { operator }.into()),
            right_operand: Box::new(right.into().into()),
        };
        self.on(condition)
    }
    /// Adds an ON comparison between two references.
    ///
    /// # Example
    /// ```rust,ignore
    /// let query = builder.on_ref(col("age"), Operator::Gt, col("minimum_age"));
    /// ```
    pub fn on_ref(
        self,
        left: impl Into<ReferenceNode>,
        operator: Operator,
        right: impl Into<ReferenceNode>,
    ) -> Self {
        let condition = BinaryOperationNode {
            left_operand: Box::new(left.into().into()),
            operator: Box::new(OperatorNode { operator }.into()),
            right_operand: Box::new(right.into().into()),
        };
        self.on(condition)
    }
    /// Sets the join condition from an existing operation node.
    ///
    /// # Example
    /// ```rust,ignore
    /// let configured = builder.on_node(/* arguments */);
    /// ```
    pub fn on_node(mut self, on: OnNode) -> Self {
        self.node.on = Some(on);
        self
    }

    // ---------- Operation Node Access

    /// Borrows the operation node currently being built.
    ///
    /// # Example
    /// ```rust,ignore
    /// let node = builder.to_operation_node();
    /// ```
    pub fn to_operation_node(&self) -> &JoinNode {
        &self.node
    }
    /// Consumes the builder and returns its operation node.
    ///
    /// # Example
    /// ```rust,ignore
    /// let node = builder.into_operation_node();
    /// ```
    pub fn into_operation_node(self) -> JoinNode {
        self.node
    }
}

impl From<JoinBuilder> for JoinNode {
    fn from(builder: JoinBuilder) -> Self {
        builder.into_operation_node()
    }
}
