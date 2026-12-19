use crate::node::*;

#[derive(Debug, Clone, PartialEq)]
pub struct JSONPathBuilder {
    node: JSONPathSource,
}

#[derive(Debug, Clone, PartialEq)]
enum JSONPathSource {
    ReferenceNode(JSONReferenceNode),
    Path(JSONPathNode),
}

impl JSONPathBuilder {
    // ---------- Construction

    /// Creates a builder from the supplied node or required input.
    ///
    /// # Example
    /// ```rust,ignore
    /// let builder = JSONPathBuilder::new(/* required input */);
    /// ```
    pub fn new(node: impl Into<JSONReferenceNode>) -> Self {
        Self {
            node: JSONPathSource::ReferenceNode(node.into()),
        }
    }

    // ---------- Path Traversal

    /// Creates a JSON path builder from an existing path.
    ///
    /// # Example
    /// ```rust,ignore
    /// let configured = builder.from_path(/* arguments */);
    /// ```
    pub fn from_path(node: JSONPathNode) -> Self {
        Self {
            node: JSONPathSource::Path(node),
        }
    }
    /// Appends an array-index traversal to the JSON path.
    ///
    /// # Example
    /// ```rust,ignore
    /// let path = builder.at(0);
    /// ```
    pub fn at(self, index: impl Into<JSONPathIndex>) -> TraversedJSONPathBuilder {
        self.create_builder_with_path_leg(
            JsonPathLegType::ArrayLocation,
            index.into().into_leg_value(),
        )
    }
    /// Appends an object-key traversal to the JSON path.
    ///
    /// # Example
    /// ```rust,ignore
    /// let path = builder.key("name");
    /// ```
    pub fn key(self, key: impl Into<String>) -> TraversedJSONPathBuilder {
        self.create_builder_with_path_leg(
            JsonPathLegType::Member,
            JsonPathLegValue::String(key.into()),
        )
    }

    fn create_builder_with_path_leg(
        self,
        leg_type: JsonPathLegType,
        value: JsonPathLegValue,
    ) -> TraversedJSONPathBuilder {
        let leg = JSONPathLegNode { leg_type, value };

        let node = match self.node {
            JSONPathSource::ReferenceNode(mut reference) => {
                match reference.traversal {
                    JsonTraversalNode::Path(mut path) => {
                        path.path_legs.push(leg);
                        reference.traversal = JsonTraversalNode::Path(path);
                    }

                    JsonTraversalNode::OperatorChain(mut chain) => {
                        let value = match leg.value {
                            JsonPathLegValue::String(value) => SqlValue::String(value),
                            JsonPathLegValue::Number(value) => SqlValue::Float(value),
                        };
                        chain.values.push(ValueNode {
                            value,
                            immediate: Some(true),
                        });
                        reference.traversal = JsonTraversalNode::OperatorChain(chain);
                    }
                }

                JSONPathSource::ReferenceNode(reference)
            }

            JSONPathSource::Path(mut path) => {
                path.path_legs.push(leg);
                JSONPathSource::Path(path)
            }
        };

        TraversedJSONPathBuilder { node }
    }
}

// -------------------- Section --------------------

#[derive(Debug, Clone, PartialEq)]

pub struct TraversedJSONPathBuilder {
    node: JSONPathSource,
}

impl TraversedJSONPathBuilder {
    // ---------- Path Traversal

    /// Appends an array-index traversal to the JSON path.
    ///
    /// # Example
    /// ```rust,ignore
    /// let path = builder.at(0);
    /// ```
    pub fn at(self, index: impl Into<JSONPathIndex>) -> Self {
        JSONPathBuilder { node: self.node }.at(index)
    }
    /// Appends an object-key traversal to the JSON path.
    ///
    /// # Example
    /// ```rust,ignore
    /// let path = builder.key("name");
    /// ```
    pub fn key(self, key: impl Into<String>) -> Self {
        JSONPathBuilder { node: self.node }.key(key)
    }

    // ---------- Expression Modifiers

