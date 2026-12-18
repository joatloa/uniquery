//! Visitor traversal and control-flow behavior.

mod common;

use common::*;
use uniquery::node::{
    visitor::{OperationNodeVisitor, VisitControl, walk_node_at},
    *,
};

#[test]
fn visitor_recursively_visits_nested_nodes() {
    #[derive(Default)]
    struct Recorder {
        events: Vec<String>,
    }

    impl OperationNodeVisitor for Recorder {
        fn visit_select_query(&mut self, _node: &SelectQueryNode) -> VisitControl {
            self.events.push("select".to_string());
            VisitControl::Continue
        }

        fn visit_table(&mut self, node: &TableNode) -> VisitControl {
            self.events
                .push(format!("table:{}", node.table.identifier.name));
            VisitControl::Continue
        }

        fn visit_column(&mut self, node: &ColumnNode) -> VisitControl {
            self.events.push(format!("column:{}", node.column.name));
            VisitControl::Continue
        }

        fn visit_reference(&mut self, _node: &ReferenceNode) -> VisitControl {
            self.events.push("reference".to_string());
            VisitControl::Continue
        }

        fn visit_alias(&mut self, _node: &AliasNode) -> VisitControl {
            self.events.push("alias".to_string());
            VisitControl::Continue
        }

        fn visit_select_all(&mut self, _node: &SelectAllNode) -> VisitControl {
            self.events.push("select_all".to_string());
            VisitControl::Continue
        }

        fn visit_binary_operation(&mut self, _node: &BinaryOperationNode) -> VisitControl {
            self.events.push("binary".to_string());
            VisitControl::Continue
        }

        fn visit_operator(&mut self, _node: &OperatorNode) -> VisitControl {
            self.events.push("operator".to_string());
            VisitControl::Continue
        }

        fn visit_value(&mut self, node: &ValueNode) -> VisitControl {
            let label = match node.value {
                SqlValue::Int(value) => value.to_string(),
                ref other => format!("{other:?}"),
            };
            self.events.push(format!("value:{label}"));
            VisitControl::Continue
        }
    }

    let query = OperationNode::SelectQueryNode(SelectQueryNode {
        from: Some(FromNode {
            froms: vec![OperationNode::TableNode(table("users"))],
        }),
        selections: Some(vec![
            SelectionNode {
                selection: SelectionExpressionNode::Column(col("id")),
            },
            SelectionNode {
                selection: SelectionExpressionNode::Reference(reference("name")),
            },
            SelectionNode {
                selection: SelectionExpressionNode::Alias(AliasNode {
                    node: Box::new(OperationNode::ColumnNode(col("aliased"))),
                    alias: Box::new(OperationNode::IdentifierNode(identifier("alias"))),
                }),
            },
            SelectionNode {
                selection: SelectionExpressionNode::SelectAll(SelectAllNode),
            },
        ]),
        filter: Some(WhereNode {
            filter: Box::new(OperationNode::BinaryOperationNode(BinaryOperationNode {
                left_operand: Box::new(OperationNode::ColumnNode(col("left"))),
                operator: Box::new(OperationNode::OperatorNode(OperatorNode {
                    operator: Operator::Eq,
                })),
                right_operand: Box::new(OperationNode::ValueNode(value(SqlValue::Int(1)))),
            })),
        }),
        ..select_query()
    });

    let mut recorder = Recorder::default();
    assert_eq!(walk_node_at(&mut recorder, &query), VisitControl::Continue);
    assert_eq!(
        recorder.events,
        vec![
            "select",
            "table:users",
            "column:id",
            "reference",
            "column:name",
            "table:t",
            "alias",
            "column:aliased",
            "select_all",
            "binary",
            "column:left",
            "operator",
            "value:1",
        ]
    );
}

