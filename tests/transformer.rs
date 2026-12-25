//! What the transformer rewrites, and what it leaves alone.

mod common;

use common::corpus;
use uniquery::{
    builder::*,
    compiler::{PostgresDialect, SqlCompiler},
    node::{transformer::OperationNodeTransformer, *},
};

// -------------------- Identity and Renaming --------------------

struct Identity;

impl OperationNodeTransformer for Identity {}

/// Marks every identifier it is handed.
struct Suffix;

impl OperationNodeTransformer for Suffix {
    fn transform_identifier(&mut self, mut node: IdentifierNode) -> IdentifierNode {
        node.name.push('~');
        node
    }
}

#[test]
fn the_default_transformer_changes_nothing() {
    for tree in corpus() {
        assert_eq!(Identity.transform_operation_node(tree.clone()), tree);
    }
}

#[test]
fn an_override_reaches_every_identifier() {
    const START: &str = "IdentifierNode { name: \"";
    for tree in corpus() {
        let debug = format!("{:?}", Suffix.transform_operation_node(tree));
        for found in debug.split(START).skip(1) {
            let name = found.split('"').next().unwrap();
            assert!(name.ends_with('~'), "`{name}` was not reached in {debug}");
        }
    }
}

// -------------------- Adding a Filter --------------------

/// Adds a tenant filter to every `SELECT`, including nested ones.
struct Tenant;

impl OperationNodeTransformer for Tenant {
    fn transform_select_query(&mut self, node: SelectQueryNode) -> SelectQueryNode {
        let node = self.default_transform_select_query(node);
        // Back into a builder, to add the condition the usual way.
        let query: Select = node.into();
        query.where_(col("tenant").eq(7)).build()
    }
}

#[test]
fn an_override_can_reuse_the_default_recursion() {
    let source: OperationNode = Select::from("orders")
        .select("id")
        .where_(col("user_id").in_(Select::from("users").select("id")))
        .union(Select::from("archive").select("id"))
        .into();

    let rewritten = Tenant.transform_operation_node(source.clone());

    let sql = |tree: &OperationNode| PostgresDialect::compile_query(tree).unwrap().sql;
    assert_eq!(
        sql(&rewritten),
        r#"SELECT "id" FROM "orders" WHERE "user_id" IN (SELECT "id" FROM "users" WHERE "tenant" = $1) AND "tenant" = $2 UNION SELECT "id" FROM "archive" WHERE "tenant" = $3"#
    );
    assert_eq!(
        sql(&source),
        r#"SELECT "id" FROM "orders" WHERE "user_id" IN (SELECT "id" FROM "users") UNION SELECT "id" FROM "archive""#
    );
}

// -------------------- Absent and Empty --------------------

#[test]
fn absent_and_empty_stay_distinct() {
    let mut node = Select::new().build();
    node.selections = Some(Vec::new());
    let tree = OperationNode::from(node);
    assert_eq!(Identity.transform_operation_node(tree.clone()), tree);
}
