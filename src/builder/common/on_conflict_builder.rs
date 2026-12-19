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
    // ---------- Construction

    /// Creates a builder from the supplied node or required input.
    ///
    /// # Example
    /// ```rust,ignore
    /// let builder = OnConflictBuilder::new(/* required input */);
    /// ```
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
        self.node.columns = Some(columns.into_iter().map(Into::into).collect());
        self
    }

    // ---------- Conflict Handling

    /// Targets the named constraint for conflict handling.
    ///
    /// # Example
    /// ```rust,ignore
    /// let configured = builder.constraint(/* arguments */);
    /// ```
    pub fn constraint(mut self, name: impl Into<String>) -> Self {
        self.node.constraint = Some(IdentifierNode { name: name.into() });
        self
    }
    /// Sets the expression used to infer a conflicting index.
    ///
    /// # Example
    /// ```rust,ignore
    /// let configured = builder.index_expression(/* arguments */);
    /// ```
    pub fn index_expression(mut self, expression: impl Into<OperationNode>) -> Self {
        self.node.index_expression = Some(Box::new(expression.into()));
        self
    }

    // ---------- Conditions

    /// Sets the predicate used to infer a conflicting index.
    ///
    /// # Example
    /// ```rust,ignore
    /// let configured = builder.index_where(/* arguments */);
    /// ```
    pub fn index_where(mut self, filter: impl Into<OperationNode>) -> Self {
        self.node.index_where = Some(WhereNode {
            filter: Box::new(filter.into()),
        });
        self
    }

    // ---------- Conflict Handling

    /// Configures the conflict action to do nothing.
    ///
    /// # Example
    /// ```rust,ignore
    /// let configured = builder.do_nothing(/* arguments */);
    /// ```
    pub fn do_nothing(mut self) -> Self {
        self.node.do_nothing = Some(true);
        self
    }
    /// Configures the conflict action to update.
    ///
    /// # Example
    /// ```rust,ignore
    /// let configured = builder.do_update(/* arguments */);
    /// ```
    pub fn do_update<I, U>(mut self, updates: I) -> Self
    where
        I: IntoIterator<Item = U>,
        U: Into<ColumnUpdateNode>,
    {
        self.node.do_nothing = Some(false);
        self.node.updates = Some(updates.into_iter().map(Into::into).collect());
        self
    }

    // ---------- Conditions

    /// Adds a predicate to the conflict update action.
    ///
    /// # Example
    /// ```rust,ignore
    /// let configured = builder.update_where(/* arguments */);
    /// ```
    pub fn update_where(mut self, filter: impl Into<OperationNode>) -> Self {
        self.node.update_where = Some(WhereNode {
            filter: Box::new(filter.into()),
        });
        self
    }

    // ---------- Operation Node Access

    /// Borrows the operation node currently being built.
    ///
    /// # Example
    /// ```rust,ignore
    /// let node = builder.to_operation_node();
    /// ```
    pub fn to_operation_node(&self) -> &OnConflictNode {
        &self.node
    }
    /// Consumes the builder and returns its operation node.
    ///
    /// # Example
    /// ```rust,ignore
    /// let node = builder.into_operation_node();
    /// ```
    pub fn into_operation_node(self) -> OnConflictNode {
        self.node
    }
}

impl From<OnConflictBuilder> for OnConflictNode {
    fn from(builder: OnConflictBuilder) -> Self {
        builder.into_operation_node()
    }
}
