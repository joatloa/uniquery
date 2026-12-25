//! The syntax trees built by expressions.

use uniquery::{builder::*, node::*};

// -------------------- Helpers --------------------

/// Unwraps one node variant, failing with the node that was found instead.
macro_rules! node {
    ($value:expr, $variant:ident) => {
        match $value {
            OperationNode::$variant(node) => node,
            other => panic!("expected {}, found {other:?}", stringify!($variant)),
        }
    };
}

fn tree(expression: impl Into<Expr>) -> OperationNode {
    expression.into().into()
}

fn binary(node: &OperationNode) -> (&OperationNode, Operator, &OperationNode) {
    let binary = node!(node, BinaryOperationNode);
    let operator = node!(&*binary.operator, OperatorNode).operator;
    (&binary.left_operand, operator, &binary.right_operand)
}

#[track_caller]
fn assert_column(node: &OperationNode, table: Option<&str>, name: &str) {
    let reference = node!(node, ReferenceNode);
    let found = reference
        .table
        .as_ref()
        .map(|t| t.table.identifier.name.as_str());
    assert_eq!(found, table);
    match &reference.column {
        ReferenceColumnNode::Column(column) => assert_eq!(column.column.name, name),
        other => panic!("expected a column, found {other:?}"),
    }
}

#[track_caller]
fn assert_value(node: &OperationNode, value: SqlValue, inline: bool) {
    let found = node!(node, ValueNode);
    assert_eq!(found.value, value);
    assert_eq!(found.immediate == Some(true), inline);
}

// -------------------- Conditions --------------------

#[test]
fn a_search_condition_keeps_its_grouping() {
    // (price * qty >= 100 AND name LIKE 'a%') with an OR group and a negation.

    // ----- Setup
    let condition = col("o.price")
        .mul(col("o.qty"))
        .gte(100)
        .and(col("o.name").like("a%"))
        .and(col("o.tag").eq("new").or(col("o.tag").is_null()))
        .and(col("o.archived").eq(lit(true)).not());

    // ----- Verify
    let root = tree(condition);
    let and = node!(&root, AndNode);
    let negation = node!(&*and.right, UnaryOperationNode);
    assert_eq!(
        node!(&*negation.operator, OperatorNode).operator,
        Operator::Not
    );
    let (archived, operator, truth) = binary(&negation.operand);
    assert_column(archived, Some("o"), "archived");
    assert_eq!(operator, Operator::Eq);
    assert_value(truth, SqlValue::Bool(true), true);

    let and = node!(&*and.left, AndNode);
    let group = node!(&*and.right, ParensNode);
    let or = node!(&*group.node, OrNode);
    let (tag, operator, new) = binary(&or.left);
    assert_column(tag, Some("o"), "tag");
    assert_eq!(operator, Operator::Eq);
    assert_value(new, SqlValue::Text("new".into()), false);
    let (_, operator, null) = binary(&or.right);
    assert_eq!(operator, Operator::Is);
    assert_value(null, SqlValue::Null, true);

    let and = node!(&*and.left, AndNode);
    let (name, operator, _) = binary(&and.right);
    assert_column(name, Some("o"), "name");
    assert_eq!(operator, Operator::Like);
    let (product, operator, hundred) = binary(&and.left);
    assert_eq!(operator, Operator::Gte);
    assert_value(hundred, SqlValue::Int(100), false);
    let (price, operator, qty) = binary(product);
    assert_column(price, Some("o"), "price");
    assert_eq!(operator, Operator::Mul);
    assert_column(qty, Some("o"), "qty");
}

