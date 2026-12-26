//! Mirrors Kysely's `ReferenceColumnNode` union type.

use crate::node::{
    ColumnNode, SelectAllNode,
    visitor::{OperationNodeVisitor, OperationNodeWalk, VisitControl},
};

#[derive(Debug, Clone, PartialEq)]
#[allow(clippy::enum_variant_names, clippy::large_enum_variant)]
pub enum ReferenceColumnNode {
    Column(ColumnNode),
    SelectAll(SelectAllNode),
}

impl OperationNodeWalk for ReferenceColumnNode {
    fn walk<V: OperationNodeVisitor + ?Sized>(&self, visitor: &mut V) -> VisitControl {
        match self {
            ReferenceColumnNode::Column(child) => OperationNodeWalk::walk(child, visitor),
            ReferenceColumnNode::SelectAll(child) => OperationNodeWalk::walk(child, visitor),
        }
    }
}
