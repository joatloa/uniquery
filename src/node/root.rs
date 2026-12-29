//! Root-operation-node classification.
//!
//! Kysely's `RootOperationNode` union contains 19 node kinds: the five query
//! roots, thirteen schema-operation roots, and `RawNode`. This module mirrors
//! that classification without introducing a wrapper enum around all queries.

use super::OperationNode;

// -------------------- Root Kind --------------------

/// The 19 operation-node kinds accepted at the root of a compiled query.
#[allow(clippy::enum_variant_names)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum RootKind {
    SelectQueryNode,
    InsertQueryNode,
    UpdateQueryNode,
    DeleteQueryNode,
    MergeQueryNode,
    CreateTableNode,
    CreateIndexNode,
    CreateSchemaNode,
    CreateViewNode,
    RefreshMaterializedViewNode,
    DropTableNode,
    DropIndexNode,
    DropSchemaNode,
    DropViewNode,
    AlterTableNode,
    CreateTypeNode,
    DropTypeNode,
    AlterTypeNode,
    RawNode,
}

impl RootKind {
    /// All root kinds in Kysely's `RootOperationNode` order.
    pub const ALL: [Self; 19] = [
        Self::SelectQueryNode,
        Self::InsertQueryNode,
        Self::UpdateQueryNode,
        Self::DeleteQueryNode,
        Self::MergeQueryNode,
        Self::CreateTableNode,
        Self::CreateIndexNode,
        Self::CreateSchemaNode,
        Self::CreateViewNode,
        Self::RefreshMaterializedViewNode,
        Self::DropTableNode,
        Self::DropIndexNode,
        Self::DropSchemaNode,
        Self::DropViewNode,
        Self::AlterTableNode,
        Self::CreateTypeNode,
        Self::DropTypeNode,
        Self::AlterTypeNode,
        Self::RawNode,
    ];

    /// Returns the Kysely `OperationNodeKind` string for this root kind.
    pub fn as_str(self) -> &'static str {
        match self {
            Self::SelectQueryNode => "SelectQueryNode",
            Self::InsertQueryNode => "InsertQueryNode",
            Self::UpdateQueryNode => "UpdateQueryNode",
            Self::DeleteQueryNode => "DeleteQueryNode",
            Self::MergeQueryNode => "MergeQueryNode",
            Self::CreateTableNode => "CreateTableNode",
            Self::CreateIndexNode => "CreateIndexNode",
            Self::CreateSchemaNode => "CreateSchemaNode",
            Self::CreateViewNode => "CreateViewNode",
            Self::RefreshMaterializedViewNode => "RefreshMaterializedViewNode",
            Self::DropTableNode => "DropTableNode",
            Self::DropIndexNode => "DropIndexNode",
            Self::DropSchemaNode => "DropSchemaNode",
            Self::DropViewNode => "DropViewNode",
            Self::AlterTableNode => "AlterTableNode",
            Self::CreateTypeNode => "CreateTypeNode",
            Self::DropTypeNode => "DropTypeNode",
            Self::AlterTypeNode => "AlterTypeNode",
            Self::RawNode => "RawNode",
        }
    }

    /// Classifies `node` as a root, or returns `None` for non-root nodes.
    pub fn from_operation_node(node: &OperationNode) -> Option<Self> {
        match node {
            OperationNode::SelectQueryNode(_) => Some(Self::SelectQueryNode),
            OperationNode::InsertQueryNode(_) => Some(Self::InsertQueryNode),
            OperationNode::UpdateQueryNode(_) => Some(Self::UpdateQueryNode),
            OperationNode::DeleteQueryNode(_) => Some(Self::DeleteQueryNode),
            OperationNode::MergeQueryNode(_) => Some(Self::MergeQueryNode),
            OperationNode::CreateTableNode(_) => Some(Self::CreateTableNode),
            OperationNode::CreateIndexNode(_) => Some(Self::CreateIndexNode),
            OperationNode::CreateSchemaNode(_) => Some(Self::CreateSchemaNode),
            OperationNode::CreateViewNode(_) => Some(Self::CreateViewNode),
            OperationNode::RefreshMaterializedViewNode(_) => {
                Some(Self::RefreshMaterializedViewNode)
            }
            OperationNode::DropTableNode(_) => Some(Self::DropTableNode),
            OperationNode::DropIndexNode(_) => Some(Self::DropIndexNode),
            OperationNode::DropSchemaNode(_) => Some(Self::DropSchemaNode),
            OperationNode::DropViewNode(_) => Some(Self::DropViewNode),
            OperationNode::AlterTableNode(_) => Some(Self::AlterTableNode),
            OperationNode::CreateTypeNode(_) => Some(Self::CreateTypeNode),
            OperationNode::DropTypeNode(_) => Some(Self::DropTypeNode),
            OperationNode::AlterTypeNode(_) => Some(Self::AlterTypeNode),
            OperationNode::RawNode(_) => Some(Self::RawNode),
            _ => None,
        }
    }
}

// -------------------- Root Detection --------------------

impl OperationNode {
    /// Returns this node's root classification, if it is a root node.
    pub fn root_kind(&self) -> Option<RootKind> {
        RootKind::from_operation_node(self)
    }

    /// Returns `true` for the 19 `RootOperationNode` kinds.
    pub fn is_root_operation_node(&self) -> bool {
        self.root_kind().is_some()
    }

    /// Returns `true` for the five query roots.
    ///
    /// This is the Rust equivalent of Kysely's `QueryNode.is` predicate. It is
    /// deliberately a predicate rather than a separate wrapper enum.
    pub fn is_query_node(&self) -> bool {
        matches!(
            self,
            Self::SelectQueryNode(_)
                | Self::InsertQueryNode(_)
                | Self::UpdateQueryNode(_)
                | Self::DeleteQueryNode(_)
                | Self::MergeQueryNode(_)
        )
    }
}