#[test]
fn ranges_lists_and_subqueries() {
    // ----- BETWEEN
    let between = tree(col("a").between(1, col("b").add(2)));
    let (_, operator, bounds) = binary(&between);
    assert_eq!(operator, Operator::Between);
    let bounds = node!(bounds, AndNode);
    assert_value(&bounds.left, SqlValue::Int(1), false);
    assert_eq!(binary(&bounds.right).1, Operator::Add);

    // ----- IN lists
    let list = tree(col("a").not_in([1, 2, 3]));
    let (_, operator, values) = binary(&list);
    assert_eq!(operator, Operator::NotIn);
    assert_eq!(node!(values, ValueListNode).values.len(), 3);

    // An empty list is a constant, not an empty `IN ()`.
    assert_value(
        &tree(col("a").in_(Vec::<i64>::new())),
        SqlValue::Bool(false),
        true,
    );

    // ----- EXISTS
    let found = tree(exists(Select::from("t").select("id")));
    let unary = node!(&found, UnaryOperationNode);
    assert_eq!(
        node!(&*unary.operator, OperatorNode).operator,
        Operator::Exists
    );
    let parens = node!(&*unary.operand, ParensNode);
    node!(&*parens.node, SelectQueryNode);

    // ----- Tuples
    let pair = tree(tuple((col("a"), col("b"))).eq(tuple((1, "x"))));
    let (left, _, right) = binary(&pair);
    assert_eq!(node!(left, TupleNode).values.len(), 2);
    assert_eq!(node!(right, TupleNode).values.len(), 2);
}

// -------------------- CASE, CAST and Raw SQL --------------------

#[test]
fn case_cast_and_raw_sql() {
    // ----- Searched CASE
    let grade = tree(
        case()
            .when(col("score").gte(90))
            .then("a")
            .when(col("score").gte(50))
            .then("b")
            .else_("c")
            .end(),
    );
    let grade = node!(&grade, CaseNode);
    assert!(grade.value.is_none());
    let branches = grade.when.as_deref().unwrap();
    assert_eq!(branches.len(), 2);
    assert_eq!(binary(&branches[1].condition).1, Operator::Gte);
    assert_value(
        branches[1].result.as_deref().unwrap(),
        SqlValue::Text("b".into()),
        false,
    );
    assert!(grade.else_result.is_some());

    // ----- Simple CASE
    let simple = tree(case_of(col("kind")).when(lit(1)).then("one").end());
    let simple = node!(&simple, CaseNode);
    assert_column(simple.value.as_deref().unwrap(), None, "kind");

    // ----- CAST
    let cast_node = tree(cast(col("price"), ColumnDataType::Integer));
    let cast_node = node!(&cast_node, CastNode);
    assert_column(&cast_node.expression, None, "price");
    assert_eq!(
        node!(&*cast_node.data_type, DataTypeNode).data_type,
        ColumnDataType::Integer
    );

    // ----- Raw SQL
    let raw = tree(sql("coalesce({}, {})", (col("nick"), "anon")));
    let raw = node!(&raw, RawNode);
    assert_eq!(raw.sql_fragments, ["coalesce(", ", ", ")"]);
    assert_column(&raw.parameters[0], None, "nick");
    assert_value(&raw.parameters[1], SqlValue::Text("anon".into()), false);
}

// -------------------- Functions and Windows --------------------

