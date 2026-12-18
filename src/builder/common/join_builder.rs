use crate::node::{JoinNode, JoinType, OnNode, OperationNode};

#[derive(Debug, Clone, PartialEq)]
pub struct JoinBuilder {
    node: JoinNode,
}
impl JoinBuilder {
    pub fn new(join_type: JoinType, table: OperationNode) -> Self {
        Self {
            node: JoinNode {
                join_type,
                table: Box::new(table),
                on: None,
            },
        }
    }
    pub fn on(mut self, condition: OperationNode) -> Self {
        self.node.on = Some(OnNode {
            on: Box::new(condition),
        });
        self
    }
    pub fn on_node(mut self, on: OnNode) -> Self {
        self.node.on = Some(on);
        self
    }
    pub fn to_operation_node(&self) -> &JoinNode {
        &self.node
    }
    pub fn into_operation_node(self) -> JoinNode {
        self.node
    }
}
