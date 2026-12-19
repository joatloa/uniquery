use uniquery::{
    builder::{InsertQueryBuilder, SelectQueryBuilder, UpdateQueryBuilder},
    node::{OperationNode, Operator, SqlValue, col, table, val},
};

#[test]
fn strings_convert_to_references_tables_and_selections() {
    let query = SelectQueryBuilder::new()
        .from("person")
        .select("person.id")
        .select("first_name");

    let node = query.to_operation_node();
    assert_eq!(node.from.as_ref().unwrap().froms.len(), 1);
    assert_eq!(node.selections.as_ref().unwrap().len(), 2);
}

#[test]
fn reference_expressions_build_composable_ast() {
    let expression = col("person.age")
        .gt(18_i32)
        .and(col("person.active").eq(true));

    let query = SelectQueryBuilder::new()
        .from("person")
        .select("id")
        .where_(expression);

    assert!(query.to_operation_node().filter.is_some());
}

#[test]
fn comparison_helpers_accept_rust_values() {
    let query = SelectQueryBuilder::new()
        .from(table("person"))
        .where_compare("age", Operator::Gt, 18)
        .where_in("status", ["active", "pending"]);

    assert!(query.to_operation_node().filter.is_some());
}

#[test]
fn update_accepts_column_value_pairs() {
    let query = UpdateQueryBuilder::new("person")
        .set(("first_name", "Arnold"))
        .set_value("age", 78);

    assert_eq!(query.to_operation_node().updates.as_ref().unwrap().len(), 2);
}

#[test]
fn insert_accepts_plain_rows() {
    let query = InsertQueryBuilder::into("person")
        .columns(["first_name", "age"])
        .values_row([val("Arnold").value, SqlValue::Int(78)]);

    let node = query.to_operation_node();

    assert_eq!(node.columns.as_ref().unwrap().len(), 2);

    let values = node.values.as_ref().unwrap();

    let OperationNode::ValuesNode(values) = values.as_ref() else {
        panic!("Expected ValuesNode");
    };

    assert_eq!(values.values.len(), 1);
}

#[test]
fn tuple_comparisons_and_aliases_are_accepted_directly() {
    let query = SelectQueryBuilder::new()
        .from("person")
        .select(col("id").as_("person_id"))
        .where_(("age", Operator::Gte, 18))
        .order_by("id");

    assert_eq!(
        query.to_operation_node().selections.as_ref().unwrap().len(),
        1
    );
    assert!(query.to_operation_node().filter.is_some());
    assert_eq!(
        query
            .to_operation_node()
            .order_by
            .as_ref()
            .unwrap()
            .items
            .len(),
        1
    );
}
