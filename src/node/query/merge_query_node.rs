//! Mirrors Kysely's `MergeQueryNode`.

use crate::node::{
    ExplainNode, JoinNode, MergeTargetNode, OperationNode, OutputNode, ReturningNode, TopNode,
    WhenNode, WithNode,
    visitor::{OperationNodeVisitor, OperationNodeWalk, VisitControl},
};

// -------------------- Merge Query Node --------------------

#[derive(Debug, Clone, PartialEq)]
pub struct MergeQueryNode {
    pub into: MergeTargetNode,
    pub using: Option<JoinNode>,
    pub whens: Option<Vec<WhenNode>>,
    pub with: Option<WithNode>,
    pub top: Option<TopNode>,
    pub returning: Option<ReturningNode>,
    pub output: Option<OutputNode>,
    pub explain: Option<ExplainNode>,
    pub end_modifiers: Option<Vec<OperationNode>>,
}

impl From<MergeQueryNode> for OperationNode {
    fn from(node: MergeQueryNode) -> Self {
        Self::MergeQueryNode(node)
    }
}

// -------------------- Traversal --------------------

impl OperationNodeWalk for MergeQueryNode {
    fn walk<V: OperationNodeVisitor + ?Sized>(&self, visitor: &mut V) -> VisitControl {
        match visitor.visit_merge_query(self) {
            VisitControl::Break => return VisitControl::Break,
            VisitControl::SkipChildren => return VisitControl::Continue,
            VisitControl::Continue => {}
        }
        if let VisitControl::Break = OperationNodeWalk::walk(&self.into, visitor) {
            return VisitControl::Break;
        }
        if let Some(child) = &self.using
            && let VisitControl::Break = OperationNodeWalk::walk(child, visitor)
        {
            return VisitControl::Break;
        }
        if let Some(children) = &self.whens {
            for child in children {
                if let VisitControl::Break = OperationNodeWalk::walk(child, visitor) {
                    return VisitControl::Break;
                }
            }
        }
        if let Some(child) = &self.with
            && let VisitControl::Break = OperationNodeWalk::walk(child, visitor)
        {
            return VisitControl::Break;
        }
        if let Some(child) = &self.top
            && let VisitControl::Break = OperationNodeWalk::walk(child, visitor)
        {
            return VisitControl::Break;
        }
        if let Some(child) = &self.returning
            && let VisitControl::Break = OperationNodeWalk::walk(child, visitor)
        {
            return VisitControl::Break;
        }
        if let Some(child) = &self.output
            && let VisitControl::Break = OperationNodeWalk::walk(child, visitor)
        {
            return VisitControl::Break;
        }
        if let Some(child) = &self.explain
            && let VisitControl::Break = OperationNodeWalk::walk(child, visitor)
        {
            return VisitControl::Break;
        }
        if let Some(children) = &self.end_modifiers {
            for child in children {
                if let VisitControl::Break = OperationNodeWalk::walk(child, visitor) {
                    return VisitControl::Break;
                }
            }
        }
        VisitControl::Continue
    }
}
