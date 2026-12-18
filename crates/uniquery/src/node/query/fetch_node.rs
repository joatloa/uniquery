//! Mirrors Kysely's `FetchNode`.

use crate::node::value::walk_value;
use crate::node::{FetchModifier, ValueNode};

use crate::node::OperationNode;

use crate::node::visitor::{OperationNodeVisitor, VisitControl};

#[derive(Debug, Clone, PartialEq)]
pub struct FetchNode {
    pub row_count: ValueNode,
    pub modifier: FetchModifier,
}

impl From<FetchNode> for OperationNode {
    fn from(node: FetchNode) -> Self {
        Self::FetchNode(node)
    }
}

pub(crate) fn walk_fetch<V: OperationNodeVisitor + ?Sized>(
    visitor: &mut V,
    node: &FetchNode,
) -> VisitControl {
    match visitor.visit_fetch(node) {
        VisitControl::Break => return VisitControl::Break,
        VisitControl::SkipChildren => return VisitControl::Continue,
        VisitControl::Continue => {}
    }
    if let VisitControl::Break = walk_value(visitor, &node.row_count) {
        return VisitControl::Break;
    }
    VisitControl::Continue
}
