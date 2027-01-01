---
title: Inspect and change queries
label: Inspect queries
description: Walk through a finished query to check it or to change it.
icon: microscope
---

`build()` gives you the [tree](../getting-started/how-it-works.md) of a query. This page is for libraries and advanced uses.

## Look at a query

A visitor is called for every node. Implement only the methods for the nodes that interest you. This one collects the tables that a query uses:

```rust
use uniquery::{Select, col};
use uniquery::node::{
    TableNode,
    visitor::{OperationNodeVisitor, OperationNodeWalk, VisitControl},
};

#[derive(Default)]
struct Tables(Vec<String>);

impl OperationNodeVisitor for Tables {
    fn visit_table(&mut self, node: &TableNode) -> VisitControl {
        self.0.push(node.table.identifier.name.clone());
        VisitControl::Continue
    }
}

let query = Select::from("posts")
    .select("posts.title")
    .inner_join("users", col("users.id").eq(col("posts.author_id")))
    .build();

let mut tables = Tables::default();
let _ = query.walk(&mut tables);
assert!(tables.0.contains(&"users".to_owned()));
```

Each method says how to go on:

| Result | Effect |
|---|---|
| `Continue` | Visits what is inside the node |
| `SkipChildren` | Goes on with the next one |
| `Break` | Stops |

## Change a query

A transformer takes a tree and returns a new one. This one puts every table into a schema:

```rust
use uniquery::{Select, compiler::{PostgresDialect, SqlCompiler}};
use uniquery::node::{
    IdentifierNode, OperationNode, SchemableIdentifierNode, TableNode,
    transformer::OperationNodeTransformer,
};

struct InSchema(&'static str);

impl OperationNodeTransformer for InSchema {
    fn transform_table(&mut self, node: TableNode) -> TableNode {
        TableNode {
            table: SchemableIdentifierNode {
                schema: Some(IdentifierNode { name: self.0.to_owned() }),
                identifier: node.table.identifier,
            },
        }
    }
}

let query: OperationNode = Select::from("users").select("id").into();
let query = InSchema("tenant_1").transform_operation_node(query);

let compiled = PostgresDialect::compile_query(&query).unwrap();
assert_eq!(compiled.sql, r#"SELECT "id" FROM "tenant_1"."users""#);
```

If you replace a method but still want to change what is inside the node, call its `default_transform_...` version.
