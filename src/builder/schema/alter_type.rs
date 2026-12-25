use super::shared::{ident, immediate, schemable};
use crate::node::{AddValueNode, AlterTypeNode, OperationNode, RenameValueNode};

// -------------------- Alter Type --------------------

/// Starts an `ALTER TYPE`. Choose exactly one change.
#[must_use = "choose a change"]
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

    // ----- Values

    /// Adds an enum value.
    pub fn add_value(mut self, value: impl Into<String>) -> AlterTypeStatement {
        self.node.add_value = Some(AddValueNode {
            value: immediate(value),
            if_not_exists: None,
            neighbor_value: None,
            is_before: None,
        });
        AlterTypeStatement { node: self.node }
    }

    /// Adds an enum value before the named value.
    pub fn add_value_before(
        mut self,
        value: impl Into<String>,
        neighbor: impl Into<String>,
    ) -> AlterTypeStatement {
        self.node.add_value = Some(AddValueNode {
            value: immediate(value),
            if_not_exists: None,
            neighbor_value: Some(immediate(neighbor)),
            is_before: Some(true),
        });
        AlterTypeStatement { node: self.node }
    }

    /// Adds an enum value after the named value.
    pub fn add_value_after(
        mut self,
        value: impl Into<String>,
        neighbor: impl Into<String>,
    ) -> AlterTypeStatement {
        self.node.add_value = Some(AddValueNode {
            value: immediate(value),
            if_not_exists: None,
            neighbor_value: Some(immediate(neighbor)),
            is_before: Some(false),
        });
        AlterTypeStatement { node: self.node }
    }

    // ----- Renaming and Moving

    /// Renames an enum value.
    pub fn rename_value(
        mut self,
        old: impl Into<String>,
        new: impl Into<String>,
    ) -> AlterTypeStatement {
        self.node.rename_value = Some(RenameValueNode {
            old_value: immediate(old),
            new_value: immediate(new),
        });
        AlterTypeStatement { node: self.node }
    }

    /// Renames the type.
    pub fn rename_to(mut self, name: impl Into<String>) -> AlterTypeStatement {
        self.node.rename_to = Some(ident(name));
        AlterTypeStatement { node: self.node }
    }

    /// Moves the type to another schema.
    pub fn set_schema(mut self, schema: impl Into<String>) -> AlterTypeStatement {
        self.node.set_schema = Some(ident(schema));
        AlterTypeStatement { node: self.node }
    }
}

// -------------------- Alter Type Statement --------------------

/// A complete `ALTER TYPE` statement.
#[derive(Debug, Clone, PartialEq)]
pub struct AlterTypeStatement {
    node: AlterTypeNode,
}

impl AlterTypeStatement {
    /// `ADD VALUE IF NOT EXISTS`. On other changes the query does not compile.
    pub fn if_not_exists(mut self) -> Self {
        match self.node.add_value.as_mut() {
            Some(value) => value.if_not_exists = Some(true),
            // An empty name, which `compile_query` rejects.
            None => self.node.name.identifier.name.clear(),
        }
        self
    }

    /// Returns the finished operation node.
    pub fn build(self) -> AlterTypeNode {
        self.node
    }
}

impl From<AlterTypeStatement> for OperationNode {
    fn from(builder: AlterTypeStatement) -> Self {
        builder.node.into()
    }
}

schema_statement!(AlterTypeStatement, crate::node::AlterTypeNode);
