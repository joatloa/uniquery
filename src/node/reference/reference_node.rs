//! Mirrors Kysely's `ReferenceNode`.

use crate::node::{
    AliasNode, BinaryOperationNode, ColumnNode, IdentifierNode, OperationNode, Operator,
    OperatorNode, ReferenceColumnNode, SchemableIdentifierNode, SqlValue, TableNode, ValueListNode,
    ValueNode,
    reference::{walk_reference_column, walk_table},
    visitor::{OperationNodeVisitor, VisitControl},
};

#[derive(Debug, Clone, PartialEq)]
pub struct ReferenceNode {
    pub column: ReferenceColumnNode,
    pub table: Option<TableNode>,
}

impl From<ReferenceNode> for OperationNode {
    fn from(node: ReferenceNode) -> Self {
        Self::ReferenceNode(node)
    }
}

pub(crate) fn walk_reference<V: OperationNodeVisitor + ?Sized>(
    visitor: &mut V,
    node: &ReferenceNode,
) -> VisitControl {
    match visitor.visit_reference(node) {
        VisitControl::Break => return VisitControl::Break,
        VisitControl::SkipChildren => return VisitControl::Continue,
        VisitControl::Continue => {}
    }
    if let VisitControl::Break = walk_reference_column(visitor, &node.column) {
        return VisitControl::Break;
    }
    if let Some(child) = &node.table
        && let VisitControl::Break = walk_table(visitor, child)
    {
        return VisitControl::Break;
    }
    VisitControl::Continue
}

// -------------------- Ergonomic Conversions --------------------

impl From<&str> for ReferenceNode {
    fn from(value: &str) -> Self {
        let mut parts = value.split('.').collect::<Vec<_>>();
        let column = parts.pop().unwrap_or_default();
        let table = if parts.is_empty() {
            None
        } else {
            Some(TableNode {
                table: SchemableIdentifierNode {
                    schema: (parts.len() > 1).then(|| identifier(parts.remove(0))),
                    identifier: identifier(parts.join(".")),
                },
            })
        };
        Self {
            column: ReferenceColumnNode::Column(ColumnNode {
                column: identifier(column),
            }),
            table,
        }
    }
}

impl From<String> for ReferenceNode {
    fn from(value: String) -> Self {
        Self::from(value.as_str())
    }
}

impl From<&String> for ReferenceNode {
    fn from(value: &String) -> Self {
        Self::from(value.as_str())
    }
}

impl ReferenceNode {
    fn binary(self, operator: Operator, right: impl Into<ValueNode>) -> OperationNode {
        BinaryOperationNode {
            left_operand: Box::new(self.into()),
            operator: Box::new(OperatorNode { operator }.into()),
            right_operand: Box::new(right.into().into()),
        }
        .into()
    }
    pub fn eq(self, right: impl Into<ValueNode>) -> OperationNode {
        self.binary(Operator::Eq, right)
    }
    pub fn ne(self, right: impl Into<ValueNode>) -> OperationNode {
        self.binary(Operator::NotEq, right)
    }
    pub fn gt(self, right: impl Into<ValueNode>) -> OperationNode {
        self.binary(Operator::Gt, right)
    }
    pub fn gte(self, right: impl Into<ValueNode>) -> OperationNode {
        self.binary(Operator::Gte, right)
    }
    pub fn lt(self, right: impl Into<ValueNode>) -> OperationNode {
        self.binary(Operator::Lt, right)
    }
    pub fn lte(self, right: impl Into<ValueNode>) -> OperationNode {
        self.binary(Operator::Lte, right)
    }
    pub fn like(self, right: impl Into<ValueNode>) -> OperationNode {
        self.binary(Operator::Like, right)
    }
    pub fn ilike(self, right: impl Into<ValueNode>) -> OperationNode {
        self.binary(Operator::ILike, right)
    }
    pub fn is_null(self) -> OperationNode {
        BinaryOperationNode {
            left_operand: Box::new(self.into()),
            operator: Box::new(
                OperatorNode {
                    operator: Operator::Is,
                }
                .into(),
            ),
            right_operand: Box::new(
                ValueNode {
                    value: SqlValue::Null,
                    immediate: Some(true),
                }
                .into(),
            ),
        }
        .into()
    }
    pub fn is_not_null(self) -> OperationNode {
        BinaryOperationNode {
            left_operand: Box::new(self.into()),
            operator: Box::new(
                OperatorNode {
                    operator: Operator::IsNot,
                }
                .into(),
            ),
            right_operand: Box::new(
                ValueNode {
                    value: SqlValue::Null,
                    immediate: Some(true),
                }
                .into(),
            ),
        }
        .into()
    }
    pub fn in_values<I, V>(self, values: I) -> OperationNode
    where
        I: IntoIterator<Item = V>,
        V: Into<ValueNode>,
    {
        BinaryOperationNode {
            left_operand: Box::new(self.into()),
            operator: Box::new(
                OperatorNode {
                    operator: Operator::In,
                }
                .into(),
            ),
            right_operand: Box::new(
                ValueListNode {
                    values: values
                        .into_iter()
                        .map(|value| value.into().into())
                        .collect(),
                }
                .into(),
            ),
        }
        .into()
    }
    pub fn not_in_values<I, V>(self, values: I) -> OperationNode
    where
        I: IntoIterator<Item = V>,
        V: Into<ValueNode>,
    {
        BinaryOperationNode {
            left_operand: Box::new(self.into()),
            operator: Box::new(
                OperatorNode {
                    operator: Operator::NotIn,
                }
                .into(),
            ),
            right_operand: Box::new(
                ValueListNode {
                    values: values
                        .into_iter()
                        .map(|value| value.into().into())
                        .collect(),
                }
                .into(),
            ),
        }
        .into()
    }
    pub fn eq_ref(self, right: impl Into<ReferenceNode>) -> OperationNode {
        BinaryOperationNode {
            left_operand: Box::new(self.into()),
            operator: Box::new(
                OperatorNode {
                    operator: Operator::Eq,
                }
                .into(),
            ),
            right_operand: Box::new(right.into().into()),
        }
        .into()
    }
}

impl From<ColumnNode> for ReferenceNode {
    fn from(column: ColumnNode) -> Self {
        Self {
            column: ReferenceColumnNode::Column(column),
            table: None,
        }
    }
}

impl ReferenceNode {
    pub fn as_(self, alias: impl Into<String>) -> AliasNode {
        AliasNode {
            node: Box::new(self.into()),
            alias: Box::new(IdentifierNode { name: alias.into() }.into()),
        }
    }
}

fn identifier(name: impl Into<String>) -> IdentifierNode {
    IdentifierNode { name: name.into() }
}

/// Construct a column reference. Qualified names such as `person.id` are supported.
pub fn col(reference: impl Into<ReferenceNode>) -> ReferenceNode {
    reference.into()
}
