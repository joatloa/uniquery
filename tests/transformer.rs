//! Transformer recursion, customization, and preservation behavior.

mod common;
use common::*;
use uniquery::{
    builder::*,
    node::{
        transformer::OperationNodeTransformer,
        visitor::{OperationNodeVisitor, VisitControl, walk_node_at},
        *,
    },
};

struct SuffixTransformer;

impl OperationNodeTransformer for SuffixTransformer {
    fn transform_identifier(&mut self, mut node: IdentifierNode) -> IdentifierNode {
        node.name.push_str("_x");
        node
    }

    fn transform_value(&mut self, mut node: ValueNode) -> ValueNode {
        if let SqlValue::Int(value) = &mut node.value {
            *value += 1;
        }
        node
    }
}

struct DropFilterAndSuffixTransformer;

impl OperationNodeTransformer for DropFilterAndSuffixTransformer {
    fn transform_identifier(&mut self, mut node: IdentifierNode) -> IdentifierNode {
        node.name.push_str("_x");
        node
    }

    fn transform_select_query(&mut self, node: SelectQueryNode) -> SelectQueryNode {
        let mut node = self.default_transform_select_query(node);
        node.filter = None;
        node
    }
}

#[derive(Default)]
struct NameCollector {
    names: Vec<String>,
}

impl OperationNodeVisitor for NameCollector {
    fn visit_identifier(&mut self, node: &IdentifierNode) -> VisitControl {
        self.names.push(node.name.clone());
        VisitControl::Continue
    }
}

fn identifier_names(node: &OperationNode) -> Vec<String> {
    let mut collector = NameCollector::default();
    assert_eq!(walk_node_at(&mut collector, node), VisitControl::Continue);
    collector.names
}

// -------------------- Transformer Recursion --------------------

#[test]
fn transformer_modifies_nested_children_and_preserves_source_and_untouched_fields() {
    let query: OperationNode = SelectQueryBuilder::new()
        .from_many([table("users"), table("accounts")])
        .select_many(["first", "second"])
        .where_(col("left").eq(41))
        .into();

    let original = query.clone();

    let transformed = SuffixTransformer.transform_operation_node(query.clone());
    assert_eq!(query, original);

    assert_eq!(
        identifier_names(&transformed),
        vec!["users_x", "accounts_x", "first_x", "second_x", "left_x"]
    );
    assert_eq!(
        identifier_names(&query),
        vec!["users", "accounts", "first", "second", "left"]
    );

    match transformed {
        OperationNode::SelectQueryNode(select) => {
            let from = select.from.expect("from should be preserved");
            assert_eq!(
                from.froms,
                vec![
                    OperationNode::TableNode(table("users_x")),
                    OperationNode::TableNode(table("accounts_x")),
                ]
            );

            let reference = |name: &str| ReferenceNode {
                column: ReferenceColumnNode::Column(test_col(name)),
                table: None,
            };

            let selections = select.selections.expect("selections should be preserved");
            assert_eq!(
                selections,
                vec![
                    SelectionNode {
                        selection: SelectionExpressionNode::Reference(reference("first_x")),
                    },
                    SelectionNode {
                        selection: SelectionExpressionNode::Reference(reference("second_x")),
                    },
                ]
            );

            let filter = select.filter.expect("filter should be preserved");
            match *filter.filter {
                OperationNode::BinaryOperationNode(binary) => {
                    match *binary.left_operand {
                        OperationNode::ReferenceNode(reference) => {
                            assert_eq!(
                                reference,
                                ReferenceNode {
                                    column: ReferenceColumnNode::Column(test_col("left_x")),
                                    table: None,
                                }
                            );
                        }
                        other => panic!("expected reference operand, got {other:?}"),
                    }

                    match *binary.operator {
                        OperationNode::OperatorNode(operator) => {
                            assert_eq!(operator.operator, Operator::Eq)
                        }
                        other => panic!("expected operator, got {other:?}"),
                    }

                    match *binary.right_operand {
                        OperationNode::ValueNode(value_node) => {
                            assert_eq!(value_node.value, SqlValue::Int(42));
                            assert_eq!(value_node.immediate, None);
                        }
                        other => panic!("expected value operand, got {other:?}"),
                    }
                }
                other => panic!("expected binary operation, got {other:?}"),
            }
        }
        other => panic!("expected select query, got {other:?}"),
    }
}

