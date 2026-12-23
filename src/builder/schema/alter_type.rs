use super::shared::{ident, immediate, schemable};
use crate::node::{AddValueNode, AlterTypeNode, OperationNode, RenameValueNode};

/// Builds `ALTER TYPE` operations.
#[derive(Debug, Clone, PartialEq)]
pub struct AlterType {
    node: AlterTypeNode,
}

impl AlterType {
    /// Starts altering a type.
    pub fn new(name: impl AsRef<str>) -> Self {
        Self {
            node: AlterTypeNode {
                name: schemable(name),
                add_value: None,
                rename_to: None,
                rename_value: None,
                set_schema: None,
            },
        }
    }

    /// Adds an enum value.
    pub fn add_value(mut self, value: impl Into<String>) -> Self {
        self.node.add_value = Some(AddValueNode {
            value: immediate(value),
            if_not_exists: None,
            neighbor_value: None,
            is_before: None,
        });
        self
    }

    /// Adds an enum value before the named value.
    pub fn add_value_before(
        mut self,
        value: impl Into<String>,
        neighbor: impl Into<String>,
    ) -> Self {
        self.node.add_value = Some(AddValueNode {
            value: immediate(value),
            if_not_exists: None,
            neighbor_value: Some(immediate(neighbor)),
            is_before: Some(true),
        });
        self
    }

    /// Adds an enum value after the named value.
    pub fn add_value_after(
        mut self,
        value: impl Into<String>,
        neighbor: impl Into<String>,
    ) -> Self {
        self.node.add_value = Some(AddValueNode {
            value: immediate(value),
            if_not_exists: None,
            neighbor_value: Some(immediate(neighbor)),
            is_before: Some(false),
        });
        self
    }

    /// Renames the type.
    pub fn rename_to(mut self, name: impl Into<String>) -> Self {
        self.node.rename_to = Some(ident(name));
        self
    }

    /// Renames an enum value.
    pub fn rename_value(mut self, old: impl Into<String>, new: impl Into<String>) -> Self {
        self.node.rename_value = Some(RenameValueNode {
            old_value: immediate(old),
            new_value: immediate(new),
        });
        self
    }

    /// Moves the type to another schema.
    pub fn set_schema(mut self, schema: impl Into<String>) -> Self {
        self.node.set_schema = Some(ident(schema));
        self
    }

    /// Returns the finished operation node.
    pub fn build(self) -> AlterTypeNode {
        self.node
    }
}

impl From<AlterType> for OperationNode {
    fn from(builder: AlterType) -> Self {
        builder.node.into()
    }
}
