use crate::node::*;

#[derive(Debug, Clone, PartialEq)]
pub struct CaseBuilder {
    node: CaseNode,
}

impl CaseBuilder {
    // ---------- Construction

    /// Creates a builder from the supplied node or required input.
    ///
    /// # Example
    /// ```rust,ignore
    /// let builder = CaseBuilder::new(/* required input */);
    /// ```
    pub fn new(node: CaseNode) -> Self {
        Self { node }
    }

    // ---------- Branches

    /// Appends a WHEN condition to the CASE expression.
    ///
    /// # Example
    /// ```rust,ignore
    /// let case = builder.when(condition);
    /// ```
    pub fn when(mut self, condition: impl Into<OperationNode>) -> CaseThenBuilder {
        self.node.when.get_or_insert_with(Vec::new).push(WhenNode {
            condition: Box::new(condition.into()),
            result: None,
        });

        CaseThenBuilder { node: self.node }
    }
}

// -------------------- Section --------------------

#[derive(Debug, Clone, PartialEq)]

pub struct CaseThenBuilder {
    node: CaseNode,
}

impl CaseThenBuilder {
    // ---------- CASE Results

    /// Sets the result for the most recently appended WHEN condition.
    ///
    /// # Example
    /// ```rust,ignore
    /// let case = builder.when(condition).then(result);
    /// ```
    pub fn then(mut self, result: impl Into<OperationNode>) -> CaseWhenBuilder {
        if let Some(when) = self.node.when.as_mut().and_then(|items| items.last_mut()) {
            when.result = Some(Box::new(result.into()));
        }

        CaseWhenBuilder { node: self.node }
    }
}

// -------------------- Section --------------------

#[derive(Debug, Clone, PartialEq)]

pub struct CaseWhenBuilder {
    node: CaseNode,
}

impl CaseWhenBuilder {
    // ---------- Branches

    /// Appends a WHEN condition to the CASE expression.
    ///
    /// # Example
    /// ```rust,ignore
    /// let case = builder.when(condition);
    /// ```
    pub fn when(mut self, condition: impl Into<OperationNode>) -> CaseThenBuilder {
        self.node.when.get_or_insert_with(Vec::new).push(WhenNode {
            condition: Box::new(condition.into()),
            result: None,
        });

        CaseThenBuilder { node: self.node }
    }

    // ---------- CASE Results

    /// Sets the ELSE result for the CASE expression.
    ///
    /// # Example
    /// ```rust,ignore
    /// let case = builder.else_(fallback);
    /// ```
    pub fn else_(mut self, result: impl Into<OperationNode>) -> CaseEndBuilder {
        self.node.else_result = Some(Box::new(result.into()));
        CaseEndBuilder { node: self.node }
    }
    /// Finishes the CASE expression as an expression.
    ///
    /// # Example
    /// ```rust,ignore
    /// let expression = builder.end();
    /// ```
    pub fn end(mut self) -> OperationNode {
        self.node.is_statement = Some(false);
        self.node.into()
    }
    /// Finishes the CASE expression as a statement.
    ///
    /// # Example
    /// ```rust,ignore
    /// let expression = builder.end_case();
    /// ```
    pub fn end_case(mut self) -> OperationNode {
        self.node.is_statement = Some(true);
        self.node.into()
    }
}

// -------------------- Section --------------------

#[derive(Debug, Clone, PartialEq)]

pub struct CaseEndBuilder {
    node: CaseNode,
}

impl CaseEndBuilder {
    // ---------- CASE Results

    /// Finishes the CASE expression as an expression.
    ///
    /// # Example
    /// ```rust,ignore
    /// let expression = builder.end();
    /// ```
    pub fn end(mut self) -> OperationNode {
        self.node.is_statement = Some(false);
        self.node.into()
    }
    /// Finishes the CASE expression as a statement.
    ///
    /// # Example
    /// ```rust,ignore
    /// let expression = builder.end_case();
    /// ```
    pub fn end_case(mut self) -> OperationNode {
        self.node.is_statement = Some(true);
        self.node.into()
    }
}
