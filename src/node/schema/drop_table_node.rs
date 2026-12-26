//! Mirrors Kysely's `DropTableNode`.

use crate::node::{
    OperationNode, TableNode,
    visitor::{OperationNodeVisitor, OperationNodeWalk, VisitControl},
};

#[derive(Debug, Clone, PartialEq)]
pub struct DropTableNode {
    pub table: TableNode,
    pub if_exists: Option<bool>,
    pub cascade: Option<bool>,
    pub temporary: Option<bool>,
}

impl From<DropTableNode> for OperationNode {
    fn from(node: DropTableNode) -> Self {
        Self::DropTableNode(node)
    }
}

impl OperationNodeWalk for DropTableNode {
    fn walk<V: OperationNodeVisitor + ?Sized>(&self, visitor: &mut V) -> VisitControl {
        match visitor.visit_drop_table(self) {
            VisitControl::Break => return VisitControl::Break,
            VisitControl::SkipChildren => return VisitControl::Continue,
            VisitControl::Continue => {}
        }
        if let VisitControl::Break = OperationNodeWalk::walk(&self.table, visitor) {
            return VisitControl::Break;
        }
        VisitControl::Continue
    }
}
