use uniquery::node::visitor::{OperationNodeVisitor, VisitControl, walk};
use uniquery::node::*;

// -------------------- Result --------------------

#[derive(Debug, Clone, PartialEq)]
pub struct CompiledQuery {
    pub sql: String,
    pub parameters: Vec<SqlValue>,
}

// -------------------- Error --------------------

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SqliteCompileError(pub String);

impl std::fmt::Display for SqliteCompileError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.0)
    }
}
impl std::error::Error for SqliteCompileError {}

// -------------------- Result --------------------

#[derive(Default)]
pub struct SqliteVisitor {
    sql: String,
    parameters: Vec<SqlValue>,
    error: Option<String>,
}

impl SqliteVisitor {
    pub fn compile(mut self, root: &OperationNode) -> Result<CompiledQuery, SqliteCompileError> {
        let control = walk(&mut self, root);

        if control == VisitControl::Break && self.error.is_none() {
            self.error = Some("SQLite compilation stopped unexpectedly".into());
        }

        if let Some(error) = self.error {
            return Err(SqliteCompileError(error));
        }

        Ok(CompiledQuery {
            sql: self.sql,
            parameters: self.parameters,
        })
    }

    fn push(&mut self, value: &str) {
        self.sql.push_str(value);
    }

    fn unsupported(&mut self, node: &str) -> VisitControl {
        if self.error.is_none() {
            self.error = Some(format!(
                "{node} is not supported by the SQLite example compiler"
            ));
        }

        VisitControl::SkipChildren
    }

    fn emit_op(&mut self, node: &OperationNode) {
        if self.error.is_none() {
            let _ = walk(self, node);
        }
    }

    fn emit<T>(&mut self, node: &T)
    where
        T: Clone + Into<OperationNode>,
    {
        self.emit_op(&node.clone().into());
    }

    fn emit_list<T>(&mut self, nodes: &[T])
    where
        T: Clone + Into<OperationNode>,
    {
        for (i, node) in nodes.iter().enumerate() {
            if i > 0 {
                self.push(", ");
            }

            self.emit(node);
        }
    }

    fn identifier(&mut self, name: &str) {
        self.push("\"");
        self.push(&name.replace('"', "\"\""));
        self.push("\"");
    }

    fn emit_sql_value(&mut self, value: &SqlValue) {
        self.parameters.push(value.clone());
        self.push("?");
    }
}

fn foreign_action(action: OnModifyForeignAction) -> &'static str {
    match action {
        OnModifyForeignAction::Cascade => "cascade",
        OnModifyForeignAction::NoAction => "no action",
        OnModifyForeignAction::Restrict => "restrict",
        OnModifyForeignAction::SetDefault => "set default",
        OnModifyForeignAction::SetNull => "set null",
    }
}

