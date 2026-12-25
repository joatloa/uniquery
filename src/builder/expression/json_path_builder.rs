use crate::{builder::expr::Expr, node::*};

// -------------------- Path Builder --------------------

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
                            JsonPathLegValue::String(value) => SqlValue::Text(value),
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

    /// Consumes the builder and returns its operation node.
    pub fn build(self) -> OperationNode {
        match self.node {
            JSONPathSource::ReferenceNode(node) => node.into(),
            JSONPathSource::Path(node) => node.into(),
        }
    }
}

#[derive(Debug, Clone, PartialEq)]

// -------------------- Traversed Path --------------------

pub struct TraversedJSONPathBuilder {
    node: JSONPathSource,
}

impl TraversedJSONPathBuilder {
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

    /// Consumes the builder and returns its operation node.
    ///
    /// # Example
    /// ```rust,ignore
    /// let node = builder.build();
    /// ```
    pub fn build(self) -> OperationNode {
        match self.node {
            JSONPathSource::ReferenceNode(node) => node.into(),
            JSONPathSource::Path(node) => node.into(),
        }
    }
}

// -------------------- Path Index --------------------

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

// -------------------- Conversions --------------------

impl From<TraversedJSONPathBuilder> for OperationNode {
    fn from(builder: TraversedJSONPathBuilder) -> Self {
        builder.build()
    }
}

impl From<JSONPathBuilder> for OperationNode {
    fn from(builder: JSONPathBuilder) -> Self {
        builder.build()
    }
}
impl From<JSONPathBuilder> for Expr {
    fn from(builder: JSONPathBuilder) -> Self {
        Expr(builder.into())
    }
}
aliasing!([] JSONPathBuilder);
expression!([] JSONPathBuilder);
impl crate::builder::convert::IntoValue for JSONPathBuilder {
    fn into_value(self) -> Expr {
        self.into()
    }
}
impl From<TraversedJSONPathBuilder> for Expr {
    fn from(builder: TraversedJSONPathBuilder) -> Self {
        Expr(builder.into())
    }
}
aliasing!([] TraversedJSONPathBuilder);
expression!([] TraversedJSONPathBuilder);
impl crate::builder::convert::IntoValue for TraversedJSONPathBuilder {
    fn into_value(self) -> Expr {
        self.into()
    }
}
