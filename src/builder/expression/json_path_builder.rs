use crate::node::{
    AliasNode, IdentifierNode, JSONPathLegNode, JSONPathNode, JSONReferenceNode, JsonPathLegType,
    JsonPathLegValue, JsonTraversalNode, OperationNode, SqlValue, ValueNode,
};

#[derive(Debug, Clone, PartialEq)]
pub struct JSONPathBuilder {
    node: JSONPathSource,
}

#[derive(Debug, Clone, PartialEq)]
enum JSONPathSource {
    Reference(JSONReferenceNode),
    Path(JSONPathNode),
}

impl JSONPathBuilder {
    pub fn new(node: JSONReferenceNode) -> Self {
        Self {
            node: JSONPathSource::Reference(node),
        }
    }

    pub fn from_path(node: JSONPathNode) -> Self {
        Self {
            node: JSONPathSource::Path(node),
        }
    }

    pub fn at(self, index: JSONPathIndex) -> TraversedJSONPathBuilder {
        self.create_builder_with_path_leg(JsonPathLegType::ArrayLocation, index.into_leg_value())
    }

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
            JSONPathSource::Reference(mut reference) => {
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

                JSONPathSource::Reference(reference)
            }

            JSONPathSource::Path(mut path) => {
                path.path_legs.push(leg);
                JSONPathSource::Path(path)
            }
        };

        TraversedJSONPathBuilder { node }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct TraversedJSONPathBuilder {
    node: JSONPathSource,
}

impl TraversedJSONPathBuilder {
    pub fn at(self, index: JSONPathIndex) -> Self {
        JSONPathBuilder { node: self.node }.at(index)
    }

    pub fn key(self, key: impl Into<String>) -> Self {
        JSONPathBuilder { node: self.node }.key(key)
    }

    pub fn as_(self, alias: impl Into<String>) -> AliasedJSONPathBuilder {
        AliasedJSONPathBuilder {
            node: self.node,
            alias: alias.into(),
        }
    }

    pub fn cast_to(self) -> Self {
        self
    }

    pub fn not_null(self) -> Self {
        self
    }

    pub fn to_operation_node(&self) -> OperationNode {
        match &self.node {
            JSONPathSource::Reference(node) => node.clone().into(),
            JSONPathSource::Path(node) => node.clone().into(),
        }
    }

    pub fn into_operation_node(self) -> OperationNode {
        match self.node {
            JSONPathSource::Reference(node) => node.into(),
            JSONPathSource::Path(node) => node.into(),
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct AliasedJSONPathBuilder {
    node: JSONPathSource,
    alias: String,
}

impl AliasedJSONPathBuilder {
    pub fn to_operation_node(&self) -> AliasNode {
        let node = match &self.node {
            JSONPathSource::Reference(node) => node.clone().into(),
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

    pub fn into_operation_node(self) -> AliasNode {
        let node = match self.node {
            JSONPathSource::Reference(node) => node.into(),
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