// -------------------- Transformer Overrides --------------------

#[test]
fn transformer_override_can_reuse_default_recursion_and_customize_result() {
    let query: OperationNode = SelectQueryBuilder::new()
        .select(test_col("kept"))
        .where_(col("active").eq(true))
        .into();

    let original = query.clone();

    let transformed = DropFilterAndSuffixTransformer.transform_operation_node(query.clone());
    assert_eq!(query, original);

    match transformed {
        OperationNode::SelectQueryNode(select) => {
            assert!(select.filter.is_none());
            assert_eq!(
                select.selections,
                Some(vec![SelectionNode {
                    selection: SelectionExpressionNode::Column(test_col("kept_x")),
                }])
            );
        }
        other => panic!("expected select query, got {other:?}"),
    }
}

// -------------------- Optional Fields and Empty Collections --------------------

#[test]
fn transformer_preserves_absent_optional_fields_and_empty_collections() {
    let absent = SelectQueryBuilder::new().into_operation_node();

    let present_empty = SelectQueryBuilder::new()
        .select_many(std::iter::empty::<SelectionNode>())
        .with(WithNode {
            expressions: vec![],
            recursive: None,
        })
        .into_operation_node();

    let absent: OperationNode = absent.into();
    let present_empty: OperationNode = present_empty.into();

    let absent_transformed = IdentityTransformer.transform_operation_node(absent.clone());
    let present_transformed = IdentityTransformer.transform_operation_node(present_empty.clone());

    assert_eq!(absent_transformed, absent);
    assert_eq!(present_transformed, present_empty);

    match (absent_transformed, present_transformed) {
        (OperationNode::SelectQueryNode(absent), OperationNode::SelectQueryNode(present)) => {
            assert!(absent.with.is_none());
            assert!(absent.selections.is_none());

            assert!(matches!(
                present.with,
                Some(WithNode {
                    ref expressions,
                    recursive: None,
                }) if expressions.is_empty()
            ));

            assert!(matches!(
                present.selections,
                Some(ref selections) if selections.is_empty()
            ));
        }
        _ => panic!("expected select queries"),
    }

    let immediate_none = OperationNode::ValueNode(ValueNode {
        value: SqlValue::Int(1),
        immediate: None,
    });

    let immediate_false = OperationNode::ValueNode(ValueNode {
        value: SqlValue::Int(1),
        immediate: Some(false),
    });

    assert_ne!(immediate_none, immediate_false);

    assert_eq!(
        IdentityTransformer.transform_operation_node(immediate_none.clone()),
        immediate_none
    );

    assert_eq!(
        IdentityTransformer.transform_operation_node(immediate_false.clone()),
        immediate_false
    );
}

// -------------------- Nested Set Operations --------------------

#[test]
fn transformer_recurses_through_nested_set_operation_queries() {
    let mut query: OperationNode = SelectQueryBuilder::new().select("deep").into();

    for i in 0..3 {
        query = SelectQueryBuilder::new()
            .set_operation(SetOperationNode {
                operator: SetOperator::Union,
                expression: Box::new(query),
                all: i % 2 == 0,
            })
            .into();
    }

    let original = query.clone();

    assert_eq!(
        IdentityTransformer.transform_operation_node(query.clone()),
        original
    );

    let transformed = SuffixTransformer.transform_operation_node(query.clone());

    assert_eq!(identifier_names(&transformed), vec!["deep_x"]);
    assert_eq!(identifier_names(&query), vec!["deep"]);
    assert_eq!(query, original);
}
