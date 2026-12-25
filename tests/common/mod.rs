//! A set of syntax trees that together contain every kind of node, shared by
//! the visitor and transformer tests.

use uniquery::{builder::*, node::*};

/// Trees built with the public builders, plus the few nodes no builder makes.
pub fn corpus() -> Vec<OperationNode> {
    let mut trees = queries();
    trees.extend(schema_statements());
    trees.extend(nodes_without_builders());
    trees
}

// -------------------- Queries --------------------

fn queries() -> Vec<OperationNode> {
    let inner = || Select::from("u").select("id");
    let select = Select::from("app.users as u")
        .with(("w", ["id"]), inner())
        .select((
            "u.*",
            col("a").mul(col("b").add(1)).as_("m"),
            case().when(col("a").is_null()).then(1).else_(2).end(),
            cast(col("a"), ColumnDataType::Text),
            tuple((1, 2)).eq(tuple((3, 4))),
            exists(inner()).not(),
            function("lower", "name"),
            sum("x")
                .filter(col("x").gt(0))
                .over(window().partition_by("p").order_by("o")),
            col("d").json_get().key("k"),
            col("d").json_extract().at(0),
            sql("f({})", val(1)),
        ))
        .distinct()
        .inner_join("v", col("v.id").eq(col("u.id")).or(col("v.id").in_([1, 2])))
        .where_(col("a").eq(1).and(col("b").eq(2)))
        .group_by("a")
        .having(col("a").gt(0))
        .order_by(col("a").collate("nocase").nulls_last())
        .limit(1)
        .offset(2)
        .fetch_first(3)
        .union(inner())
        .for_update()
        .lock_of("u")
        .explain();
    let insert = Insert::into("t")
        .or_ignore()
        .columns(("a", "b"))
        .values((1, default_value()))
        .on_conflict("a")
        .where_(col("a").gt(0))
        .do_update(|u| u.set("b", 2).where_(col("b").lt(3)))
        .on_duplicate_key_update("b", 3)
        .returning("a");
    let update = Update::table("t").set("a", 1).from("u");
    let delete = Delete::from("t")
        .using("u")
        .where_(col("t.id").eq(col("u.id")));
    let merge = Merge::into("t")
        .using("s", col("t.id").eq(col("s.id")))
        .when_matched()
        .then_delete();
    vec![
        select.into(),
        insert.into(),
        update.into(),
        delete.into(),
        merge.into(),
    ]
}

// -------------------- Schema Statements --------------------

fn schema_statements() -> Vec<OperationNode> {
    let create = CreateTable::new("app.t")
        .column(
            Column::new("a", ColumnDataType::Integer)
                .default(1)
                .check(col("a").gt(0))
                .references(Reference::to("u", "id")),
        )
        .column(Column::new("b", ColumnDataType::Integer).generated_as(col("a")))
        .constraint(Constraint::primary_key("a").name("pk"))
        .constraint(Constraint::unique("b"))
        .constraint(Constraint::check(col("b").gt(0)))
        .constraint(Constraint::foreign_key("b", Reference::to("u", "id")))
        .index("i", "a");
    let alter = AlterTable::new("t")
        .add_column(Column::new("c", ColumnDataType::Text))
        .modify_column(Column::new("c", ColumnDataType::Text))
        .alter_column("c", |c| c.set_type(ColumnDataType::Text).set_default("x"))
        .drop_column("d")
        .rename_column("e", "f")
        .add_constraint(Constraint::unique("c"))
        .drop_constraint("old")
        .add_index("i", "c")
        .drop_index("j")
        .rename_constraint("x", "y");
    let raw = RawNode {
        sql_fragments: vec!["SELECT 1".into()],
        parameters: Vec::new(),
    };
    vec![
        create.into(),
        alter.into(),
        CreateIndex::new("i")
            .on("t")
            .columns("a")
            .where_(col("a").gt(0))
            .into(),
        DropIndex::new("i").into(),
        CreateView::new("v")
            .columns("a")
            .as_select(Select::from("t").select("a"))
            .into(),
        CreateView::new("v").as_raw(raw).into(),
        DropView::new("v").into(),
        RefreshMaterializedView::new("v").into(),
        DropTable::new("t").into(),
        CreateSchema::new("s").into(),
        DropSchema::new("s").into(),
        CreateType::new("m").as_enum(["a"]).into(),
        DropType::new("m").and("n").into(),
        AlterType::new("m").add_value("v").into(),
        AlterType::new("m").rename_value("a", "b").into(),
    ]
}

// -------------------- Nodes Without Builders --------------------

fn nodes_without_builders() -> Vec<OperationNode> {
    let column = || OperationNode::from(Expr::from(col("c")));
    let mut select = Select::from("t").select("a").build();
    select.top = Some(TopNode {
        expression: NumericLiteral::BigInt(1),
        modifiers: None,
    });
    let mut insert = Insert::into("t").values(val(1)).build();
    insert.output = Some(OutputNode {
        selections: vec![column()],
    });
    vec![
        select.into(),
        insert.into(),
        ListNode {
            items: vec![column()],
        }
        .into(),
        PrimitiveValueListNode {
            values: vec![SqlValue::Int(1)],
        }
        .into(),
    ]
}
