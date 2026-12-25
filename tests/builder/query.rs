//! The syntax tree each query builder produces.
//!
//! Nodes are destructured without `..`, so a field added to a query node stops
//! this file from compiling until a test accounts for it. `top` and `output`
//! have no builder and stay empty.

use uniquery::{builder::*, node::*};

// -------------------- Helpers --------------------

fn count<T>(items: &Option<Vec<T>>) -> usize {
    items.as_ref().map_or(0, Vec::len)
}

fn table_name(table: &TableNode) -> &str {
    &table.table.identifier.name
}

fn recent_orders() -> Select {
    Select::from("orders")
        .select("customer_id")
        .where_(col("total").gt(100))
}

// -------------------- SELECT --------------------

#[test]
fn select_fills_every_clause() {
    // ----- Execute
    let SelectQueryNode {
        from,
        selections,
        distinct_on,
        joins,
        group_by,
        order_by,
        filter,
        front_modifiers,
        end_modifiers,
        limit,
        offset,
        with,
        having,
        explain,
        set_operations,
        fetch,
        top,
    } = Select::from(("customers as c", "regions"))
        .with(("big", ["id"]), recent_orders().materialized())
        .with_recursive()
        .select(("c.id", count_all().as_("orders")))
        .distinct()
        .front_modifier("SQL_NO_CACHE")
        .distinct_on("c.id")
        .inner_join("orders as o", col("o.customer_id").eq(col("c.id")))
        .join(Join::left("notes", col("notes.id").eq(col("c.id"))))
        .cross_join("calendar")
        .left_join_lateral(recent_orders().as_("last"), lit(true))
        .where_(col("c.active").eq(true))
        .where_(col("c.id").in_(recent_orders()))
        .group_by(("c.id", "regions.name"))
        .having(Expr::from(count_all()).gt(1))
        .order_by((col("orders").desc(), "c.id"))
        .limit(10)
        .offset(20)
        .fetch_first_with_ties(5)
        .union_all(recent_orders())
        .for_update()
        .lock_of("c")
        .skip_locked()
        .explain_format(ExplainFormat::Json)
        .build();

    // ----- Verify
    assert_eq!(from.unwrap().froms.len(), 2);
    assert_eq!(count(&selections), 2);
    assert_eq!(count(&distinct_on), 1);
    let kinds: Vec<_> = joins.unwrap().iter().map(|j| j.join_type).collect();
    assert_eq!(
        kinds,
        [
            JoinType::InnerJoin,
            JoinType::LeftJoin,
            JoinType::CrossJoin,
            JoinType::LateralLeftJoin,
        ]
    );
    assert_eq!(group_by.unwrap().items.len(), 2);
    assert_eq!(order_by.unwrap().items.len(), 2);
    assert!(matches!(*filter.unwrap().filter, OperationNode::AndNode(_)));
    assert!(having.is_some());

    let front = front_modifiers.unwrap();
    assert_eq!(front[0].modifier, Some(SelectModifier::Distinct));
    assert!(front[1].raw_modifier.is_some());
    let end = end_modifiers.unwrap();
    assert_eq!(end[0].modifier, Some(SelectModifier::ForUpdate));
    assert_eq!(count(&end[0].of), 1);
    assert_eq!(end[1].modifier, Some(SelectModifier::SkipLocked));

    assert!(limit.is_some() && offset.is_some());
    let fetch = fetch.unwrap();
    assert_eq!(fetch.row_count.value, SqlValue::Int(5));
    assert_eq!(fetch.modifier, FetchModifier::WithTies);

    let with = with.unwrap();
    assert_eq!(with.recursive, Some(true));
    let cte = &with.expressions[0];
    assert_eq!(table_name(&cte.name.table), "big");
    assert_eq!(count(&cte.name.columns), 1);
    assert_eq!(cte.materialized, Some(true));

    let union = &set_operations.unwrap()[0];
    assert_eq!(union.operator, SetOperator::Union);
    assert!(union.all);
    assert_eq!(explain.unwrap().format, Some(ExplainFormat::Json));
    assert!(top.is_none());
}

// -------------------- INSERT --------------------

