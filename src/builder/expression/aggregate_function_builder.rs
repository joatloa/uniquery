use std::marker::PhantomData;

use super::OverBuilder;
use crate::node::*;

// -------------------- Aggregate Function Builder --------------------

#[derive(Debug, Clone, PartialEq)]
pub struct AggregateFunctionBuilder<O = ()> {
    aggregate_function_node: AggregateFunctionNode,
    output_type: PhantomData<O>,
}

impl<O> AggregateFunctionBuilder<O> {
    // ---------- Construction
    pub fn new(aggregate_function_node: AggregateFunctionNode) -> Self {
        Self {
            aggregate_function_node,
            output_type: PhantomData,
        }
    }

    // ---------- Aliasing
    pub fn as_<A: Into<String>>(self, alias: A) -> AliasedAggregateFunctionBuilder<O> {
        AliasedAggregateFunctionBuilder {
            aggregate_function_builder: self,
            alias: alias.into(),
        }
    }

    // ---------- Aggregate Modifiers
    pub fn distinct(mut self) -> Self {
        self.aggregate_function_node.distinct = Some(true);
        self
    }

    // ---------- Ordering
    pub fn order_by(mut self, item: impl Into<OrderByItemNode>) -> Self {
        self.aggregate_function_node
            .order_by
            .get_or_insert_with(|| OrderByNode { items: Vec::new() })
            .items
            .push(item.into());

        self
    }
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
    pub fn clear_order_by(mut self) -> Self {
        self.aggregate_function_node.order_by = None;
        self
    }

    // ---------- Within Group Ordering
    pub fn within_group_order_by(mut self, item: impl Into<OrderByItemNode>) -> Self {
        self.aggregate_function_node
            .within_group
            .get_or_insert_with(|| OrderByNode { items: Vec::new() })
            .items
            .push(item.into());

        self
    }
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

    // ---------- Filtering
    pub fn filter_where(mut self, filter: impl Into<OperationNode>) -> Self {
        self.aggregate_function_node.filter = Some(WhereNode {
            filter: Box::new(filter.into()),
        });
        self
    }
    pub fn filter_where_node(mut self, filter: WhereNode) -> Self {
        self.aggregate_function_node.filter = Some(filter);
        self
    }

    // ---------- Window
    pub fn over(mut self, over: impl Into<OverNode>) -> Self {
        self.aggregate_function_node.over = Some(over.into());
        self
    }
    pub fn over_empty(mut self) -> Self {
        self.aggregate_function_node.over = Some(OverNode {
            order_by: None,
            partition_by: None,
        });
        self
    }

    // ---------- Type Modifiers
    pub fn cast_to<C>(self) -> AggregateFunctionBuilder<C> {
        AggregateFunctionBuilder {
            aggregate_function_node: self.aggregate_function_node,
            output_type: PhantomData,
        }
    }
    pub fn not_null(self) -> AggregateFunctionBuilder<O> {
        self
    }

    // ---------- Utilities
    pub fn call<T>(self, func: impl FnOnce(Self) -> T) -> T {
        func(self)
    }

    // ---------- Operation Node
    pub fn to_operation_node(&self) -> &AggregateFunctionNode {
        &self.aggregate_function_node
    }
    pub fn into_operation_node(self) -> AggregateFunctionNode {
        self.aggregate_function_node
    }
}

// -------------------- Aliased Aggregate Function Builder --------------------

#[derive(Debug, Clone, PartialEq)]
pub struct AliasedAggregateFunctionBuilder<O = ()> {
    aggregate_function_builder: AggregateFunctionBuilder<O>,
    alias: String,
}

impl<O> AliasedAggregateFunctionBuilder<O> {
    // ---------- Construction
    pub fn new(
        aggregate_function_builder: AggregateFunctionBuilder<O>,
        alias: impl Into<String>,
    ) -> Self {
        Self {
            aggregate_function_builder,
            alias: alias.into(),
        }
    }

    // ---------- Accessors
    pub fn expression(&self) -> &AggregateFunctionBuilder<O> {
        &self.aggregate_function_builder
    }

    pub fn alias(&self) -> &str {
        &self.alias
    }

    // ---------- Operation Node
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
    pub fn into_operation_node(self) -> AliasNode {
        AliasNode {
            node: Box::new(self.aggregate_function_builder.into_operation_node().into()),
            alias: Box::new(IdentifierNode { name: self.alias }.into()),
        }
    }
}

// -------------------- Conversions --------------------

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