impl OperationNodeVisitor for SqliteVisitor {
    fn visit_identifier(&mut self, node: &IdentifierNode) -> VisitControl {
        self.identifier(&node.name);
        VisitControl::SkipChildren
    }
    fn visit_schemable_identifier(&mut self, node: &SchemableIdentifierNode) -> VisitControl {
        if let Some(schema) = &node.schema {
            self.emit(schema);
            self.push(".");
        }
        self.emit(&node.identifier);
        VisitControl::SkipChildren
    }
    fn visit_raw(&mut self, node: &RawNode) -> VisitControl {
        for (i, fragment) in node.sql_fragments.iter().enumerate() {
            self.push(fragment);
            if let Some(parameter) = node.parameters.get(i) {
                self.emit_op(parameter);
            }
        }
        if node.parameters.len() > node.sql_fragments.len() {
            for parameter in &node.parameters[node.sql_fragments.len()..] {
                self.emit_op(parameter);
            }
        }
        VisitControl::SkipChildren
    }
    fn visit_reference(&mut self, node: &ReferenceNode) -> VisitControl {
        if let Some(table) = &node.table {
            self.emit(table);
            self.push(".");
        }
        match &node.column {
            ReferenceColumnNode::Column(column) => self.emit(column),
            ReferenceColumnNode::SelectAll(_) => self.push("*"),
        }
        VisitControl::SkipChildren
    }
    fn visit_column(&mut self, node: &ColumnNode) -> VisitControl {
        self.emit(&node.column);
        VisitControl::SkipChildren
    }
    fn visit_table(&mut self, node: &TableNode) -> VisitControl {
        self.emit(&node.table);
        VisitControl::SkipChildren
    }
    fn visit_alias(&mut self, node: &AliasNode) -> VisitControl {
        self.emit_op(&node.node);
        self.push(" as ");
        self.emit_op(&node.alias);
        VisitControl::SkipChildren
    }
    fn visit_select_all(&mut self, _node: &SelectAllNode) -> VisitControl {
        self.push("*");
        VisitControl::SkipChildren
    }
    fn visit_value(&mut self, node: &ValueNode) -> VisitControl {
        if node.immediate == Some(true) {
            match &node.value {
                SqlValue::Null => self.push("null"),
                SqlValue::Bool(v) => self.push(if *v { "1" } else { "0" }),
                SqlValue::Int(v) => self.push(&v.to_string()),
                SqlValue::Float(v) => self.push(&v.to_string()),
                SqlValue::BigInt(v) => self.push(&v.to_string()),
                SqlValue::String(v) => {
                    self.push("'");
                    self.push(&v.replace('\'', "''"));
                    self.push("'");
                }
                _ => {
                    self.error = Some("SQLite immediate values support only scalar values".into());
                }
            }
        } else {
            self.emit_sql_value(&node.value);
        }
        VisitControl::SkipChildren
    }
    fn visit_value_list(&mut self, node: &ValueListNode) -> VisitControl {
        self.push("(");
        self.emit_list(&node.values);
        self.push(")");
        VisitControl::SkipChildren
    }
    fn visit_primitive_value_list(&mut self, node: &PrimitiveValueListNode) -> VisitControl {
        self.push("(");
        for (i, value) in node.values.iter().enumerate() {
            if i > 0 {
                self.push(", ");
            }
            self.emit_sql_value(value);
        }
        self.push(")");
        VisitControl::SkipChildren
    }
    fn visit_list(&mut self, node: &ListNode) -> VisitControl {
        self.push("(");
        self.emit_list(&node.items);
        self.push(")");
        VisitControl::SkipChildren
    }
    fn visit_default_insert_value(&mut self, _node: &DefaultInsertValueNode) -> VisitControl {
        self.push("null");
        VisitControl::SkipChildren
    }
    fn visit_default_value(&mut self, node: &DefaultValueNode) -> VisitControl {
        self.push("default ");
        self.emit_op(&node.default_value);
        VisitControl::SkipChildren
    }
    fn visit_and(&mut self, node: &AndNode) -> VisitControl {
        self.emit_op(&node.left);
        self.push(" and ");
        self.emit_op(&node.right);
        VisitControl::SkipChildren
    }
    fn visit_or(&mut self, node: &OrNode) -> VisitControl {
        self.emit_op(&node.left);
        self.push(" or ");
        self.emit_op(&node.right);
        VisitControl::SkipChildren
    }
    fn visit_parens(&mut self, node: &ParensNode) -> VisitControl {
        self.push("(");
        self.emit_op(&node.node);
        self.push(")");
        VisitControl::SkipChildren
    }
    fn visit_operator(&mut self, node: &OperatorNode) -> VisitControl {
        self.push(node.operator.as_str());
        VisitControl::SkipChildren
    }
    fn visit_binary_operation(&mut self, node: &BinaryOperationNode) -> VisitControl {
        self.emit_op(&node.left_operand);
        self.push(" ");
        self.emit_op(&node.operator);
        self.push(" ");
        self.emit_op(&node.right_operand);
        VisitControl::SkipChildren
    }
    fn visit_unary_operation(&mut self, node: &UnaryOperationNode) -> VisitControl {
        self.emit_op(&node.operator);
        self.push(" ");
        self.emit_op(&node.operand);
        VisitControl::SkipChildren
    }
    fn visit_function(&mut self, node: &FunctionNode) -> VisitControl {
        self.push(&node.func);
        self.push("(");
        self.emit_list(&node.arguments);
        self.push(")");
        VisitControl::SkipChildren
    }
    fn visit_aggregate_function(&mut self, node: &AggregateFunctionNode) -> VisitControl {
        self.push(&node.func);
        self.push("(");

        if node.distinct == Some(true) {
            self.push("distinct ");
        }

        self.emit_list(&node.aggregated);
        self.push(")");

        if let Some(filter) = &node.filter {
            self.push(" filter (");
            self.emit(filter);
            self.push(")");
        }

        if let Some(over) = &node.over {
            self.push(" ");
            self.emit(over);
        }

        VisitControl::SkipChildren
    }
    fn visit_over(&mut self, node: &OverNode) -> VisitControl {
        self.push("over (");
        let mut sep = false;
        if let Some(partition) = &node.partition_by {
            self.emit(partition);
            sep = true;
        }
        if let Some(order) = &node.order_by {
            if sep {
                self.push(" ");
            }
            self.emit(order);
        }
        self.push(")");
        VisitControl::SkipChildren
    }
    fn visit_partition_by(&mut self, node: &PartitionByNode) -> VisitControl {
        self.push("partition by ");
        self.emit_list(&node.items);
        VisitControl::SkipChildren
    }
    fn visit_partition_by_item(&mut self, node: &PartitionByItemNode) -> VisitControl {
        match &node.partition_by {
            SimpleReferenceExpressionNode::Column(c) => self.emit(c),
            SimpleReferenceExpressionNode::Reference(r) => self.emit(r),
        }
        VisitControl::SkipChildren
    }
    fn visit_case(&mut self, node: &CaseNode) -> VisitControl {
        self.push("case");
        if let Some(value) = &node.value {
            self.push(" ");
            self.emit_op(value);
        }
        if let Some(whens) = &node.when {
            for when in whens {
                self.push(" ");
                self.emit(when);
            }
        }
        if let Some(otherwise) = &node.else_result {
            self.push(" else ");
            self.emit_op(otherwise);
        }
        self.push(" end");
        VisitControl::SkipChildren
    }
    fn visit_when(&mut self, node: &WhenNode) -> VisitControl {
        self.push("when ");
        self.emit_op(&node.condition);
        if let Some(result) = &node.result {
            self.push(" then ");
            self.emit_op(result);
        }
        VisitControl::SkipChildren
    }
    fn visit_cast(&mut self, node: &CastNode) -> VisitControl {
        self.push("cast(");
        self.emit_op(&node.expression);
        self.push(" as ");
        self.emit_op(&node.data_type);
        self.push(")");
        VisitControl::SkipChildren
    }
    fn visit_collate(&mut self, node: &CollateNode) -> VisitControl {
        self.push("collate ");
        self.emit(&node.collation);
        VisitControl::SkipChildren
    }
    fn visit_tuple(&mut self, node: &TupleNode) -> VisitControl {
        self.push("(");
        self.emit_list(&node.values);
        self.push(")");
        VisitControl::SkipChildren
    }

