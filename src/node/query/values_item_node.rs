//! Mirrors Kysely's `ValuesItemNode` union type.

use crate::node::{
    PrimitiveValueListNode, ValueListNode,
    visitor::{OperationNodeVisitor, OperationNodeWalk, VisitControl},
};

#[derive(Debug, Clone, PartialEq)]
#[allow(clippy::enum_variant_names, clippy::large_enum_variant)]
pub enum ValuesItemNode {
    ValueList(ValueListNode),
    PrimitiveValueList(PrimitiveValueListNode),
}

impl OperationNodeWalk for ValuesItemNode {
    fn walk<V: OperationNodeVisitor + ?Sized>(&self, visitor: &mut V) -> VisitControl {
        match self {
            ValuesItemNode::ValueList(child) => OperationNodeWalk::walk(child, visitor),
            ValuesItemNode::PrimitiveValueList(child) => OperationNodeWalk::walk(child, visitor),
        }
    }
}
