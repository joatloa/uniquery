//! Mirrors Kysely's `ConstraintNode` union type.

use crate::node::{
    CheckConstraintNode, ForeignKeyConstraintNode, PrimaryKeyConstraintNode, UniqueConstraintNode,
    visitor::{OperationNodeVisitor, OperationNodeWalk, VisitControl},
};

#[derive(Debug, Clone, PartialEq)]
#[allow(clippy::enum_variant_names, clippy::large_enum_variant)]
pub enum ConstraintNode {
    PrimaryKey(PrimaryKeyConstraintNode),
    Unique(UniqueConstraintNode),
    Check(CheckConstraintNode),
    ForeignKey(ForeignKeyConstraintNode),
}

impl OperationNodeWalk for ConstraintNode {
    fn walk<V: OperationNodeVisitor + ?Sized>(&self, visitor: &mut V) -> VisitControl {
        match self {
            ConstraintNode::PrimaryKey(child) => OperationNodeWalk::walk(child, visitor),
            ConstraintNode::Unique(child) => OperationNodeWalk::walk(child, visitor),
            ConstraintNode::Check(child) => OperationNodeWalk::walk(child, visitor),
            ConstraintNode::ForeignKey(child) => OperationNodeWalk::walk(child, visitor),
        }
    }
}
