//! Mirrors Kysely's `CreateTypeNode`.

use crate::node::{
    OperationNode, SchemableIdentifierNode, ValueListNode,
    identifier::walk_schemable_identifier,
    value::walk_value_list,
    visitor::{OperationNodeVisitor, VisitControl},
};

#[derive(Debug, Clone, PartialEq)]
pub struct CreateTypeNode {
    pub name: SchemableIdentifierNode,
    pub enum_values: Option<ValueListNode>,
}

impl From<CreateTypeNode> for OperationNode {
    fn from(node: CreateTypeNode) -> Self {
        Self::CreateTypeNode(node)
    }
}

pub(crate) fn walk_create_type<V: OperationNodeVisitor + ?Sized>(
    visitor: &mut V,
    node: &CreateTypeNode,
) -> VisitControl {
    match visitor.visit_create_type(node) {
        VisitControl::Break => return VisitControl::Break,
        VisitControl::SkipChildren => return VisitControl::Continue,
        VisitControl::Continue => {}
    }
    if let VisitControl::Break = walk_schemable_identifier(visitor, &node.name) {
        return VisitControl::Break;
    }
    if let Some(child) = &node.enum_values
        && let VisitControl::Break = walk_value_list(visitor, child)
    {
        return VisitControl::Break;
    }
    VisitControl::Continue
}
