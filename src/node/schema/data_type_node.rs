//! Mirrors Kysely's `DataTypeNode`.

use crate::node::{
    ColumnDataType, OperationNode,
    visitor::{OperationNodeVisitor, OperationNodeWalk, VisitControl},
};

#[derive(Debug, Clone, PartialEq)]
pub struct DataTypeNode {
    pub data_type: ColumnDataType,
}

impl From<DataTypeNode> for OperationNode {
    fn from(node: DataTypeNode) -> Self {
        Self::DataTypeNode(node)
    }
}

impl OperationNodeWalk for DataTypeNode {
    fn walk<V: OperationNodeVisitor + ?Sized>(&self, visitor: &mut V) -> VisitControl {
        match visitor.visit_data_type(self) {
            VisitControl::Break => return VisitControl::Break,
            VisitControl::SkipChildren => return VisitControl::Continue,
            VisitControl::Continue => {}
        }
        VisitControl::Continue
    }
}
