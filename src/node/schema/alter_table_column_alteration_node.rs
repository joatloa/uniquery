//! Mirrors Kysely's `AlterTableColumnAlterationNode` union type.

use crate::node::{
    AddColumnNode, AddConstraintNode, AddIndexNode, AlterColumnNode, DropColumnNode,
    DropConstraintNode, DropIndexNode, ModifyColumnNode, RenameColumnNode,
    visitor::{OperationNodeVisitor, OperationNodeWalk, VisitControl},
};

#[derive(Debug, Clone, PartialEq)]
#[allow(clippy::enum_variant_names, clippy::large_enum_variant)]
pub enum AlterTableColumnAlterationNode {
    RenameColumn(RenameColumnNode),
    AddColumn(AddColumnNode),
    DropColumn(DropColumnNode),
    AlterColumn(AlterColumnNode),
    ModifyColumn(ModifyColumnNode),
    AddConstraint(AddConstraintNode),
    DropConstraint(DropConstraintNode),
    AddIndex(AddIndexNode),
    DropIndex(DropIndexNode),
}

impl OperationNodeWalk for AlterTableColumnAlterationNode {
    fn walk<V: OperationNodeVisitor + ?Sized>(&self, visitor: &mut V) -> VisitControl {
        match self {
            AlterTableColumnAlterationNode::RenameColumn(child) => {
                OperationNodeWalk::walk(child, visitor)
            }
            AlterTableColumnAlterationNode::AddColumn(child) => {
                OperationNodeWalk::walk(child, visitor)
            }
            AlterTableColumnAlterationNode::DropColumn(child) => {
                OperationNodeWalk::walk(child, visitor)
            }
            AlterTableColumnAlterationNode::AlterColumn(child) => {
                OperationNodeWalk::walk(child, visitor)
            }
            AlterTableColumnAlterationNode::ModifyColumn(child) => {
                OperationNodeWalk::walk(child, visitor)
            }
            AlterTableColumnAlterationNode::AddConstraint(child) => {
                OperationNodeWalk::walk(child, visitor)
            }
            AlterTableColumnAlterationNode::DropConstraint(child) => {
                OperationNodeWalk::walk(child, visitor)
            }
            AlterTableColumnAlterationNode::AddIndex(child) => {
                OperationNodeWalk::walk(child, visitor)
            }
            AlterTableColumnAlterationNode::DropIndex(child) => {
                OperationNodeWalk::walk(child, visitor)
            }
        }
    }
}
