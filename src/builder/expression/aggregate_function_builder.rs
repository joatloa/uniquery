use std::marker::PhantomData;

use crate::node::{
    AggregateFunctionNode, AliasNode, IdentifierNode, OperationNode, OrderByItemNode, OverNode,
    WhereNode,
};

use super::OverBuilder;

#[derive(Debug, Clone, PartialEq)]
pub struct AggregateFunctionBuilder<O = ()> {
    aggregate_function_node: AggregateFunctionNode,
    output_type: PhantomData<O>,
}

impl<O> AggregateFunctionBuilder<O> {
    pub fn new(aggregate_function_node: AggregateFunctionNode) -> Self {
        Self {
            aggregate_function_node,
            output_type: PhantomData,
        }
    }

    pub fn as_<A: Into<String>>(self, alias: A) -> AliasedAggregateFunctionBuilder<O> {
        AliasedAggregateFunctionBuilder {
            aggregate_function_builder: self,
            alias: alias.into(),
        }
    }

    pub fn distinct(mut self) -> Self {
        self.aggregate_function_node.distinct = Some(true);
        self
    }

    pub fn order_by(mut self, item: OrderByItemNode) -> Self {
        self.aggregate_function_node
            .order_by
            .get_or_insert_with(|| crate::node::OrderByNode { items: Vec::new() })
            .items
            .push(item);

        self
    }

    pub fn order_by_many(mut self, items: impl IntoIterator<Item = OrderByItemNode>) -> Self {
        self.aggregate_function_node
            .order_by
            .get_or_insert_with(|| crate::node::OrderByNode { items: Vec::new() })
            .items
            .extend(items);

        self
    }

    pub fn clear_order_by(mut self) -> Self {
        self.aggregate_function_node.order_by = None;
        self
    }

    pub fn within_group_order_by(mut self, item: OrderByItemNode) -> Self {
        self.aggregate_function_node
            .within_group
            .get_or_insert_with(|| crate::node::OrderByNode { items: Vec::new() })
            .items
            .push(item);

        self
    }

    pub fn within_group_order_by_many(
        mut self,
        items: impl IntoIterator<Item = OrderByItemNode>,
    ) -> Self {
        self.aggregate_function_node
            .within_group
            .get_or_insert_with(|| crate::node::OrderByNode { items: Vec::new() })
            .items
            .extend(items);

        self
    }

    pub fn filter_where(mut self, filter: OperationNode) -> Self {
        self.aggregate_function_node.filter = Some(WhereNode {
            filter: Box::new(filter),
        });
        self
    }

    pub fn filter_where_node(mut self, filter: WhereNode) -> Self {
        self.aggregate_function_node.filter = Some(filter);
        self
    }

    pub fn over(mut self, over: OverBuilder) -> Self {
        self.aggregate_function_node.over = Some(over.into_operation_node());
        self
    }

    pub fn over_empty(mut self) -> Self {
        self.aggregate_function_node.over = Some(OverNode {
            order_by: None,
            partition_by: None,
        });
        self
    }

    pub fn call<T>(self, func: impl FnOnce(Self) -> T) -> T {
        func(self)
    }

    pub fn cast_to<C>(self) -> AggregateFunctionBuilder<C> {
        AggregateFunctionBuilder {
            aggregate_function_node: self.aggregate_function_node,
            output_type: PhantomData,
        }
    }

    pub fn not_null(self) -> AggregateFunctionBuilder<O> {
        self
    }

    pub fn to_operation_node(&self) -> &AggregateFunctionNode {
        &self.aggregate_function_node
    }

    pub fn into_operation_node(self) -> AggregateFunctionNode {
        self.aggregate_function_node
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct AliasedAggregateFunctionBuilder<O = ()> {
    aggregate_function_builder: AggregateFunctionBuilder<O>,
    alias: String,
}

impl<O> AliasedAggregateFunctionBuilder<O> {
    pub fn new(
        aggregate_function_builder: AggregateFunctionBuilder<O>,
        alias: impl Into<String>,
    ) -> Self {
        Self {
            aggregate_function_builder,
            alias: alias.into(),
        }
    }

    pub fn expression(&self) -> &AggregateFunctionBuilder<O> {
        &self.aggregate_function_builder
    }

    pub fn alias(&self) -> &str {
        &self.alias
    }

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