#[test]
fn visitor_traverses_union_node_variants() {
    #[derive(Default)]
    struct Recorder {
        events: Vec<&'static str>,
    }

    impl OperationNodeVisitor for Recorder {
        fn visit_reference(&mut self, _node: &ReferenceNode) -> VisitControl {
            self.events.push("reference");
            VisitControl::Continue
        }

        fn visit_column(&mut self, _node: &ColumnNode) -> VisitControl {
            self.events.push("column");
            VisitControl::Continue
        }

        fn visit_select_all(&mut self, _node: &SelectAllNode) -> VisitControl {
            self.events.push("select_all");
            VisitControl::Continue
        }

        fn visit_value_list(&mut self, _node: &ValueListNode) -> VisitControl {
            self.events.push("value_list");
            VisitControl::Continue
        }

        fn visit_value(&mut self, _node: &ValueNode) -> VisitControl {
            self.events.push("value");
            VisitControl::Continue
        }

        fn visit_primitive_value_list(&mut self, _node: &PrimitiveValueListNode) -> VisitControl {
            self.events.push("primitive_list");
            VisitControl::Continue
        }
    }

    let reference_selection = OperationNode::SelectionNode(SelectionNode {
        selection: SelectionExpressionNode::Reference(reference("c")),
    });
    let mut recorder = Recorder::default();
    assert_eq!(
        walk_node_at(&mut recorder, &reference_selection),
        VisitControl::Continue
    );
    assert_eq!(recorder.events, vec!["reference", "column"]);

    let select_all_selection = OperationNode::SelectionNode(SelectionNode {
        selection: SelectionExpressionNode::SelectAll(SelectAllNode),
    });
    let mut recorder = Recorder::default();
    assert_eq!(
        walk_node_at(&mut recorder, &select_all_selection),
        VisitControl::Continue
    );
    assert_eq!(recorder.events, vec!["select_all"]);

    let values = OperationNode::ValuesNode(ValuesNode {
        values: vec![
            ValuesItemNode::ValueList(ValueListNode {
                values: vec![OperationNode::ValueNode(value(SqlValue::Int(1)))],
            }),
            ValuesItemNode::PrimitiveValueList(PrimitiveValueListNode {
                values: vec![SqlValue::Int(2)],
            }),
        ],
    });
    let mut recorder = Recorder::default();
    assert_eq!(walk_node_at(&mut recorder, &values), VisitControl::Continue);
    assert_eq!(
        recorder.events,
        vec!["value_list", "value", "primitive_list"]
    );
}

#[test]
fn visitor_continue_skip_children_and_break_semantics() {
    struct SkipSelectChildren {
        visited: usize,
    }

    impl OperationNodeVisitor for SkipSelectChildren {
        fn visit_select_query(&mut self, _node: &SelectQueryNode) -> VisitControl {
            self.visited += 1;
            VisitControl::SkipChildren
        }

        fn visit_table(&mut self, _node: &TableNode) -> VisitControl {
            self.visited += 1;
            VisitControl::Continue
        }

        fn visit_identifier(&mut self, _node: &IdentifierNode) -> VisitControl {
            self.visited += 1;
            VisitControl::Continue
        }
    }

    let query = OperationNode::SelectQueryNode(SelectQueryNode {
        from: Some(FromNode {
            froms: vec![OperationNode::TableNode(table("users"))],
        }),
        selections: Some(vec![SelectionNode {
            selection: SelectionExpressionNode::Column(col("id")),
        }]),
        ..select_query()
    });
    let mut skip_select = SkipSelectChildren { visited: 0 };
    assert_eq!(
        walk_node_at(&mut skip_select, &query),
        VisitControl::Continue,
        "SkipChildren must not terminate the whole walk_node_at"
    );
    assert_eq!(
        skip_select.visited, 1,
        "SkipChildren must prevent visiting descendants"
    );

    struct SkipOneSibling {
        raw_seen: Vec<String>,
    }

    impl OperationNodeVisitor for SkipOneSibling {
        fn visit_parens(&mut self, node: &ParensNode) -> VisitControl {
            let raw =
                matches!(&*node.node, OperationNode::RawNode(raw) if raw.sql_fragments == ["skip"]);
            if raw {
                VisitControl::SkipChildren
            } else {
                VisitControl::Continue
            }
        }

        fn visit_raw(&mut self, node: &RawNode) -> VisitControl {
            self.raw_seen.extend(node.sql_fragments.iter().cloned());
            VisitControl::Continue
        }
    }

    let siblings = OperationNode::FromNode(FromNode {
        froms: vec![
            OperationNode::ParensNode(ParensNode {
                node: Box::new(OperationNode::RawNode(raw("skip"))),
            }),
            OperationNode::ParensNode(ParensNode {
                node: Box::new(OperationNode::RawNode(raw("keep"))),
            }),
        ],
    });
    let mut skip_one = SkipOneSibling {
        raw_seen: Vec::new(),
    };
    assert_eq!(
        walk_node_at(&mut skip_one, &siblings),
        VisitControl::Continue
    );
    assert_eq!(skip_one.raw_seen, vec!["keep".to_string()]);

    struct BreakAfterStop {
        names: Vec<String>,
    }

    impl OperationNodeVisitor for BreakAfterStop {
        fn visit_identifier(&mut self, node: &IdentifierNode) -> VisitControl {
            self.names.push(node.name.clone());
            if node.name == "stop" {
                VisitControl::Break
            } else {
                VisitControl::Continue
            }
        }
    }

    let tuple = OperationNode::TupleNode(TupleNode {
        values: vec![
            OperationNode::IdentifierNode(identifier("first")),
            OperationNode::IdentifierNode(identifier("stop")),
            OperationNode::IdentifierNode(identifier("after")),
        ],
    });
    let mut breaker = BreakAfterStop { names: Vec::new() };
    assert_eq!(walk_node_at(&mut breaker, &tuple), VisitControl::Break);
    assert_eq!(breaker.names, vec!["first".to_string(), "stop".to_string()]);
}

