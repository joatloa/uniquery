//! Mirrors Kysely's `AlterTableNode`.

use crate::node::{
    AlterTableColumnAlterationNode, IdentifierNode, OperationNode, RenameConstraintNode, TableNode,
    visitor::{OperationNodeVisitor, OperationNodeWalk, VisitControl},
};

#[derive(Debug, Clone, PartialEq)]
pub struct AlterTableNode {
    pub table: TableNode,
    pub rename_to: Option<TableNode>,
    pub set_schema: Option<IdentifierNode>,
    pub column_alterations: Option<Vec<AlterTableColumnAlterationNode>>,
    pub rename_constraint: Option<RenameConstraintNode>,
}

impl From<AlterTableNode> for OperationNode {
    fn from(node: AlterTableNode) -> Self {
        Self::AlterTableNode(node)
    }
}

impl OperationNodeWalk for AlterTableNode {
    fn walk<V: OperationNodeVisitor + ?Sized>(&self, visitor: &mut V) -> VisitControl {
        match visitor.visit_alter_table(self) {
            VisitControl::Break => return VisitControl::Break,
            VisitControl::SkipChildren => return VisitControl::Continue,
            VisitControl::Continue => {}
        }
        if let VisitControl::Break = OperationNodeWalk::walk(&self.table, visitor) {
            return VisitControl::Break;
        }
        if let Some(child) = &self.rename_to
            && let VisitControl::Break = OperationNodeWalk::walk(child, visitor)
        {
            return VisitControl::Break;
        }
        if let Some(child) = &self.set_schema
            && let VisitControl::Break = OperationNodeWalk::walk(child, visitor)
        {
            return VisitControl::Break;
        }
        if let Some(children) = &self.column_alterations {
            for child in children {
                if let VisitControl::Break = OperationNodeWalk::walk(child, visitor) {
                    return VisitControl::Break;
                }
            }
        }
        if let Some(child) = &self.rename_constraint
            && let VisitControl::Break = OperationNodeWalk::walk(child, visitor)
        {
            return VisitControl::Break;
        }
        VisitControl::Continue
    }
}