#[test]
fn insert_fills_every_clause() {
    // ----- Execute
    let InsertQueryNode {
        into,
        columns,
        values,
        returning,
        on_conflict,
        on_duplicate_key,
        with,
        or_action,
        replace,
        explain,
        default_values,
        end_modifiers,
        top,
        output,
    } = Insert::into("shop.stock")
        .with("source", recent_orders())
        .columns(("sku", "qty"))
        .values(("a", 1))
        .rows([("b", 2), ("c", 3)])
        .or_ignore()
        .on_conflict("sku")
        .where_(col("qty").gt(0))
        .do_update(|update| {
            update
                .set("qty", col("excluded.qty"))
                .where_(col("stock.locked").eq(false))
        })
        .on_duplicate_key_update("qty", 0)
        .returning(("sku", col("qty").as_("left")))
        .modifier("-- audit")
        .explain_analyze()
        .build();

    // ----- Verify
    let into = into.unwrap();
    assert_eq!(into.table.schema.as_ref().unwrap().name, "shop");
    assert_eq!(count(&columns), 2);
    match *values.unwrap() {
        OperationNode::ValuesNode(values) => assert_eq!(values.values.len(), 3),
        other => panic!("expected rows, found {other:?}"),
    }
    let conflict = on_conflict.unwrap();
    assert_eq!(count(&conflict.columns), 1);
    assert!(conflict.index_where.is_some() && conflict.update_where.is_some());
    assert_eq!(count(&conflict.updates), 1);
    assert_eq!(conflict.do_nothing, None);
    assert_eq!(on_duplicate_key.unwrap().updates.len(), 1);
    assert_eq!(or_action.unwrap().action, "ignore");
    assert_eq!(returning.unwrap().selections.len(), 2);
    assert_eq!(count(&end_modifiers), 1);
    assert!(with.is_some() && explain.unwrap().options.is_some());
    assert_eq!((replace, default_values), (None, None));
    assert!(top.is_none() && output.is_none());
}

#[test]
fn insert_sources_and_conflict_targets() {
    // ----- Rows from a query
    let copied = Insert::into("t")
        .replace()
        .from_select(recent_orders())
        .build();
    assert_eq!(copied.replace, Some(true));
    assert!(matches!(
        copied.values.as_deref(),
        Some(OperationNode::SelectQueryNode(_))
    ));

    // ----- Default values
    let empty = Insert::into("t").values(val(1)).default_values().build();
    assert_eq!(empty.default_values, Some(true));
    assert!(empty.values.is_none());

    // ----- Named constraint target
    let named = Insert::into("t")
        .on_constraint("t_pkey")
        .do_nothing()
        .build();
    let conflict = named.on_conflict.unwrap();
    assert_eq!(conflict.constraint.unwrap().name, "t_pkey");
    assert_eq!(conflict.do_nothing, Some(true));

    // ----- Expression target
    let by_expression = Insert::into("t")
        .on_conflict_expr(function("lower", "email"))
        .do_nothing()
        .build();
    let conflict = by_expression.on_conflict.unwrap();
    assert!(conflict.index_expression.is_some() && conflict.columns.is_none());
}

// -------------------- UPDATE --------------------

#[test]
fn update_fills_every_clause() {
    // ----- Execute
    let UpdateQueryNode {
        table,
        from,
        joins,
        filter,
        updates,
        returning,
        with,
        explain,
        end_modifiers,
        limit,
        top,
        output,
        order_by,
    } = Update::table("stock as s")
        .with("source", recent_orders())
        .set("qty", col("s.qty").sub(1))
        .set("seen", true)
        .from("orders")
        .left_join("notes", col("notes.id").eq(col("s.id")))
        .where_(col("s.id").eq(col("orders.id")))
        .order_by("s.id")
        .limit(5)
        .returning(all())
        .modifier("-- audit")
        .explain()
        .build();

    // ----- Verify
    assert!(matches!(*table.unwrap(), OperationNode::AliasNode(_)));
    assert_eq!(from.unwrap().froms.len(), 1);
    assert_eq!(count(&joins), 1);
    assert_eq!(count(&updates), 2);
    assert!(filter.is_some() && with.is_some() && explain.is_some());
    assert!(order_by.is_some() && limit.is_some() && returning.is_some());
    assert_eq!(count(&end_modifiers), 1);
    assert!(top.is_none() && output.is_none());
}

