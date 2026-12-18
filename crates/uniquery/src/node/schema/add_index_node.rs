//! Mirrors Kysely's `AddIndexNode`.

use crate::node::OperationNode;
use crate::node::common::walk_raw;
use crate::node::identifier::walk_identifier;
use crate::node::{IdentifierNode, RawNode};

use crate::node::visitor::walk_operation_node_at;
use crate::node::visitor::{OperationNodeVisitor, VisitControl};

#[derive(Debug, Clone, PartialEq)]
pub struct AddIndexNode {
    pub name: IdentifierNode,
    pub columns: Option<Vec<OperationNode>>,
    pub unique: Option<bool>,
    pub using: Option<RawNode>,
    pub if_not_exists: Option<bool>,
}

impl From<AddIndexNode> for OperationNode {
    fn from(node: AddIndexNode) -> Self {
        Self::AddIndexNode(node)
    }
}

pub(crate) fn walk_add_index<V: OperationNodeVisitor + ?Sized>(
    visitor: &mut V,
    node: &AddIndexNode,
) -> VisitControl {
    match visitor.visit_add_index(node) {
        VisitControl::Break => return VisitControl::Break,
        VisitControl::SkipChildren => return VisitControl::Continue,
        VisitControl::Continue => {}
    }
    if let VisitControl::Break = walk_identifier(visitor, &node.name) {
        return VisitControl::Break;
    }
    if let Some(children) = &node.columns {
        for child in children {
            if let VisitControl::Break = walk_operation_node_at(visitor, child) {
                return VisitControl::Break;
            }
        }
    }
    if let Some(child) = &node.using
        && let VisitControl::Break = walk_raw(visitor, child)
    {
        return VisitControl::Break;
    }
    VisitControl::Continue
}
