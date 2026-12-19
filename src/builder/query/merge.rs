use crate::node::*;
#[derive(Debug, Clone, PartialEq)]
pub struct MergeQueryBuilder {
    node: MergeQueryNode,
}
impl MergeQueryBuilder {
    pub fn into(target: impl Into<MergeTargetNode>) -> Self {
        Self {
            node: MergeQueryNode {
                into: target.into(),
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
    pub fn into_table(table: impl Into<TableNode>) -> Self {
        Self::into(MergeTargetNode::Table(table.into()))
    }
    pub fn using(mut self, join: impl Into<JoinNode>) -> Self {
        self.node.using = Some(join.into());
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
    pub fn with(mut self, with: impl Into<WithNode>) -> Self {
        self.node.with = Some(with.into());
        self
    }
    pub fn returning(mut self, returning: impl Into<ReturningNode>) -> Self {
        self.node.returning = Some(returning.into());
        self
    }
    pub fn returning_many<I, S>(mut self, selections: I) -> Self
    where
        I: IntoIterator<Item = S>,
        S: Into<SelectionNode>,
    {
        self.node.returning = Some(ReturningNode {
            selections: selections.into_iter().map(Into::into).collect(),
        });
        self
    }
    pub fn to_operation_node(&self) -> &MergeQueryNode {
        &self.node
    }
    pub fn into_operation_node(self) -> MergeQueryNode {
        self.node
    }
}

impl From<MergeQueryBuilder> for OperationNode {
    fn from(builder: MergeQueryBuilder) -> Self {
        builder.into_operation_node().into()
    }
}
