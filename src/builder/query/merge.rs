use crate::node::{
    JoinNode, MergeQueryNode, MergeTargetNode, OperationNode, ReturningNode, TableNode, WhenNode,
    WithNode,
};
#[derive(Debug, Clone, PartialEq)]
pub struct MergeQueryBuilder {
    node: MergeQueryNode,
}
impl MergeQueryBuilder {
    pub fn into(target: MergeTargetNode) -> Self {
        Self {
            node: MergeQueryNode {
                into: target,
                using: None,
                whens: None,
                with: None,
                top: None,
                returning: None,
                output: None,
                end_modifiers: None,
            },
        }
    }
    pub fn into_table(table: TableNode) -> Self {
        Self::into(MergeTargetNode::Table(table))
    }
    pub fn using(mut self, join: JoinNode) -> Self {
        self.node.using = Some(join);
        self
    }
    pub fn when(mut self, when: WhenNode) -> Self {
        self.node.whens.get_or_insert_with(Vec::new).push(when);
        self
    }
    pub fn when_many(mut self, whens: impl IntoIterator<Item = WhenNode>) -> Self {
        self.node.whens.get_or_insert_with(Vec::new).extend(whens);
        self
    }
    pub fn with(mut self, with: WithNode) -> Self {
        self.node.with = Some(with);
        self
    }
    pub fn returning(mut self, returning: ReturningNode) -> Self {
        self.node.returning = Some(returning);
        self
    }
    pub fn to_operation_node(&self) -> &MergeQueryNode {
        &self.node
    }
    pub fn into_operation_node(self) -> MergeQueryNode {
        self.node
    }
}
