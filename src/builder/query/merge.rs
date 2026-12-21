use crate::node::*;

#[derive(Debug, Clone, PartialEq)]
pub struct MergeQueryBuilder {
    node: MergeQueryNode,
}

impl MergeQueryBuilder {
    // ---------- Construction

    /// Starts an INSERT or MERGE statement for the supplied target.
    ///
    /// # Example
    /// ```rust,ignore
    /// let builder = MergeQueryBuilder::into("users");
    /// ```
    pub fn into(target: impl Into<MergeTargetNode>) -> Self {
        Self {
            node: MergeQueryNode {
                into: target.into(),
                using: None,
                whens: None,
                with: None,
                top: None,
                returning: None,
                output: None,
                end_modifiers: None,
            },
        }
    }

    /// Starts a MERGE statement targeting a table.
    ///
    /// # Example
    /// ```rust,ignore
    /// let merge = MergeQueryBuilder::into_table("users");
    /// ```
    pub fn into_table(table: impl Into<TableNode>) -> Self {
        Self::into(MergeTargetNode::Table(table.into()))
    }

    // ---------- Source

    /// Sets the tables or join source used by the statement.
    ///
    /// # Example
    /// ```rust,ignore
    /// let configured = builder.using(/* arguments */);
    /// ```
    pub fn using(mut self, join: impl Into<JoinNode>) -> Self {
        self.node.using = Some(join.into());
        self
    }

    // ---------- WHEN Clauses

    /// Appends a WHEN condition to the CASE expression.
    ///
    /// # Example
    /// ```rust,ignore
    /// let case = builder.when(condition);
    /// ```
    pub fn when(mut self, when: WhenNode) -> Self {
        self.node.whens.get_or_insert_with(Vec::new).push(when);
        self
    }

    /// Appends multiple WHEN branches.
    ///
    /// # Example
    /// ```rust,ignore
    /// let configured = builder.when_many(/* arguments */);
    /// ```
    pub fn when_many(mut self, whens: impl IntoIterator<Item = WhenNode>) -> Self {
        self.node.whens.get_or_insert_with(Vec::new).extend(whens);
        self
    }

    // ---------- Common Table Expressions

    /// Sets the WITH clause from an existing WithNode.
    ///
    /// # Example
    /// ```rust,ignore
    /// let configured = builder.with(/* arguments */);
    /// ```
    pub fn with(mut self, with: impl Into<WithNode>) -> Self {
        self.node.with = Some(with.into());
        self
    }

    // ---------- Returning

    /// Sets the RETURNING clause.
    ///
    /// # Example
    /// ```rust,ignore
    /// let configured = builder.returning(/* arguments */);
    /// ```
    pub fn returning(mut self, returning: impl Into<ReturningNode>) -> Self {
        self.node.returning = Some(returning.into());
        self
    }

    /// Sets RETURNING from multiple selections.
    ///
    /// # Example
    /// ```rust,ignore
    /// let query = builder.returning_many(["id", "name"]);
    /// ```
    pub fn returning_many<I, S>(mut self, selections: I) -> Self
    where
        I: IntoIterator<Item = S>,
        S: Into<SelectionNode>,
    {
        self.node.returning = Some(ReturningNode {
            selections: selections.into_iter().map(Into::into).collect(),
        });
        self
    }

    // ---------- Node Access

    /// Borrows the operation node currently being built.
    ///
    /// # Example
    /// ```rust,ignore
    /// let node = builder.inner();
    /// ```
    pub fn inner(&self) -> &MergeQueryNode {
        &self.node
    }

    /// Consumes the builder and returns its operation node.
    ///
    /// # Example
    /// ```rust,ignore
    /// let node = builder.into_inner();
    /// ```
    pub fn into_inner(self) -> MergeQueryNode {
        self.node
    }
}

// ---------- Conversions

impl From<MergeQueryBuilder> for OperationNode {
    fn from(builder: MergeQueryBuilder) -> Self {
        builder.into_inner().into()
    }
}
