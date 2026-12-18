//! Mirrors Kysely's `AlterTypeNode`.

use crate::node::identifier::{walk_identifier, walk_schemable_identifier};
use crate::node::schema::{walk_add_value, walk_rename_value};
use crate::node::{AddValueNode, IdentifierNode, RenameValueNode, SchemableIdentifierNode};

use crate::node::OperationNode;

use crate::node::visitor::{OperationNodeVisitor, VisitControl};

#[derive(Debug, Clone, PartialEq)]
pub struct AlterTypeNode {
    pub name: SchemableIdentifierNode,
    pub add_value: Option<AddValueNode>,
    pub rename_to: Option<IdentifierNode>,
    pub rename_value: Option<RenameValueNode>,
    pub set_schema: Option<IdentifierNode>,
}

impl From<AlterTypeNode> for OperationNode {
    fn from(node: AlterTypeNode) -> Self {
        Self::AlterTypeNode(node)
    }
}

pub(crate) fn walk_alter_type<V: OperationNodeVisitor + ?Sized>(
    visitor: &mut V,
    node: &AlterTypeNode,
) -> VisitControl {
    match visitor.visit_alter_type(node) {
        VisitControl::Break => return VisitControl::Break,
        VisitControl::SkipChildren => return VisitControl::Continue,
        VisitControl::Continue => {}
    }
    if let VisitControl::Break = walk_schemable_identifier(visitor, &node.name) {
        return VisitControl::Break;
    }
    if let Some(child) = &node.add_value
        && let VisitControl::Break = walk_add_value(visitor, child)
    {
        return VisitControl::Break;
    }
    if let Some(child) = &node.rename_to
        && let VisitControl::Break = walk_identifier(visitor, child)
    {
        return VisitControl::Break;
    }
    if let Some(child) = &node.rename_value
        && let VisitControl::Break = walk_rename_value(visitor, child)
    {
        return VisitControl::Break;
    }
    if let Some(child) = &node.set_schema
        && let VisitControl::Break = walk_identifier(visitor, child)
    {
        return VisitControl::Break;
    }
    VisitControl::Continue
}
