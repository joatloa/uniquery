//! Mirrors Kysely's `AlterColumnNode`.

use crate::node::{
    ColumnNode, OperationNode, RawNode,
    visitor::{OperationNodeVisitor, OperationNodeWalk, VisitControl},
};

#[derive(Debug, Clone, PartialEq)]
pub struct AlterColumnNode {
    pub column: ColumnNode,
    pub data_type: Option<Box<OperationNode>>,
    pub data_type_expression: Option<RawNode>,
    pub set_default: Option<Box<OperationNode>>,
    pub drop_default: bool,
    pub set_not_null: bool,
    pub drop_not_null: bool,
}

impl From<AlterColumnNode> for OperationNode {
    fn from(node: AlterColumnNode) -> Self {
        Self::AlterColumnNode(node)
    }
}

impl OperationNodeWalk for AlterColumnNode {
    fn walk<V: OperationNodeVisitor + ?Sized>(&self, visitor: &mut V) -> VisitControl {
        match visitor.visit_alter_column(self) {
            VisitControl::Break => return VisitControl::Break,
            VisitControl::SkipChildren => return VisitControl::Continue,
            VisitControl::Continue => {}
        }
        if let VisitControl::Break = OperationNodeWalk::walk(&self.column, visitor) {
            return VisitControl::Break;
        }
        if let Some(child) = &self.data_type
            && let VisitControl::Break = OperationNodeWalk::walk(child.as_ref(), visitor)
        {
            return VisitControl::Break;
        }
        if let Some(child) = &self.data_type_expression
            && let VisitControl::Break = OperationNodeWalk::walk(child, visitor)
        {
            return VisitControl::Break;
        }
        if let Some(child) = &self.set_default
            && let VisitControl::Break = OperationNodeWalk::walk(child.as_ref(), visitor)
        {
            return VisitControl::Break;
        }
        VisitControl::Continue
    }
}