// -------------------- DELETE --------------------

#[test]
fn delete_fills_every_clause() {
    // ----- Execute
    let DeleteQueryNode {
        from,
        using,
        joins,
        filter,
        returning,
        with,
        order_by,
        limit,
        explain,
        end_modifiers,
        top,
        output,
    } = Delete::from("sessions")
        .and_from("tokens")
        .with("gone", recent_orders())
        .using(("users", "bans"))
        .inner_join("devices", col("devices.user_id").eq(col("users.id")))
        .where_(col("sessions.user_id").eq(col("users.id")))
        .order_by("sessions.id")
        .limit(100)
        .returning("sessions.id")
        .modifier("-- audit")
        .explain()
        .build();

    // ----- Verify
    assert_eq!(from.froms.len(), 2);
    assert_eq!(using.unwrap().tables.len(), 2);
    assert_eq!(count(&joins), 1);
    assert!(filter.is_some() && with.is_some() && explain.is_some());
    assert!(order_by.is_some() && limit.is_some() && returning.is_some());
    assert_eq!(count(&end_modifiers), 1);
    assert!(top.is_none() && output.is_none());
}

// -------------------- MERGE --------------------

#[test]
fn merge_fills_every_clause() {
    // ----- Execute
    let MergeQueryNode {
        into,
        using,
        whens,
        with,
        top,
        returning,
        output,
        explain,
        end_modifiers,
    } = Merge::into(table("stock").as_("t"))
        .with("fresh", recent_orders())
        .using("fresh as f", col("t.id").eq(col("f.id")))
        .when_matched()
        .and(col("f.qty").eq(0))
        .then_delete()
        .when_matched()
        .then_update(|update| update.set("qty", col("f.qty")))
        .when_not_matched()
        .then_insert(("id", "qty"), (col("f.id"), col("f.qty")))
        .when_not_matched_by_source()
        .then_do_nothing()
        .returning("t.id")
        .modifier("-- audit")
        .explain()
        .build();

    // ----- Verify
    assert!(matches!(into, MergeTargetNode::Alias(_)));
    assert_eq!(using.unwrap().join_type, JoinType::Using);
    let branches: Vec<_> = whens
        .unwrap()
        .iter()
        .map(|when| match &*when.condition {
            OperationNode::MatchedNode(m) => (m.not, m.by_source),
            OperationNode::AndNode(_) => (false, false),
            other => panic!("unexpected branch condition {other:?}"),
        })
        .collect();
    assert_eq!(
        branches,
        [(false, false), (false, false), (true, false), (true, true)]
    );
    assert!(with.is_some() && explain.is_some() && returning.is_some());
    assert_eq!(count(&end_modifiers), 1);
    assert!(top.is_none() && output.is_none());
}

// -------------------- Joins --------------------

#[test]
fn joins_cover_every_join_type() {
    let on = || col("a.id").eq(col("b.id"));
    let joins = [
        Join::inner("b", on()),
        Join::left("b", on()),
        Join::right("b", on()),
        Join::full("b", on()),
        Join::cross("b"),
        Join::inner_lateral("b", on()),
        Join::left_lateral("b", on()),
        Join::cross_lateral("b"),
        Join::cross_apply("b"),
        Join::outer_apply("b"),
    ];
    for join in joins {
        let node = JoinNode::from(join);
        let unconditional = matches!(
            node.join_type,
            JoinType::CrossJoin
                | JoinType::LateralCrossJoin
                | JoinType::CrossApply
                | JoinType::OuterApply
        );
        assert_eq!(node.on.is_none(), unconditional, "{:?}", node.join_type);
    }
}

// -------------------- Builder Re-entry --------------------

#[test]
fn a_built_node_reenters_its_builder() {
    let query = recent_orders();
    // `Select::from` names the FROM clause, so re-entry goes through `into`.
    let reentered: Select = query.clone().build().into();
    let extended = reentered.limit(1);
    assert_eq!(extended, query.limit(1));
}