#[test]
fn functions_aggregates_and_windows() {
    // ----- Plain function
    let call = tree(coalesce((col("a"), col("b"), lit(0))));
    let call = node!(&call, FunctionNode);
    assert_eq!(call.func, "coalesce");
    assert_eq!(call.arguments.len(), 3);

    // ----- Aggregate modifiers
    let aggregate = agg("string_agg", (col("name"), lit(",")))
        .distinct()
        .order_by(col("name").desc())
        .filter(col("name").is_not_null())
        .filter(col("qty").gt(0))
        .build();
    assert_eq!(aggregate.aggregated.len(), 2);
    assert_eq!(aggregate.distinct, Some(true));
    assert_eq!(aggregate.order_by.unwrap().items.len(), 1);
    node!(&*aggregate.filter.unwrap().filter, AndNode);

    let median = agg("percentile_cont", lit(0.5))
        .within_group_order_by("price")
        .build();
    assert_eq!(median.within_group.unwrap().items.len(), 1);

    // ----- Window frame
    let running = sum("qty")
        .over(
            window()
                .partition_by(("shop", "day"))
                .order_by("id")
                .rows(FrameBound::Preceding(2), FrameBound::CurrentRow),
        )
        .build();
    let over = running.over.unwrap();
    assert_eq!(over.partition_by.unwrap().items.len(), 2);
    assert_eq!(over.order_by.unwrap().items.len(), 1);
    let frame = over.frame.unwrap();
    assert_eq!(frame.units, FrameUnits::Rows);
    assert_eq!(frame.start, FrameBound::Preceding(2));
    assert_eq!(frame.end, FrameBound::CurrentRow);

    // ----- over() on a plain call
    // `over` turns a plain call into a window call.
    let lag = tree(function("lag", col("qty")).over(window().order_by("id")));
    assert!(node!(&lag, AggregateFunctionNode).over.is_some());
}

// -------------------- Names and Sort Keys --------------------

#[test]
fn names_aliases_and_sort_keys() {
    let query = Select::from("shop.orders as o")
        .select(("o.id as order_id", "o.*", col("total").mul(2).as_("double")))
        .order_by((
            col("name").collate("nocase"),
            col("total").desc().nulls_last(),
            "id",
        ))
        .build();

    let from = &query.from.unwrap().froms[0];
    let alias = node!(from, AliasNode);
    let table = node!(&*alias.node, TableNode);
    assert_eq!(table.table.schema.as_ref().unwrap().name, "shop");
    assert_eq!(table.table.identifier.name, "orders");

    let selections = query.selections.unwrap();
    assert!(matches!(
        selections[0].selection,
        SelectionExpressionNode::Alias(_)
    ));
    match &selections[1].selection {
        SelectionExpressionNode::Reference(reference) => {
            assert!(matches!(
                reference.column,
                ReferenceColumnNode::SelectAll(_)
            ));
        }
        other => panic!("expected `o.*`, found {other:?}"),
    }
    assert!(matches!(
        selections[2].selection,
        SelectionExpressionNode::Alias(_)
    ));

    let items = query.order_by.unwrap().items;
    assert_eq!(
        items[0].collation.as_ref().unwrap().collation.name,
        "nocase"
    );
    assert!(items[1].direction.is_some());
    assert_eq!(items[1].nulls, Some(NullsOrder::Last));
    assert!(items[2].direction.is_none() && items[2].nulls.is_none());
}

// -------------------- JSON --------------------

#[test]
fn json_traversals() {
    // ----- Operator chain
    let chain = tree(col("data").json_get_text().key("tags").at(0));
    let chain = node!(&chain, JSONReferenceNode);
    match &chain.traversal {
        JsonTraversalNode::OperatorChain(chain) => {
            assert_eq!(chain.operator.operator, Operator::JsonGetText);
            assert_eq!(chain.values.len(), 2);
        }
        other => panic!("expected an operator chain, found {other:?}"),
    }

    // ----- JSON path
    let path = tree(col("data").json_extract().key("tags").at(0));
    let path = node!(&path, JSONReferenceNode);
    match &path.traversal {
        JsonTraversalNode::Path(path) => {
            assert_eq!(path.path_legs[0].leg_type, JsonPathLegType::Member);
            assert_eq!(path.path_legs[1].leg_type, JsonPathLegType::ArrayLocation);
        }
        other => panic!("expected a path, found {other:?}"),
    }
}

#[test]
fn a_bare_json_path() {
    let path = JSONPathBuilder::from_path(JSONPathNode {
        in_operator: None,
        path_legs: Vec::new(),
    })
    .key("a")
    .at(1)
    .build();
    assert_eq!(node!(&path, JSONPathNode).path_legs.len(), 2);
}
