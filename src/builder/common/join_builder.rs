use crate::node::*;

#[derive(Debug, Clone, PartialEq)]
pub struct JoinBuilder {
    node: JoinNode,
}
impl JoinBuilder {
    pub fn new(join_type: JoinType, table: impl Into<TableNode>) -> Self {
        Self {
            node: JoinNode {
                join_type,
                table: Box::new(table.into().into()),
                on: None,
            },
        }
    }
    pub fn new_node(join_type: JoinType, table: impl Into<OperationNode>) -> Self {
        Self {
            node: JoinNode {
                join_type,
                table: Box::new(table.into()),
                on: None,
            },
        }
    }
    pub fn on(mut self, condition: impl Into<OperationNode>) -> Self {
        self.node.on = Some(OnNode {
            on: Box::new(condition.into()),
        });
        self
    }
    pub fn on_compare(
        self,
        left: impl Into<ReferenceNode>,
        operator: Operator,
        right: impl Into<ValueNode>,
    ) -> Self {
        let condition = BinaryOperationNode {
            left_operand: Box::new(left.into().into()),
            operator: Box::new(OperatorNode { operator }.into()),
            right_operand: Box::new(right.into().into()),
        };
        self.on(condition)
    }
    pub fn on_ref(
        self,
        left: impl Into<ReferenceNode>,
        operator: Operator,
        right: impl Into<ReferenceNode>,
    ) -> Self {
        let condition = BinaryOperationNode {
            left_operand: Box::new(left.into().into()),
            operator: Box::new(OperatorNode { operator }.into()),
            right_operand: Box::new(right.into().into()),
        };
        self.on(condition)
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

impl From<JoinBuilder> for JoinNode {
    fn from(builder: JoinBuilder) -> Self {
        builder.into_operation_node()
    }
}
