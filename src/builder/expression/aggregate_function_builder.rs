use std::marker::PhantomData;

use super::OverBuilder;
use crate::node::*;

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
    pub fn as_<A: Into<String>>(self, alias: A) -> AliasedAggregateFunctionBuilder<O> {
        AliasedAggregateFunctionBuilder {
            aggregate_function_builder: self,
            alias: alias.into(),
        }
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

    /// Appends one ORDER BY item.
    ///
    /// # Example
    /// ```rust,ignore
    /// let query = builder.order_by(OrderByItemBuilder::new(col("created_at")).desc());
    /// ```
    pub fn order_by(mut self, item: impl Into<OrderByItemNode>) -> Self {
        self.aggregate_function_node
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
    pub fn order_by_many<I, T>(mut self, items: I) -> Self
    where
        I: IntoIterator<Item = T>,
        T: Into<OrderByItemNode>,
    {
        self.aggregate_function_node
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
        self.aggregate_function_node.order_by = None;
        self
    }

    // ---------- Within Group Ordering

    /// Appends an item to WITHIN GROUP ordering.
    ///
    /// # Example
    /// ```rust,ignore
    /// let configured = builder.within_group_order_by(/* arguments */);
    /// ```
    pub fn within_group_order_by(mut self, item: impl Into<OrderByItemNode>) -> Self {
        self.aggregate_function_node
            .within_group
            .get_or_insert_with(|| OrderByNode { items: Vec::new() })
            .items
            .push(item.into());

        self
    }
    /// Appends multiple items to WITHIN GROUP ordering.
    ///
    /// # Example
    /// ```rust,ignore
    /// let configured = builder.within_group_order_by_many(/* arguments */);
    /// ```
    pub fn within_group_order_by_many<I, T>(mut self, items: I) -> Self
    where
        I: IntoIterator<Item = T>,
        T: Into<OrderByItemNode>,
    {
        self.aggregate_function_node
            .within_group
            .get_or_insert_with(|| OrderByNode { items: Vec::new() })
            .items
            .extend(items.into_iter().map(Into::into));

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
    /// Sets the aggregate FILTER from a WhereNode.
    ///
    /// # Example
    /// ```rust,ignore
    /// let configured = builder.filter_where_node(/* arguments */);
    /// ```
    pub fn filter_where_node(mut self, filter: WhereNode) -> Self {
        self.aggregate_function_node.filter = Some(filter);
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
    /// Adds an empty OVER clause.
    ///
    /// # Example
    /// ```rust,ignore
    /// let expression = builder.over_empty();
    /// ```
    pub fn over_empty(mut self) -> Self {
        self.aggregate_function_node.over = Some(OverNode {
            order_by: None,
            partition_by: None,
        });
        self
    }

    // ---------- Type Modifiers

    /// Casts the expression to the requested SQL type.
    ///
    /// # Example
    /// ```rust,ignore
    /// let configured = builder.cast_to(/* arguments */);
    /// ```
    pub fn cast_to<C>(self) -> AggregateFunctionBuilder<C> {
        AggregateFunctionBuilder {
            aggregate_function_node: self.aggregate_function_node,
            output_type: PhantomData,
        }
    }
    /// Marks the expression as not nullable.
    ///
    /// # Example
    /// ```rust,ignore
    /// let configured = builder.not_null(/* arguments */);
    /// ```
    pub fn not_null(self) -> AggregateFunctionBuilder<O> {
        self
    }

    // ---------- Utilities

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
    pub fn to_operation_node(&self) -> &AggregateFunctionNode {
        &self.aggregate_function_node
    }
    /// Consumes the builder and returns its operation node.
    ///
    /// # Example
    /// ```rust,ignore
    /// let node = builder.into_operation_node();
    /// ```
    pub fn into_operation_node(self) -> AggregateFunctionNode {
        self.aggregate_function_node
    }
}

// -------------------- Section --------------------

#[derive(Debug, Clone, PartialEq)]

pub struct AliasedAggregateFunctionBuilder<O = ()> {
    aggregate_function_builder: AggregateFunctionBuilder<O>,
    alias: String,
}

impl<O> AliasedAggregateFunctionBuilder<O> {
    // ---------- Construction

    /// Creates a builder from the supplied node or required input.
    ///
    /// # Example
    /// ```rust,ignore
    /// let builder = AliasedAggregateFunctionBuilder::new(/* required input */);
    /// ```
    pub fn new(
        aggregate_function_builder: AggregateFunctionBuilder<O>,
        alias: impl Into<String>,
    ) -> Self {
        Self {
            aggregate_function_builder,
            alias: alias.into(),
        }
    }

    // ---------- Expression Modifiers

    /// Returns the underlying expression.
    ///
    /// # Example
    /// ```rust,ignore
    /// let configured = builder.expression(/* arguments */);
    /// ```
    pub fn expression(&self) -> &AggregateFunctionBuilder<O> {
        &self.aggregate_function_builder
    }
    /// Assigns an alias to the expression.
    ///
    /// # Example
    /// ```rust,ignore
    /// let expression = builder.alias("total");
    /// ```
    pub fn alias(&self) -> &str {
        &self.alias
    }

    // ---------- Operation Node Access

    /// Borrows the operation node currently being built.
    ///
    /// # Example
    /// ```rust,ignore
    /// let node = builder.to_operation_node();
    /// ```
    pub fn to_operation_node(&self) -> AliasNode {
        AliasNode {
            node: Box::new(
                self.aggregate_function_builder
                    .to_operation_node()
                    .clone()
                    .into(),
            ),
            alias: Box::new(
                IdentifierNode {
                    name: self.alias.clone(),
                }
                .into(),
            ),
        }
    }
    /// Consumes the builder and returns its operation node.
    ///
    /// # Example
    /// ```rust,ignore
    /// let node = builder.into_operation_node();
    /// ```
    pub fn into_operation_node(self) -> AliasNode {
        AliasNode {
            node: Box::new(self.aggregate_function_builder.into_operation_node().into()),
            alias: Box::new(IdentifierNode { name: self.alias }.into()),
        }
    }
}

impl<O> From<AggregateFunctionBuilder<O>> for OperationNode {
    fn from(builder: AggregateFunctionBuilder<O>) -> Self {
        builder.into_operation_node().into()
    }
}

impl<O> From<AliasedAggregateFunctionBuilder<O>> for OperationNode {
    fn from(builder: AliasedAggregateFunctionBuilder<O>) -> Self {
        builder.into_operation_node().into()
    }
}

impl<O> From<AliasedAggregateFunctionBuilder<O>> for SelectionNode {
    fn from(builder: AliasedAggregateFunctionBuilder<O>) -> Self {
        Self::from(builder.into_operation_node())
    }
}

impl From<OverBuilder> for OverNode {
    fn from(builder: OverBuilder) -> Self {
        builder.into_operation_node()
    }
}
