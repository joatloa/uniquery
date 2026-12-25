use crate::{
    builder::{convert::IntoValue, expr::Expr},
    node::*,
};

/// Starts a SQL `CASE` expression.
///
/// ```
/// use uniquery::{case, col};
/// let category = case()
///     .when(col("age").gte(18)).then("adult")
///     .else_("minor")
///     .end();
/// # let _ = category;
/// ```
pub fn case() -> CaseBuilder {
    CaseBuilder::new(CaseNode {
        value: None,
        when: Some(Vec::new()),
        else_result: None,
        is_statement: Some(false),
    })
}

/// Simple `CASE value WHEN match THEN result ... END`.
///
/// ```
/// use uniquery::builder::{expr::col, *};
/// let label = case_of(col("kind")).when(val(1)).then("one").end();
/// # let _ = label;
/// ```
pub fn case_of(value: impl IntoValue) -> CaseBuilder {
    let mut builder = case();
    builder.node.value = Some(Box::new(value.into_value().into()));
    builder
}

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
    pub fn when(mut self, condition: impl Into<Expr>) -> CaseThenBuilder {
        self.node.when.get_or_insert_with(Vec::new).push(WhenNode {
            condition: Box::new(condition.into().into()),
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
    pub fn then(mut self, result: impl IntoValue) -> CaseWhenBuilder {
        if let Some(when) = self.node.when.as_mut().and_then(|items| items.last_mut()) {
            when.result = Some(Box::new(result.into_value().into()));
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
    pub fn when(mut self, condition: impl Into<Expr>) -> CaseThenBuilder {
        self.node.when.get_or_insert_with(Vec::new).push(WhenNode {
            condition: Box::new(condition.into().into()),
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
    pub fn else_(mut self, result: impl IntoValue) -> CaseWhenBuilder {
        self.node.else_result = Some(Box::new(result.into_value().into()));
        CaseWhenBuilder { node: self.node }
    }
    /// Finishes the CASE expression as an expression.
    ///
    /// # Example
    /// ```rust,ignore
    /// let expression = builder.end();
    /// ```
    pub fn end(mut self) -> Expr {
        self.node.is_statement = Some(false);
        Expr(self.node.into())
    }
}
