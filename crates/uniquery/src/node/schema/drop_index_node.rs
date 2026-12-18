//! Mirrors Kysely's `DropIndexNode`.

use crate::node::identifier::walk_schemable_identifier;
use crate::node::reference::walk_table;
use crate::node::{SchemableIdentifierNode, TableNode};

use crate::node::OperationNode;

use crate::node::visitor::{OperationNodeVisitor, VisitControl};

#[derive(Debug, Clone, PartialEq)]
pub struct DropIndexNode {
    pub name: SchemableIdentifierNode,
    pub table: Option<TableNode>,
    pub if_exists: Option<bool>,
    pub cascade: Option<bool>,
}

impl From<DropIndexNode> for OperationNode {
    fn from(node: DropIndexNode) -> Self {
        Self::DropIndexNode(node)
    }
}

pub(crate) fn walk_drop_index<V: OperationNodeVisitor + ?Sized>(
    visitor: &mut V,
    node: &DropIndexNode,
) -> VisitControl {
    match visitor.visit_drop_index(node) {
        VisitControl::Break => return VisitControl::Break,
        VisitControl::SkipChildren => return VisitControl::Continue,
        VisitControl::Continue => {}
    }
    if let VisitControl::Break = walk_schemable_identifier(visitor, &node.name) {
        return VisitControl::Break;
    }
    if let Some(child) = &node.table
        && let VisitControl::Break = walk_table(visitor, child)
    {
        return VisitControl::Break;
    }
    VisitControl::Continue
}
