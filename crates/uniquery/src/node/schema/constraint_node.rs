//! Mirrors Kysely's `ConstraintNode` union type.

use crate::node::schema::{
    walk_check_constraint, walk_foreign_key_constraint, walk_primary_key_constraint,
    walk_unique_constraint,
};
use crate::node::{
    CheckConstraintNode, ForeignKeyConstraintNode, PrimaryKeyConstraintNode, UniqueConstraintNode,
};

use crate::node::visitor::{OperationNodeVisitor, VisitControl};

#[derive(Debug, Clone, PartialEq)]
#[allow(clippy::enum_variant_names, clippy::large_enum_variant)]
pub enum ConstraintNode {
    PrimaryKey(PrimaryKeyConstraintNode),
    Unique(UniqueConstraintNode),
    Check(CheckConstraintNode),
    ForeignKey(ForeignKeyConstraintNode),
}

pub(crate) fn walk_constraint<V: OperationNodeVisitor + ?Sized>(
    visitor: &mut V,
    node: &ConstraintNode,
) -> VisitControl {
    match node {
        ConstraintNode::PrimaryKey(child) => walk_primary_key_constraint(visitor, child),
        ConstraintNode::Unique(child) => walk_unique_constraint(visitor, child),
        ConstraintNode::Check(child) => walk_check_constraint(visitor, child),
        ConstraintNode::ForeignKey(child) => walk_foreign_key_constraint(visitor, child),
    }
}
