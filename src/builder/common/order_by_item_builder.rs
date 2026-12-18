use crate::node::{CollateNode, NullsOrder, OperationNode, OrderByItemNode};

/// Fluent construction of a single ORDER BY item.
#[derive(Debug, Clone, PartialEq)]
pub struct OrderByItemBuilder {
    node: OrderByItemNode,
}

impl OrderByItemBuilder {
    pub fn new(expression: OperationNode) -> Self {
        Self {
            node: OrderByItemNode {
                order_by: Box::new(expression),
                direction: None,
                nulls: None,
                collation: None,
            },
        }
    }
    pub fn asc(mut self) -> Self {
        self.node.direction = Some(Box::new(
            crate::node::RawNode {
                sql_fragments: vec!["asc".into()],
                parameters: Vec::new(),
            }
            .into(),
        ));
        self
    }
    pub fn desc(mut self) -> Self {
        self.node.direction = Some(Box::new(
            crate::node::RawNode {
                sql_fragments: vec!["desc".into()],
                parameters: Vec::new(),
            }
            .into(),
        ));
        self
    }
    pub fn nulls_first(mut self) -> Self {
        self.node.nulls = Some(NullsOrder::First);
        self
    }
    pub fn nulls_last(mut self) -> Self {
        self.node.nulls = Some(NullsOrder::Last);
        self
    }
    pub fn collate(mut self, collation: CollateNode) -> Self {
        self.node.collation = Some(collation);
        self
    }
    pub fn to_operation_node(&self) -> &OrderByItemNode {
        &self.node
    }
    pub fn into_operation_node(self) -> OrderByItemNode {
        self.node
    }
}