#[test]
fn visitor_follows_source_field_order() {
    #[derive(Default)]
    struct OrderVisitor {
        events: Vec<&'static str>,
    }

    impl OperationNodeVisitor for OrderVisitor {
        fn visit_column_definition(&mut self, _node: &ColumnDefinitionNode) -> VisitControl {
            self.events.push("column");
            VisitControl::Continue
        }

        fn visit_primary_key_constraint(
            &mut self,
            _node: &PrimaryKeyConstraintNode,
        ) -> VisitControl {
            self.events.push("constraint");
            VisitControl::Continue
        }

        fn visit_add_index(&mut self, _node: &AddIndexNode) -> VisitControl {
            self.events.push("index");
            VisitControl::Continue
        }

        fn visit_raw(&mut self, node: &RawNode) -> VisitControl {
            self.events
                .push(match node.sql_fragments.first().map(String::as_str) {
                    Some("front") => "front_modifier",
                    Some("end") => "end_modifier",
                    Some("select") => "select_query",
                    _ => "other_raw",
                });
            VisitControl::Continue
        }
    }

    let create_table = CreateTableNode {
        table: table("users"),
        columns: vec![ColumnDefinitionNode {
            column: col("id"),
            data_type: Box::new(OperationNode::ValueNode(value(SqlValue::Int(1)))),
            references: None,
            primary_key: None,
            auto_increment: None,
            unique: None,
            not_null: None,
            default_to: None,
            check: None,
            generated: None,
            unsigned: None,
            front_modifiers: None,
            end_modifiers: None,
            nulls_not_distinct: None,
            identity: None,
            if_not_exists: None,
        }],
        constraints: Some(vec![ConstraintNode::PrimaryKey(PrimaryKeyConstraintNode {
            columns: vec![col("id")],
            name: None,
            deferrable: None,
            initially_deferred: None,
        })]),
        indexes: Some(vec![AddIndexNode {
            name: identifier("idx"),
            columns: None,
            unique: None,
            using: None,
            if_not_exists: None,
        }]),
        temporary: None,
        if_not_exists: None,
        on_commit: None,
        front_modifiers: Some(vec![OperationNode::RawNode(raw("front"))]),
        end_modifiers: Some(vec![OperationNode::RawNode(raw("end"))]),
        select_query: Some(Box::new(OperationNode::RawNode(raw("select")))),
    };

    let mut visitor = OrderVisitor::default();
    assert_eq!(
        walk_node_at(&mut visitor, &OperationNode::CreateTableNode(create_table)),
        VisitControl::Continue
    );
    assert_eq!(
        visitor.events,
        vec![
            "column",
            "constraint",
            "index",
            "front_modifier",
            "end_modifier",
            "select_query",
        ]
    );
}