    fn visit_select_query(&mut self, node: &SelectQueryNode) -> VisitControl {
        if node.distinct_on.as_ref().is_some_and(|v| !v.is_empty()) {
            self.error = Some("SQLite does not support DISTINCT ON".into());
        }

        if node.fetch.is_some() || node.top.is_some() {
            self.error = Some("FETCH and TOP modifiers are not supported by SQLite".into());
        }

        if let Some(with) = &node.with {
            self.emit(with);
            self.push(" ");
        }

        if let Some(explain) = &node.explain {
            self.emit(explain);
            self.push(" ");
        }

        self.push("select ");

        if let Some(modifiers) = &node.front_modifiers {
            for modifier in modifiers {
                self.emit(modifier);
                self.push(" ");
            }
        }

        if let Some(selections) = &node.selections {
            self.emit_list(selections);
        } else {
            self.push("*");
        }

        if let Some(from) = &node.from {
            self.push(" ");
            self.emit(from);
        }

        if let Some(joins) = &node.joins {
            for join in joins {
                self.push(" ");
                self.emit(join);
            }
        }

        if let Some(filter) = &node.filter {
            self.push(" ");
            self.emit(filter);
        }

        if let Some(group) = &node.group_by {
            self.push(" ");
            self.emit(group);
        }

        if let Some(having) = &node.having {
            self.push(" ");
            self.emit(having);
        }

        if let Some(order) = &node.order_by {
            self.push(" ");
            self.emit(order);
        }

        if let Some(limit) = &node.limit {
            self.push(" ");
            self.emit(limit);
        }

        if let Some(offset) = &node.offset {
            self.push(" ");
            self.emit(offset);
        }

        if let Some(sets) = &node.set_operations {
            for set in sets {
                self.push(" ");
                self.emit(set);
            }
        }

        if let Some(modifiers) = &node.end_modifiers {
            for modifier in modifiers {
                self.push(" ");
                self.emit(modifier);
            }
        }

        VisitControl::SkipChildren
    }
    fn visit_insert_query(&mut self, node: &InsertQueryNode) -> VisitControl {
        if node.top.is_some()
            || node.output.is_some()
            || node.end_modifiers.as_ref().is_some_and(|v| !v.is_empty())
        {
            self.error = Some(
                "TOP, OUTPUT, and trailing modifiers are not supported for SQLite INSERT".into(),
            );
        }

        if let Some(with) = &node.with {
            self.emit(with);
            self.push(" ");
        }

        if let Some(explain) = &node.explain {
            self.emit(explain);
            self.push(" ");
        }

        if node.replace == Some(true) {
            self.push("insert or replace into ");
        } else {
            self.push("insert ");

            if let Some(action) = &node.or_action {
                self.emit(action);
                self.push(" ");
            }

            self.push("into ");
        }

        if let Some(table) = &node.into {
            self.emit(table);
        }

        if let Some(columns) = &node.columns {
            self.push(" (");
            self.emit_list(columns);
            self.push(")");
        }

        if node.default_values == Some(true) {
            self.push(" default values");
        } else if let Some(values) = &node.values {
            self.push(" ");
            self.emit_op(values);
        }

        if let Some(conflict) = &node.on_conflict {
            self.push(" ");
            self.emit(conflict);
        }

        if let Some(dup) = &node.on_duplicate_key {
            self.push(" ");
            self.emit(dup);
        }

        if let Some(returning) = &node.returning {
            self.push(" ");
            self.emit(returning);
        }

        VisitControl::SkipChildren
    }
    fn visit_update_query(&mut self, node: &UpdateQueryNode) -> VisitControl {
        if node.explain.is_some()
            || node.top.is_some()
            || node.output.is_some()
            || node.end_modifiers.as_ref().is_some_and(|v| !v.is_empty())
        {
            self.error = Some(
                "EXPLAIN, TOP, OUTPUT, and trailing modifiers are not supported for SQLite UPDATE"
                    .into(),
            );
        }

        if let Some(with) = &node.with {
            self.emit(with);
            self.push(" ");
        }

        self.push("update ");

        if let Some(table) = &node.table {
            self.emit_op(table);
        }

        if let Some(updates) = &node.updates {
            self.push(" set ");
            self.emit_list(updates);
        }

        if let Some(from) = &node.from {
            self.push(" ");
            self.emit(from);
        }

        if let Some(joins) = &node.joins {
            for join in joins {
                self.push(" ");
                self.emit(join);
            }
        }

        if let Some(filter) = &node.filter {
            self.push(" ");
            self.emit(filter);
        }

        if let Some(order) = &node.order_by {
            self.push(" ");
            self.emit(order);
        }

        if let Some(limit) = &node.limit {
            self.push(" ");
            self.emit(limit);
        }

        if let Some(returning) = &node.returning {
            self.push(" ");
            self.emit(returning);
        }

        VisitControl::SkipChildren
    }
    fn visit_delete_query(&mut self, node: &DeleteQueryNode) -> VisitControl {
        if node.explain.is_some()
            || node.output.is_some()
            || node.end_modifiers.as_ref().is_some_and(|v| !v.is_empty())
        {
            self.error = Some(
                "EXPLAIN, OUTPUT, and trailing modifiers are not supported for SQLite DELETE"
                    .into(),
            );
        }

        if let Some(with) = &node.with {
            self.emit(with);
            self.push(" ");
        }

        self.push("delete ");

        if let Some(top) = &node.top {
            self.emit(top);
            self.push(" ");
        }

        self.push("from ");
        self.emit(&node.from);

        if let Some(using) = &node.using {
            self.push(" ");
            self.emit(using);
        }

        if let Some(joins) = &node.joins {
            for join in joins {
                self.push(" ");
                self.emit(join);
            }
        }

        if let Some(filter) = &node.filter {
            self.push(" ");
            self.emit(filter);
        }

        if let Some(order) = &node.order_by {
            self.push(" ");
            self.emit(order);
        }

        if let Some(limit) = &node.limit {
            self.push(" ");
            self.emit(limit);
        }

        if let Some(returning) = &node.returning {
            self.push(" ");
            self.emit(returning);
        }

        VisitControl::SkipChildren
    }
    fn visit_selection(&mut self, node: &SelectionNode) -> VisitControl {
        match &node.selection {
            SelectionExpressionNode::Column(n) => self.emit(n),
            SelectionExpressionNode::Reference(n) => self.emit(n),
            SelectionExpressionNode::Alias(n) => self.emit(n),
            SelectionExpressionNode::SelectAll(n) => self.emit(n),
        }
        VisitControl::SkipChildren
    }
    fn visit_from(&mut self, node: &FromNode) -> VisitControl {
        self.push("from ");
        self.emit_list(&node.froms);
        VisitControl::SkipChildren
    }
    fn visit_join(&mut self, node: &JoinNode) -> VisitControl {
        let join_sql = match node.join_type {
            JoinType::InnerJoin => "inner join ",
            JoinType::LeftJoin => "left join ",
            JoinType::RightJoin => "right join ",
            JoinType::FullJoin => "full join ",
            JoinType::CrossJoin => "cross join ",
            _ => {
                self.error = Some("SQLite does not support this join type".into());
                "join "
            }
        };
        self.push(join_sql);
        self.emit_op(&node.table);
        if let Some(on) = &node.on {
            self.push(" ");
            self.emit(on);
        }
        VisitControl::SkipChildren
    }
    fn visit_on(&mut self, node: &OnNode) -> VisitControl {
        self.push("on ");
        self.emit_op(&node.on);
        VisitControl::SkipChildren
    }
    fn visit_using(&mut self, node: &UsingNode) -> VisitControl {
        self.push("using ");
        self.emit_list(&node.tables);
        VisitControl::SkipChildren
    }
    fn visit_where(&mut self, node: &WhereNode) -> VisitControl {
        self.push("where ");
        self.emit_op(&node.filter);
        VisitControl::SkipChildren
    }
    fn visit_having(&mut self, node: &HavingNode) -> VisitControl {
        self.push("having ");
        self.emit_op(&node.having);
        VisitControl::SkipChildren
    }
    fn visit_group_by(&mut self, node: &GroupByNode) -> VisitControl {
        self.push("group by ");
        self.emit_list(&node.items);
        VisitControl::SkipChildren
    }
    fn visit_group_by_item(&mut self, node: &GroupByItemNode) -> VisitControl {
        self.emit_op(&node.group_by);
        VisitControl::SkipChildren
    }
    fn visit_order_by(&mut self, node: &OrderByNode) -> VisitControl {
        self.push("order by ");
        self.emit_list(&node.items);
        VisitControl::SkipChildren
    }
    fn visit_order_by_item(&mut self, node: &OrderByItemNode) -> VisitControl {
        self.emit_op(&node.order_by);
        if let Some(direction) = &node.direction {
            self.push(" ");
            self.emit_op(direction);
        }
        if let Some(collation) = &node.collation {
            self.push(" ");
            self.emit(collation);
        }
        if let Some(nulls) = &node.nulls {
            self.push(match nulls {
                NullsOrder::First => " nulls first",
                NullsOrder::Last => " nulls last",
            });
        }
        VisitControl::SkipChildren
    }
    fn visit_limit(&mut self, node: &LimitNode) -> VisitControl {
        self.push("limit ");
        self.emit_op(&node.limit);
        VisitControl::SkipChildren
    }
    fn visit_offset(&mut self, node: &OffsetNode) -> VisitControl {
        self.push("offset ");
        self.emit_op(&node.offset);
        VisitControl::SkipChildren
    }
    fn visit_returning(&mut self, node: &ReturningNode) -> VisitControl {
        self.push("returning ");
        self.emit_list(&node.selections);
        VisitControl::SkipChildren
    }
    fn visit_with(&mut self, node: &WithNode) -> VisitControl {
        self.push("with ");
        if node.recursive == Some(true) {
            self.push("recursive ");
        }
        for (i, cte) in node.expressions.iter().enumerate() {
            if i > 0 {
                self.push(", ");
            }
            self.emit(cte);
        }
        VisitControl::SkipChildren
    }
    fn visit_common_table_expression(&mut self, node: &CommonTableExpressionNode) -> VisitControl {
        self.emit(&node.name);
        self.push(" as (");
        self.emit_op(&node.expression);
        self.push(")");
        VisitControl::SkipChildren
    }
    fn visit_common_table_expression_name(
        &mut self,
        node: &CommonTableExpressionNameNode,
    ) -> VisitControl {
        self.emit(&node.table);
        if let Some(columns) = &node.columns {
            self.push(" (");
            self.emit_list(columns);
            self.push(")");
        }
        VisitControl::SkipChildren
    }
    fn visit_values(&mut self, node: &ValuesNode) -> VisitControl {
        self.push("values ");
        for (i, item) in node.values.iter().enumerate() {
            if i > 0 {
                self.push(", ");
            }
            match item {
                ValuesItemNode::ValueList(n) => self.emit(n),
                ValuesItemNode::PrimitiveValueList(n) => self.emit(n),
            }
        }
        VisitControl::SkipChildren
    }
    fn visit_set_operation(&mut self, node: &SetOperationNode) -> VisitControl {
        self.push(match node.operator {
            SetOperator::Union => "union",
            SetOperator::Intersect => "intersect",
            SetOperator::Except => "except",
        });
        if node.all {
            self.push(" all");
        }
        self.push(" ");
        self.emit_op(&node.expression);
        VisitControl::SkipChildren
    }
    fn visit_on_conflict(&mut self, node: &OnConflictNode) -> VisitControl {
        if node.constraint.is_some()
            || node.index_expression.is_some()
            || node.index_where.is_some()
        {
            self.error =
                Some("SQLite ON CONFLICT supports column targets only in this compiler".into());
        }
        self.push("on conflict");
        if let Some(columns) = &node.columns {
            self.push(" (");
            self.emit_list(columns);
            self.push(")");
        }
        if node.do_nothing == Some(true) {
            self.push(" do nothing");
        } else if let Some(updates) = &node.updates {
            self.push(" do update set ");
            self.emit_list(updates);
            if let Some(w) = &node.update_where {
                self.push(" ");
                self.emit(w);
            }
        }
        VisitControl::SkipChildren
    }
    fn visit_on_duplicate_key(&mut self, _node: &OnDuplicateKeyNode) -> VisitControl {
        self.unsupported("OnDuplicateKeyNode (MySQL-specific)")
    }
    fn visit_or_action(&mut self, node: &OrActionNode) -> VisitControl {
        self.push("or ");
        self.push(&node.action.to_lowercase());
        VisitControl::SkipChildren
    }
    fn visit_select_modifier(&mut self, node: &SelectModifierNode) -> VisitControl {
        if let Some(modifier) = node.modifier {
            let modifier_sql = match modifier {
                SelectModifier::Distinct => "distinct",
                _ => {
                    self.error = Some("SQLite does not support this SELECT modifier".into());
                    ""
                }
            };
            self.push(modifier_sql);
        }
        if let Some(raw) = &node.raw_modifier {
            self.emit_op(raw);
        }
        VisitControl::SkipChildren
    }
    fn visit_explain(&mut self, _node: &ExplainNode) -> VisitControl {
        self.push("explain query plan");
        VisitControl::SkipChildren
    }
    fn visit_column_update(&mut self, node: &ColumnUpdateNode) -> VisitControl {
        self.emit_op(&node.column);
        self.push(" = ");
        self.emit_op(&node.value);
        VisitControl::SkipChildren
    }

