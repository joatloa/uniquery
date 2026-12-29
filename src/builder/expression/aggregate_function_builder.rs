use std::marker::PhantomData;

use crate::{
    builder::{
        convert::IntoSortKeys,
        expr::{Expr, add_where},
    },
    node::*,
};

// -------------------- Aggregate Function Builder --------------------

#[derive(Debug, Clone, PartialEq)]
pub struct AggregateFunctionBuilder<O = ()> {
    aggregate_function_node: AggregateFunctionNode,
    output_type: PhantomData<O>,
}

impl<O> AggregateFunctionBuilder<O> {
    // ----- Construction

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

    // ----- Selection and Modifiers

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

    // ----- Ordering and Grouping

    /// Appends ORDER BY expressions to the aggregate. Repeated calls append.
    pub fn order_by(mut self, items: impl IntoSortKeys) -> Self {
        self.aggregate_function_node
            .order_by
            .get_or_insert_with(|| OrderByNode { items: Vec::new() })
            .items
            .extend(items.into_sort_keys().into_iter().map(|key| key.0));
        self
    }

    // ----- Within Group Ordering

    /// Appends expressions to `WITHIN GROUP (ORDER BY ...)`.
    pub fn within_group_order_by(mut self, items: impl IntoSortKeys) -> Self {
        self.aggregate_function_node
            .within_group
            .get_or_insert_with(|| OrderByNode { items: Vec::new() })
            .items
            .extend(items.into_sort_keys().into_iter().map(|key| key.0));
        self
    }
    // ----- Conditions

    /// Sets the aggregate FILTER predicate. Repeated calls join with `AND`.
    ///
    /// # Example
    /// ```rust,ignore
    /// let configured = builder.filter(/* arguments */);
    /// ```
    pub fn filter(mut self, condition: impl Into<Expr>) -> Self {
        add_where(&mut self.aggregate_function_node.filter, condition);
        self
    }
    // ----- Window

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
    // ----- Build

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

// -------------------- Conversions --------------------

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

aliasing!([O] AggregateFunctionBuilder<O>);
expression!([O] AggregateFunctionBuilder<O>);

impl<O> crate::builder::convert::IntoValue for AggregateFunctionBuilder<O> {
    fn into_value(self) -> Expr {
        self.into()
    }
}
