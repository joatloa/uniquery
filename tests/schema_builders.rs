use uniquery::{
    AlterTable, AlterType, CreateIndex, CreateSchema, CreateTable, CreateType, CreateView,
    DropIndex, DropSchema, DropTable, DropType, DropView, RefreshMaterializedView,
    builder::expr::col,
    node::{ColumnDataType, OnCommitAction, OperationNode, root::RootKind},
};

#[test]
fn schema_root_builders_create_the_expected_nodes() {
    let roots = [
        OperationNode::from(
            CreateTable::new("app.users").add_column("id", ColumnDataType::Integer),
        ),
        OperationNode::from(
            CreateIndex::new("users_id_idx")
                .on("app.users")
                .columns("id")
                .unique(),
        ),
        OperationNode::from(CreateSchema::new("app").if_not_exists()),
        OperationNode::from(CreateView::new("app.active_users").materialized()),
        OperationNode::from(RefreshMaterializedView::new("app.active_users").concurrently()),
        OperationNode::from(DropTable::new("app.users").if_exists().cascade()),
        OperationNode::from(DropIndex::new("app.users_id_idx").if_exists()),
        OperationNode::from(DropSchema::new("app").cascade()),
        OperationNode::from(DropView::new("app.active_users").materialized()),
        OperationNode::from(AlterTable::new("app.users").rename_column("id", "user_id")),
        OperationNode::from(CreateType::new("app.mood").as_enum(["calm", "busy"])),
        OperationNode::from(DropType::new("app.mood").and("app.status").if_exists()),
        OperationNode::from(AlterType::new("app.mood").add_value_after("sleepy", "calm")),
    ];

    let kinds = roots.map(|node| node.root_kind().unwrap());
    assert_eq!(kinds, RootKind::ALL[5..18]);
}

#[test]
fn schema_builders_preserve_chained_options_and_columns() {
    let table = CreateTable::new("users")
        .temporary()
        .if_not_exists()
        .on_commit(OnCommitAction::PreserveRows)
        .add_column("id", ColumnDataType::Integer)
        .build();
    assert_eq!(table.columns.len(), 1);
    assert_eq!(table.temporary, Some(true));
    assert_eq!(table.if_not_exists, Some(true));
    assert_eq!(table.on_commit, Some(OnCommitAction::PreserveRows));

    let index = CreateIndex::new("active_users_idx")
        .on("users")
        .columns(("id", "email"))
        .where_(col("active").eq(true))
        .build();
    assert_eq!(index.columns.unwrap().len(), 2);
    assert!(index.where_clause.is_some());
}