    fn visit_create_table(&mut self, node: &CreateTableNode) -> VisitControl {
        self.push("create ");
        if node.temporary == Some(true) {
            self.push("temp ");
        }
        self.push("table ");
        if node.if_not_exists == Some(true) {
            self.push("if not exists ");
        }
        self.emit(&node.table);
        self.push(" (");
        let mut first = true;
        for column in &node.columns {
            if !first {
                self.push(", ");
            }
            first = false;
            self.emit(column);
        }
        if let Some(constraints) = &node.constraints {
            for constraint in constraints {
                if !first {
                    self.push(", ");
                }
                first = false;
                match constraint {
                    ConstraintNode::PrimaryKey(n) => self.emit(n),
                    ConstraintNode::Unique(n) => self.emit(n),
                    ConstraintNode::Check(n) => self.emit(n),
                    ConstraintNode::ForeignKey(n) => self.emit(n),
                }
            }
        }
        if node.indexes.as_ref().is_some_and(|v| !v.is_empty()) {
            self.error = Some("SQLite does not support indexes declared inside CREATE TABLE; create them separately".into());
        }
        self.push(")");
        if let Some(query) = &node.select_query {
            self.push(" as ");
            self.emit_op(query);
        }
        VisitControl::SkipChildren
    }
    fn visit_column_definition(&mut self, node: &ColumnDefinitionNode) -> VisitControl {
        self.emit(&node.column);
        self.push(" ");
        self.emit_op(&node.data_type);
        if node.primary_key == Some(true) {
            self.push(" primary key");
        }
        if node.auto_increment == Some(true) {
            self.push(" autoincrement");
        }
        if node.not_null == Some(true) {
            self.push(" not null");
        }
        if node.unique == Some(true) {
            self.push(" unique");
        }
        if let Some(default) = &node.default_to {
            self.push(" ");
            self.emit(default);
        }
        if let Some(references) = &node.references {
            self.push(" ");
            self.emit(references);
        }
        if let Some(check) = &node.check {
            self.push(" ");
            self.emit(check);
        }
        if let Some(generated) = &node.generated {
            self.push(" ");
            self.emit(generated);
        }
        VisitControl::SkipChildren
    }
    fn visit_add_column(&mut self, node: &AddColumnNode) -> VisitControl {
        self.push("add column ");
        self.emit(&node.column);
        VisitControl::SkipChildren
    }
    fn visit_drop_table(&mut self, node: &DropTableNode) -> VisitControl {
        self.push("drop table ");
        if node.if_exists == Some(true) {
            self.push("if exists ");
        }
        self.emit(&node.table);
        VisitControl::SkipChildren
    }
    fn visit_data_type(&mut self, node: &DataTypeNode) -> VisitControl {
        let name = match node.data_type {
            ColumnDataType::Varchar => "varchar",
            ColumnDataType::Char => "char",
            ColumnDataType::Text => "text",
            ColumnDataType::Integer
            | ColumnDataType::Int4
            | ColumnDataType::Int8
            | ColumnDataType::BigInt
            | ColumnDataType::Serial
            | ColumnDataType::BigSerial => "integer",
            ColumnDataType::Int2 | ColumnDataType::SmallInt => "smallint",
            ColumnDataType::Boolean => "boolean",
            ColumnDataType::Real | ColumnDataType::Float4 => "real",
            ColumnDataType::DoublePrecision | ColumnDataType::Float8 => "real",
            ColumnDataType::Decimal | ColumnDataType::Numeric => "numeric",
            ColumnDataType::Binary | ColumnDataType::Bytea | ColumnDataType::Blob => "blob",
            ColumnDataType::Date => "date",
            ColumnDataType::DateTime | ColumnDataType::Timestamp | ColumnDataType::DateTime2 => {
                "datetime"
            }
            ColumnDataType::Time => "time",
            ColumnDataType::TimestampTz | ColumnDataType::TimeTz => "text",
            ColumnDataType::Uuid => "text",
            ColumnDataType::Json | ColumnDataType::Jsonb => "text",
            ColumnDataType::VarBinary => "blob",
            ColumnDataType::VarcharN(n) => {
                self.push(&format!("varchar({n})"));
                return VisitControl::SkipChildren;
            }
            ColumnDataType::CharN(n) => {
                self.push(&format!("char({n})"));
                return VisitControl::SkipChildren;
            }
            ColumnDataType::DecimalN(p, s) | ColumnDataType::NumericN(p, s) => {
                self.push(&format!("numeric({p}, {s})"));
                return VisitControl::SkipChildren;
            }
            ColumnDataType::BinaryN(n) | ColumnDataType::VarBinaryN(n) => {
                self.push(&format!("blob({n})"));
                return VisitControl::SkipChildren;
            }
            ColumnDataType::DateTimeN(n)
            | ColumnDataType::DateTime2N(n)
            | ColumnDataType::TimeN(n)
            | ColumnDataType::TimeTzN(n)
            | ColumnDataType::TimestampN(n)
            | ColumnDataType::TimestampTzN(n) => {
                self.push(&format!("datetime({n})"));
                return VisitControl::SkipChildren;
            }
            _ => {
                self.error = Some("This data type has no SQLite equivalent".into());
                "text"
            }
        };
        self.push(name);
        VisitControl::SkipChildren
    }
    fn visit_create_index(&mut self, node: &CreateIndexNode) -> VisitControl {
        self.push("create ");
        if node.unique == Some(true) {
            self.push("unique ");
        }
        self.push("index ");
        if node.if_not_exists == Some(true) {
            self.push("if not exists ");
        }
        self.emit(&node.name);
        if let Some(table) = &node.table {
            self.push(" on ");
            self.emit(table);
        }
        self.push(" (");
        if let Some(columns) = &node.columns {
            self.emit_list(columns);
        }
        self.push(")");
        if let Some(where_clause) = &node.where_clause {
            self.push(" ");
            self.emit(where_clause);
        }
        VisitControl::SkipChildren
    }
    fn visit_drop_index(&mut self, node: &DropIndexNode) -> VisitControl {
        self.push("drop index ");
        if node.if_exists == Some(true) {
            self.push("if exists ");
        }
        self.emit(&node.name);
        VisitControl::SkipChildren
    }
    fn visit_references(&mut self, node: &ReferencesNode) -> VisitControl {
        self.push("references ");
        self.emit(&node.table);
        self.push(" (");
        self.emit_list(&node.columns);
        self.push(")");
        if let Some(action) = node.on_delete {
            self.push(" on delete ");
            self.push(foreign_action(action));
        }
        if let Some(action) = node.on_update {
            self.push(" on update ");
            self.push(foreign_action(action));
        }
        VisitControl::SkipChildren
    }
    fn visit_primary_key_constraint(&mut self, node: &PrimaryKeyConstraintNode) -> VisitControl {
        if let Some(name) = &node.name {
            self.push("constraint ");
            self.emit(name);
            self.push(" ");
        }
        self.push("primary key (");
        self.emit_list(&node.columns);
        self.push(")");
        VisitControl::SkipChildren
    }
    fn visit_unique_constraint(&mut self, node: &UniqueConstraintNode) -> VisitControl {
        if let Some(name) = &node.name {
            self.push("constraint ");
            self.emit(name);
            self.push(" ");
        }
        self.push("unique (");
        self.emit_list(&node.columns);
        self.push(")");
        VisitControl::SkipChildren
    }
    fn visit_check_constraint(&mut self, node: &CheckConstraintNode) -> VisitControl {
        if let Some(name) = &node.name {
            self.push("constraint ");
            self.emit(name);
            self.push(" ");
        }
        self.push("check (");
        self.emit_op(&node.expression);
        self.push(")");
        VisitControl::SkipChildren
    }
    fn visit_foreign_key_constraint(&mut self, node: &ForeignKeyConstraintNode) -> VisitControl {
        if let Some(name) = &node.name {
            self.push("constraint ");
            self.emit(name);
            self.push(" ");
        }
        self.push("foreign key (");
        self.emit_list(&node.columns);
        self.push(") ");
        self.emit(&node.references);
        VisitControl::SkipChildren
    }
    fn visit_drop_column(&mut self, node: &DropColumnNode) -> VisitControl {
        self.push("drop column ");
        self.emit(&node.column);
        VisitControl::SkipChildren
    }

