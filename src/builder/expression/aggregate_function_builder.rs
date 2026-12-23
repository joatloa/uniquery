use std::marker::PhantomData;

use crate::{
    builder::{convert::IntoColumns, expr::Expr},
    node::*,
};

#[derive(Debug, Clone, PartialEq)]
pub struct AggregateFunctionBuilder<O = ()> {
    aggregate_function_node: AggregateFunctionNode,
    output_type: PhantomData<O>,
}

impl<O> AggregateFunctionBuilder<O> {
    // ---------- Construction

    /// Creates a builder from the supplied node or required input.
    ///
    /// # Example
    /// ```rust,ignore
    /// let builder = AggregateFunctionBuilder::new(/* required input */);
    /// ```
    pub fn new(aggregate_function_node: AggregateFunctionNode) -> Self {
        Self {
            aggregate_function_node,
            output_type: PhantomData,
        }
    }

    // ---------- Expression Modifiers

    /// Assigns an alias to the expression.
    ///
    /// # Example
    /// ```rust,ignore
    /// let expression = builder.as_("total");
    /// ```
    pub fn as_<A: Into<String>>(self, alias: A) -> Expr {
        Expr(
            AliasNode {
                node: Box::new(self.aggregate_function_node.into()),
                alias: Box::new(IdentifierNode { name: alias.into() }.into()),
            }
            .into(),
        )
    }

    // ---------- Selection and Modifiers

    /// Marks the aggregate expression as DISTINCT.
    ///
    /// # Example
    /// ```rust,ignore
    /// let expression = builder.distinct();
    /// ```
    pub fn distinct(mut self) -> Self {
        self.aggregate_function_node.distinct = Some(true);
        self
    }

    // ---------- Ordering and Grouping

    /// Appends ORDER BY expressions to the aggregate. Repeated calls append.
    pub fn order_by(mut self, items: impl IntoColumns) -> Self {
        self.aggregate_function_node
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

    // ---------- Within Group Ordering

    /// Appends expressions to `WITHIN GROUP (ORDER BY ...)`.
    pub fn within_group_order_by(mut self, items: impl IntoColumns) -> Self {
        self.aggregate_function_node
            .within_group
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
    // ---------- Conditions

    /// Sets the aggregate FILTER predicate.
    ///
    /// # Example
    /// ```rust,ignore
    /// let configured = builder.filter_where(/* arguments */);
    /// ```
    pub fn filter_where(mut self, filter: impl Into<OperationNode>) -> Self {
        self.aggregate_function_node.filter = Some(WhereNode {
            filter: Box::new(filter.into()),
        });
        self
    }
    // ---------- Expression Modifiers

    /// Sets the window specification for the aggregate.
    ///
    /// # Example
    /// ```rust,ignore
    /// let expression = builder.over(OverBuilder::default());
    /// ```
    pub fn over(mut self, over: impl Into<OverNode>) -> Self {
        self.aggregate_function_node.over = Some(over.into());
        self
    }
    // ---------- Utilities

    // ---------- Operation Node Access

    /// Consumes the builder and returns its operation node.
    ///
    /// # Example
    /// ```rust,ignore
    /// let node = builder.build();
    /// ```
    pub fn build(self) -> AggregateFunctionNode {
        self.aggregate_function_node
    }
}

impl<O> From<AggregateFunctionBuilder<O>> for OperationNode {
    fn from(builder: AggregateFunctionBuilder<O>) -> Self {
        builder.build().into()
    }
}
impl<O> From<AggregateFunctionBuilder<O>> for Expr {
    fn from(builder: AggregateFunctionBuilder<O>) -> Self {
        Expr(builder.into())
    }
}

impl<O> crate::builder::convert::IntoColumn for AggregateFunctionBuilder<O> {
    fn into_column(self) -> Expr {
        self.into()
    }
}
impl<O> crate::builder::convert::IntoValue for AggregateFunctionBuilder<O> {
    fn into_value(self) -> Expr {
        self.into()
    }
}
