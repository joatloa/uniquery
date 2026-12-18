use crate::node::{OrderByItemNode, OrderByNode, OverNode, PartitionByItemNode, PartitionByNode};

#[derive(Debug, Clone, PartialEq)]
pub struct OverBuilder {
    over_node: OverNode,
}

impl OverBuilder {
    pub fn new(over_node: OverNode) -> Self {
        Self { over_node }
    }

    pub fn order_by(mut self, item: OrderByItemNode) -> Self {
        self.over_node
            .order_by
            .get_or_insert_with(|| OrderByNode { items: Vec::new() })
            .items
            .push(item);

        self
    }

    pub fn order_by_many(mut self, items: impl IntoIterator<Item = OrderByItemNode>) -> Self {
        self.over_node
            .order_by
            .get_or_insert_with(|| OrderByNode { items: Vec::new() })
            .items
            .extend(items);

        self
    }

    pub fn clear_order_by(mut self) -> Self {
        self.over_node.order_by = None;
        self
    }

    pub fn partition_by(mut self, item: PartitionByItemNode) -> Self {
        self.over_node
            .partition_by
            .get_or_insert_with(|| PartitionByNode { items: Vec::new() })
            .items
            .push(item);

        self
    }

    pub fn partition_by_many(
        mut self,
        items: impl IntoIterator<Item = PartitionByItemNode>,
    ) -> Self {
        self.over_node
            .partition_by
            .get_or_insert_with(|| PartitionByNode { items: Vec::new() })
            .items
            .extend(items);

        self
    }

    pub fn call<T>(self, func: impl FnOnce(Self) -> T) -> T {
        func(self)
    }

    pub fn to_operation_node(&self) -> &OverNode {
        &self.over_node
    }

    pub fn into_operation_node(self) -> OverNode {
        self.over_node
    }
}

impl Default for OverBuilder {
    fn default() -> Self {
        Self {
            over_node: OverNode {
                order_by: None,
                partition_by: None,
            },
        }
    }
}
