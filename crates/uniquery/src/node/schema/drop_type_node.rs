//! Mirrors Kysely's `DropTypeNode`.

use crate::node::SchemableIdentifierNode;
use crate::node::identifier::walk_schemable_identifier;

use crate::node::OperationNode;

use crate::node::visitor::{OperationNodeVisitor, VisitControl};

#[derive(Debug, Clone, PartialEq)]
pub struct DropTypeNode {
    pub name: SchemableIdentifierNode,
    pub additional_names: Option<Vec<SchemableIdentifierNode>>,
    pub if_exists: Option<bool>,
    pub cascade: Option<bool>,
}

impl From<DropTypeNode> for OperationNode {
    fn from(node: DropTypeNode) -> Self {
        Self::DropTypeNode(node)
    }
}

pub(crate) fn walk_drop_type<V: OperationNodeVisitor + ?Sized>(
    visitor: &mut V,
    node: &DropTypeNode,
) -> VisitControl {
    match visitor.visit_drop_type(node) {
        VisitControl::Break => return VisitControl::Break,
        VisitControl::SkipChildren => return VisitControl::Continue,
        VisitControl::Continue => {}
    }
    if let VisitControl::Break = walk_schemable_identifier(visitor, &node.name) {
        return VisitControl::Break;
    }
    if let Some(children) = &node.additional_names {
        for child in children {
            if let VisitControl::Break = walk_schemable_identifier(visitor, child) {
                return VisitControl::Break;
            }
        }
    }
    VisitControl::Continue
}