    // ----- Unsupported
    fn visit_json_reference(&mut self, _node: &JSONReferenceNode) -> VisitControl {
        self.unsupported("JSONReferenceNode")
    }
    fn visit_json_path(&mut self, _node: &JSONPathNode) -> VisitControl {
        self.unsupported("JSONPathNode")
    }
    fn visit_json_path_leg(&mut self, _node: &JSONPathLegNode) -> VisitControl {
        self.unsupported("JSONPathLegNode")
    }
    fn visit_json_operator_chain(&mut self, _node: &JSONOperatorChainNode) -> VisitControl {
        self.unsupported("JSONOperatorChainNode")
    }
    fn visit_merge_query(&mut self, _node: &MergeQueryNode) -> VisitControl {
        self.unsupported("MergeQueryNode")
    }
    fn visit_output(&mut self, _node: &OutputNode) -> VisitControl {
        self.unsupported("OutputNode")
    }
    fn visit_top(&mut self, _node: &TopNode) -> VisitControl {
        self.unsupported("TopNode")
    }
    fn visit_fetch(&mut self, _node: &FetchNode) -> VisitControl {
        self.unsupported("FetchNode")
    }
    fn visit_matched(&mut self, _node: &MatchedNode) -> VisitControl {
        self.unsupported("MatchedNode")
    }
    fn visit_add_index(&mut self, _node: &AddIndexNode) -> VisitControl {
        self.unsupported("AddIndexNode")
    }
    fn visit_create_schema(&mut self, _node: &CreateSchemaNode) -> VisitControl {
        self.unsupported("CreateSchemaNode")
    }
    fn visit_drop_schema(&mut self, _node: &DropSchemaNode) -> VisitControl {
        self.unsupported("DropSchemaNode")
    }
    fn visit_alter_table(&mut self, _node: &AlterTableNode) -> VisitControl {
        self.unsupported("AlterTableNode")
    }
    fn visit_modify_column(&mut self, _node: &ModifyColumnNode) -> VisitControl {
        self.unsupported("ModifyColumnNode")
    }
    fn visit_rename_column(&mut self, _node: &RenameColumnNode) -> VisitControl {
        self.unsupported("RenameColumnNode")
    }
    fn visit_alter_column(&mut self, _node: &AlterColumnNode) -> VisitControl {
        self.unsupported("AlterColumnNode")
    }
    fn visit_add_constraint(&mut self, _node: &AddConstraintNode) -> VisitControl {
        self.unsupported("AddConstraintNode")
    }
    fn visit_drop_constraint(&mut self, _node: &DropConstraintNode) -> VisitControl {
        self.unsupported("DropConstraintNode")
    }
    fn visit_rename_constraint(&mut self, _node: &RenameConstraintNode) -> VisitControl {
        self.unsupported("RenameConstraintNode")
    }
    fn visit_create_view(&mut self, _node: &CreateViewNode) -> VisitControl {
        self.unsupported("CreateViewNode")
    }
    fn visit_refresh_materialized_view(
        &mut self,
        _node: &RefreshMaterializedViewNode,
    ) -> VisitControl {
        self.unsupported("RefreshMaterializedViewNode")
    }
    fn visit_drop_view(&mut self, _node: &DropViewNode) -> VisitControl {
        self.unsupported("DropViewNode")
    }
    fn visit_generated(&mut self, _node: &GeneratedNode) -> VisitControl {
        self.unsupported("GeneratedNode")
    }
    fn visit_create_type(&mut self, _node: &CreateTypeNode) -> VisitControl {
        self.unsupported("CreateTypeNode")
    }
    fn visit_drop_type(&mut self, _node: &DropTypeNode) -> VisitControl {
        self.unsupported("DropTypeNode")
    }
    fn visit_alter_type(&mut self, _node: &AlterTypeNode) -> VisitControl {
        self.unsupported("AlterTypeNode")
    }
    fn visit_add_value(&mut self, _node: &AddValueNode) -> VisitControl {
        self.unsupported("AddValueNode")
    }
    fn visit_rename_value(&mut self, _node: &RenameValueNode) -> VisitControl {
        self.unsupported("RenameValueNode")
    }
}
