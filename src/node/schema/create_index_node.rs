//! Mirrors Kysely's `CreateIndexNode`.

use crate::node::{
    IdentifierNode, OperationNode, RawNode, TableNode, WhereNode,
    visitor::{OperationNodeVisitor, OperationNodeWalk, VisitControl},
};

#[derive(Debug, Clone, PartialEq)]
pub struct CreateIndexNode {
    pub name: IdentifierNode,
    pub table: Option<TableNode>,
    pub columns: Option<Vec<OperationNode>>,
    pub unique: Option<bool>,
    pub using: Option<RawNode>,
    pub if_not_exists: Option<bool>,
    pub where_clause: Option<WhereNode>,
    pub nulls_not_distinct: Option<bool>,
}

impl From<CreateIndexNode> for OperationNode {
    fn from(node: CreateIndexNode) -> Self {
        Self::CreateIndexNode(node)
    }
}

impl OperationNodeWalk for CreateIndexNode {
    fn walk<V: OperationNodeVisitor + ?Sized>(&self, visitor: &mut V) -> VisitControl {
        match visitor.visit_create_index(self) {
            VisitControl::Break => return VisitControl::Break,
            VisitControl::SkipChildren => return VisitControl::Continue,
            VisitControl::Continue => {}
        }
        if let VisitControl::Break = OperationNodeWalk::walk(&self.name, visitor) {
            return VisitControl::Break;
        }
        if let Some(child) = &self.table
            && let VisitControl::Break = OperationNodeWalk::walk(child, visitor)
        {
            return VisitControl::Break;
        }
        if let Some(children) = &self.columns {
            for child in children {
                if let VisitControl::Break = OperationNodeWalk::walk(child, visitor) {
                    return VisitControl::Break;
                }
            }
        }
        if let Some(child) = &self.using
            && let VisitControl::Break = OperationNodeWalk::walk(child, visitor)
        {
            return VisitControl::Break;
        }
        if let Some(child) = &self.where_clause
            && let VisitControl::Break = OperationNodeWalk::walk(child, visitor)
        {
            return VisitControl::Break;
        }
        VisitControl::Continue
    }
}
