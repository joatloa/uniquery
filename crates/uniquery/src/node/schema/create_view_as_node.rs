//! Mirrors Kysely's `CreateViewAsNode` union type.

use crate::node::common::walk_raw;
use crate::node::query::walk_select_query;
use crate::node::{RawNode, SelectQueryNode};

use crate::node::visitor::{OperationNodeVisitor, VisitControl};

#[derive(Debug, Clone, PartialEq)]
#[allow(clippy::enum_variant_names, clippy::large_enum_variant)]
pub enum CreateViewAsNode {
    SelectQuery(SelectQueryNode),
    Raw(RawNode),
}

pub(crate) fn walk_create_view_as<V: OperationNodeVisitor + ?Sized>(
    visitor: &mut V,
    node: &CreateViewAsNode,
) -> VisitControl {
    match node {
        CreateViewAsNode::SelectQuery(child) => walk_select_query(visitor, child),
        CreateViewAsNode::Raw(child) => walk_raw(visitor, child),
    }
}