    /// Assigns an alias to the expression.
    ///
    /// # Example
    /// ```rust,ignore
    /// let expression = builder.as_("total");
    /// ```
    pub fn as_(self, alias: impl Into<String>) -> AliasedJSONPathBuilder {
        AliasedJSONPathBuilder {
            node: self.node,
            alias: alias.into(),
        }
    }
    /// Casts the expression to the requested SQL type.
    ///
    /// # Example
    /// ```rust,ignore
    /// let configured = builder.cast_to(/* arguments */);
    /// ```
    pub fn cast_to(self) -> Self {
        self
    }
    /// Marks the expression as not nullable.
    ///
    /// # Example
    /// ```rust,ignore
    /// let configured = builder.not_null(/* arguments */);
    /// ```
    pub fn not_null(self) -> Self {
        self
    }

    // ---------- Operation Node Access

    /// Borrows the operation node currently being built.
    ///
    /// # Example
    /// ```rust,ignore
    /// let node = builder.to_operation_node();
    /// ```
    pub fn to_operation_node(&self) -> OperationNode {
        match &self.node {
            JSONPathSource::ReferenceNode(node) => node.clone().into(),
            JSONPathSource::Path(node) => node.clone().into(),
        }
    }
    /// Consumes the builder and returns its operation node.
    ///
    /// # Example
    /// ```rust,ignore
    /// let node = builder.into_operation_node();
    /// ```
    pub fn into_operation_node(self) -> OperationNode {
        match self.node {
            JSONPathSource::ReferenceNode(node) => node.into(),
            JSONPathSource::Path(node) => node.into(),
        }
    }
}

// -------------------- Section --------------------

#[derive(Debug, Clone, PartialEq)]

pub struct AliasedJSONPathBuilder {
    node: JSONPathSource,
    alias: String,
}

impl AliasedJSONPathBuilder {
    // ---------- Operation Node Access

    /// Borrows the operation node currently being built.
    ///
    /// # Example
    /// ```rust,ignore
    /// let node = builder.to_operation_node();
    /// ```
    pub fn to_operation_node(&self) -> AliasNode {
        let node = match &self.node {
            JSONPathSource::ReferenceNode(node) => node.clone().into(),
            JSONPathSource::Path(node) => node.clone().into(),
        };

        AliasNode {
            node: Box::new(node),
            alias: Box::new(
                IdentifierNode {
                    name: self.alias.clone(),
                }
                .into(),
            ),
        }
    }
    /// Consumes the builder and returns its operation node.
    ///
    /// # Example
    /// ```rust,ignore
    /// let node = builder.into_operation_node();
    /// ```
    pub fn into_operation_node(self) -> AliasNode {
        let node = match self.node {
            JSONPathSource::ReferenceNode(node) => node.into(),
            JSONPathSource::Path(node) => node.into(),
        };

        AliasNode {
            node: Box::new(node),
            alias: Box::new(IdentifierNode { name: self.alias }.into()),
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub enum JSONPathIndex {
    Index(i32),
    Last,
    FromEnd(u32),
}

impl JSONPathIndex {
    fn into_leg_value(self) -> JsonPathLegValue {
        match self {
            Self::Index(index) => JsonPathLegValue::Number(f64::from(index)),
            Self::Last => JsonPathLegValue::String("last".into()),
            Self::FromEnd(index) => JsonPathLegValue::String(format!("#-{index}")),
        }
    }
}

impl From<i32> for JSONPathIndex {
    fn from(value: i32) -> Self {
        Self::Index(value)
    }
}

impl From<TraversedJSONPathBuilder> for OperationNode {
    fn from(builder: TraversedJSONPathBuilder) -> Self {
        builder.into_operation_node()
    }
}
impl From<AliasedJSONPathBuilder> for OperationNode {
    fn from(builder: AliasedJSONPathBuilder) -> Self {
        builder.into_operation_node().into()
    }
}
impl From<AliasedJSONPathBuilder> for SelectionNode {
    fn from(builder: AliasedJSONPathBuilder) -> Self {
        Self::from(builder.into_operation_node())
    }
}
