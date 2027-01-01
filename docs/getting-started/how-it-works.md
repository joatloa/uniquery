---
title: How it works
description: From a builder to SQL, and what happens in between.
icon: lightbulb
---

<Diagram title="From a builder to your database">

```mermaid
flowchart LR
  builder["<b>Builder</b><br/>Select, Insert, ..."]:::yours --> tree["<b>Tree</b><br/>the query as data"]
  tree --> compiler["<b>Compiler</b><br/>for one database"] --> driver["<b>Your driver</b><br/>runs the SQL"]:::yours
```

</Diagram>

1. **A builder**, such as `Select`, collects what you ask for.
2. **A tree** holds the query as data. Each part is a node.
3. **A compiler** walks through the tree and writes SQL for one database.
4. **Your driver** sends the SQL and its parameters.

The query from the homepage is this tree:

<Diagram title="The tree of a select query">

```mermaid
flowchart TB
  query["Select"] --> columns["<b>columns</b><br/>id, email"] & from["<b>from</b><br/>users"] & where["<b>where</b>"]
  where --> equals["="]
  equals --> column["<b>column</b><br/>active"] & value["<b>value</b><br/>true"]
```

</Diagram>

## Why a tree?

Because nothing is text until the end:

- The same query can become SQL for [different databases](../guides/dialects.md).
- Mistakes are found before anything is sent.
- Code can [look at or change](../guides/inspect-queries.md) a finished query, for example to add a condition to every one.

You don't need to know the tree to use Uniquery. The builders hide it.
