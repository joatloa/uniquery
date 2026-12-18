//! Mirrors Kysely's `ValuesItemNode` union type.

use crate::node::value::{walk_primitive_value_list, walk_value_list};
use crate::node::{PrimitiveValueListNode, ValueListNode};

use crate::node::visitor::{OperationNodeVisitor, VisitControl};

#[derive(Debug, Clone, PartialEq)]
#[allow(clippy::enum_variant_names, clippy::large_enum_variant)]
pub enum ValuesItemNode {
    ValueList(ValueListNode),
    PrimitiveValueList(PrimitiveValueListNode),
}

pub(crate) fn walk_values_item<V: OperationNodeVisitor + ?Sized>(
    visitor: &mut V,
    node: &ValuesItemNode,
) -> VisitControl {
    match node {
        ValuesItemNode::ValueList(child) => walk_value_list(visitor, child),
        ValuesItemNode::PrimitiveValueList(child) => walk_primitive_value_list(visitor, child),
    }
}
