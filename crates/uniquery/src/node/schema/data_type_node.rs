//! Mirrors Kysely's `DataTypeNode`.

use crate::node::ColumnDataType;

use crate::node::OperationNode;

use crate::node::visitor::{OperationNodeVisitor, VisitControl};

#[derive(Debug, Clone, PartialEq)]
pub struct DataTypeNode {
    pub data_type: ColumnDataType,
}

impl From<DataTypeNode> for OperationNode {
    fn from(node: DataTypeNode) -> Self {
        Self::DataTypeNode(node)
    }
}

pub(crate) fn walk_data_type<V: OperationNodeVisitor + ?Sized>(
    visitor: &mut V,
    node: &DataTypeNode,
) -> VisitControl {
    match visitor.visit_data_type(node) {
        VisitControl::Break => return VisitControl::Break,
        VisitControl::SkipChildren => return VisitControl::Continue,
        VisitControl::Continue => {}
    }
    VisitControl::Continue
}
