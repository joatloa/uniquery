use uniquery::{
    builder::{Insert, Select, Update, expr::col},
    node::OperationNode,
};

#[test]
fn strings_convert_to_references_tables_and_selections() {
    let node = Select::from("person")
        .select(("person.id", "first_name"))
        .build();
    assert_eq!(node.from.as_ref().unwrap().froms.len(), 1);
    assert_eq!(node.selections.as_ref().unwrap().len(), 2);
}

#[test]
fn reference_expressions_build_composable_ast() {
    let node = Select::from("person")
        .select("id")
        .where_(
            col("person.age")
                .gt(18_i32)
                .and(col("person.active").eq(true)),
        )
        .build();
    assert!(node.filter.is_some());
}

#[test]
fn comparison_helpers_accept_rust_values() {
    let node = Select::from("person")
        .where_(col("age").gt(18))
        .where_(col("status").in_(["active", "pending"]))
        .build();
    assert!(node.filter.is_some());
}

#[test]
fn update_accepts_column_value_pairs() {
    let node = Update::table("person")
        .set("first_name", "Arnold")
        .set("age", 78)
        .build();
    assert_eq!(node.updates.as_ref().unwrap().len(), 2);
}

#[test]
fn insert_accepts_plain_rows() {
    let node = Insert::into("person")
        .columns(("first_name", "age"))
        .values(("Arnold", 78))
        .build();
    assert_eq!(node.columns.as_ref().unwrap().len(), 2);
    let OperationNode::ValuesNode(values) = node.values.unwrap().as_ref().clone() else {
        panic!("Expected ValuesNode");
    };
    assert_eq!(values.values.len(), 1);
}

#[test]
fn tuple_comparisons_and_aliases_are_accepted_directly() {
    let node = Select::from("person")
        .select(col("id").as_("person_id"))
        .where_(col("age").gte(18))
        .order_by(col("id").asc())
        .build();
    assert_eq!(node.selections.as_ref().unwrap().len(), 1);
    assert!(node.filter.is_some());
    assert_eq!(node.order_by.as_ref().unwrap().items.len(), 1);
}
