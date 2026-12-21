//! Shared SQL compilation for the supported SQL dialects.
//!
//! The implementation follows Kysely's `DefaultQueryCompiler` semantics. Dialects
//! provide only the small set of configuration points that differ between engines.

use std::{error, fmt};

use redundancy::reimpl;

use crate::node::{
    visitor::{OperationNodeVisitor, VisitControl, walk_node_at},
    *,
};

// -------------------- Result --------------------

#[derive(Debug, Clone, PartialEq)]
pub struct CompiledQuery {
    pub sql: String,
    pub parameters: Vec<SqlValue>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CompiledQueryTemplate {
    sql: String,
    parameter_count: usize,
}
impl CompiledQueryTemplate {
    pub fn sql(&self) -> &str {
        &self.sql
    }

    pub fn parameter_count(&self) -> usize {
        self.parameter_count
    }

    pub fn bind(&self, parameters: Vec<SqlValue>) -> Result<CompiledQuery, BindError> {
        if parameters.len() != self.parameter_count {
            return Err(BindError {
                expected: self.parameter_count,
                actual: parameters.len(),
            });
        }

        Ok(CompiledQuery {
            sql: self.sql.clone(),
            parameters,
        })
    }
}

/// Returned when a parameter template is bound with the wrong number of values.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BindError {
    pub expected: usize,
    pub actual: usize,
}
impl fmt::Display for BindError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "expected {} query parameters, received {}",
            self.expected, self.actual
        )
    }
}
impl error::Error for BindError {}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CompileError(pub String);
impl fmt::Display for CompileError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}
impl error::Error for CompileError {}

// -------------------- Dialects --------------------

#[derive(Default)]
pub struct SqliteDialect {
    sql: String,
    parameters: Vec<SqlValue>,
    error: Option<String>,
}

#[derive(Default)]
pub struct MysqlDialect {
    sql: String,
    parameters: Vec<SqlValue>,
    error: Option<String>,
}

#[derive(Default)]
pub struct PostgresDialect {
    sql: String,
    parameters: Vec<SqlValue>,
    error: Option<String>,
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

// -------------------- Compiler API --------------------

/// Shared compiler behavior. Dialects keep their output buffer and parameters
/// on the dialect value and provide the few engine-specific formatting hooks.
pub trait SqlCompiler: OperationNodeVisitor {
    // ----- Compile
    fn compile_query(root: &OperationNode) -> Result<CompiledQuery, CompileError>;
    /// Compiles the AST once into reusable SQL with positional parameter slots.
    ///
    /// The values present in the AST determine the SQL's parameter layout and
    /// count, but are not retained by the returned template. Supply execution-
    /// specific values with [`CompiledQueryTemplate::bind`].
    fn compile_query_template(root: &OperationNode) -> Result<CompiledQueryTemplate, CompileError> {
        let compiled = Self::compile_query(root)?;

        Ok(CompiledQueryTemplate {
            sql: compiled.sql,
            parameter_count: compiled.parameters.len(),
        })
    }

    // ----- Dialect state
    fn sql(&self) -> &str;
    fn sql_mut(&mut self) -> &mut String;
    fn parameters(&self) -> &[SqlValue];
    fn parameters_mut(&mut self) -> &mut Vec<SqlValue>;
    fn error_mut(&mut self) -> &mut Option<String>;

    // ----- Dialect configuration
    fn left_identifier_wrapper(&self) -> &'static str {
        "\""
    }
    fn right_identifier_wrapper(&self) -> &'static str {
        "\""
    }
    fn parameter_placeholder(&self) -> String {
        format!("${}", self.parameters().len())
    }
    fn auto_increment(&self) -> &'static str {
        "auto_increment"
    }
    fn default_insert_value(&self) -> &'static str {
        "default"
    }
    fn left_explain_options_wrapper(&self) -> &'static str {
        "("
    }
    fn right_explain_options_wrapper(&self) -> &'static str {
        ")"
    }
    fn explain_option_assignment(&self) -> &'static str {
        " "
    }
    fn explain_options_delimiter(&self) -> &'static str {
        ", "
    }
    fn announces_new_column_data_type(&self) -> bool {
        true
    }
    fn sanitize_identifier(&self, identifier: &str) -> String {
        let left = self.left_identifier_wrapper().chars().next();
        let right = self.right_identifier_wrapper().chars().next();
        let mut output = String::with_capacity(identifier.len());
        for character in identifier.chars() {
            output.push(character);
            if Some(character) == left {
                output.push(character);
            } else if Some(character) == right {
                output.push(character);
            }
        }
        output
    }
    fn sanitize_string_literal(&self, value: &str) -> String {
        value.replace('\'', "''")
    }
    fn sanitize_json_path_member_value(&self, value: &str) -> String {
        value
            .replace('\\', "\\\\")
            .replace('\'', "''")
            .replace('"', "\\\"")
    }

    // ----- Shared compiler API (implemented by DefaultSqlCompiler)
    fn append(&mut self, value: &str);
    fn num_parameters(&self) -> usize;
    fn set_error(&mut self, message: impl Into<String>);
    fn unsupported(&mut self, node: &str) -> VisitControl;
    fn emit_op(&mut self, node: &OperationNode);
    fn emit<T>(&mut self, node: &T)
    where
        T: Clone + Into<OperationNode>;
    fn emit_list<T>(&mut self, nodes: &[T])
    where
        T: Clone + Into<OperationNode>;
    fn emit_list_with<T>(&mut self, nodes: &[T], separator: &str)
    where
        T: Clone + Into<OperationNode>;
}

// -------------------- Shared Compiler Implementations --------------------

reimpl! {
    template DefaultCompiler {
        fn visit_identifier(&mut self, node: &IdentifierNode) -> VisitControl {
            self.append(self.left_identifier_wrapper());
            self.append(&self.sanitize_identifier(&node.name));
            self.append(self.right_identifier_wrapper());

            VisitControl::SkipChildren
        }
        fn visit_schemable_identifier(&mut self, node: &SchemableIdentifierNode) -> VisitControl {
            if let Some(schema) = &node.schema {
                self.emit(schema);
                self.append(".");
            }
            self.emit(&node.identifier);

            VisitControl::SkipChildren
        }
        fn visit_raw(&mut self, node: &RawNode) -> VisitControl {
            for (i, fragment) in node.sql_fragments.iter().enumerate() {
                self.append(fragment);

                if let Some(parameter) = node.parameters.get(i) {
                    self.emit_op(parameter);
                }
            }

            VisitControl::SkipChildren
        }
        fn visit_reference(&mut self, node: &ReferenceNode) -> VisitControl {
            if let Some(table) = &node.table {
                self.emit(table);
                self.append(".");
            }
            match &node.column {
                ReferenceColumnNode::Column(column) => self.emit(column),
                ReferenceColumnNode::SelectAll(_) => self.append("*"),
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
            self.append(" as ");
            self.emit_op(&node.alias);
            VisitControl::SkipChildren
        }
        fn visit_select_all(&mut self, _node: &SelectAllNode) -> VisitControl {
            self.append("*");
            VisitControl::SkipChildren
        }
        fn visit_value(&mut self, node: &ValueNode) -> VisitControl {
            if node.immediate == Some(true) {
                match &node.value {
                    SqlValue::Null => self.append("null"),
                    SqlValue::Bool(v) => self.append(if *v { "true" } else { "false" }),
                    SqlValue::Int(v) => self.append(&v.to_string()),
                    SqlValue::Float(v) => self.append(&v.to_string()),
                    SqlValue::BigInt(v) => self.append(&v.to_string()),
                    SqlValue::String(v) => {
                        self.append("'");
                        let escaped = self.sanitize_string_literal(v);
                        self.append(&escaped);
                        self.append("'");
                    }
                    _ => {
                        self.error = Some("immediate values support only scalar values".into());
                    }
                }
            } else {
                self.parameters_mut().push(node.value.clone());
                let placeholder = self.parameter_placeholder();
                self.append(&placeholder);
            }
            VisitControl::SkipChildren
        }
        fn visit_value_list(&mut self, node: &ValueListNode) -> VisitControl {
            self.append("(");
            self.emit_list(&node.values);
            self.append(")");
            VisitControl::SkipChildren
        }
        fn visit_primitive_value_list(&mut self, node: &PrimitiveValueListNode) -> VisitControl {
            self.append("(");
            for (i, value) in node.values.iter().enumerate() {
                if i > 0 {
                    self.append(", ");
                }
                self.parameters_mut().push(value.clone());
                let placeholder = self.parameter_placeholder();
                self.append(&placeholder);
            }
            self.append(")");
            VisitControl::SkipChildren
        }
        fn visit_list(&mut self, node: &ListNode) -> VisitControl {
            self.emit_list(&node.items); VisitControl::SkipChildren
        }
        fn visit_default_insert_value(&mut self, _node: &DefaultInsertValueNode) -> VisitControl {
            let value = self.default_insert_value();
            self.append(value);
            VisitControl::SkipChildren
        }
        fn visit_default_value(&mut self, node: &DefaultValueNode) -> VisitControl {
            self.append("default ");
            self.emit_op(&node.default_value);
            VisitControl::SkipChildren
        }
        fn visit_and(&mut self, node: &AndNode) -> VisitControl {
            self.emit_op(&node.left);
            self.append(" and ");
            self.emit_op(&node.right);
            VisitControl::SkipChildren
        }
        fn visit_or(&mut self, node: &OrNode) -> VisitControl {
            self.emit_op(&node.left);
            self.append(" or ");
            self.emit_op(&node.right);
            VisitControl::SkipChildren
        }
        fn visit_parens(&mut self, node: &ParensNode) -> VisitControl {
            self.append("(");
            self.emit_op(&node.node);
            self.append(")");
            VisitControl::SkipChildren
        }
        fn visit_operator(&mut self, node: &OperatorNode) -> VisitControl {
            self.append(node.operator.as_str());
            VisitControl::SkipChildren
        }
        fn visit_binary_operation(&mut self, node: &BinaryOperationNode) -> VisitControl {
            self.emit_op(&node.left_operand);
            self.append(" ");
            self.emit_op(&node.operator);
            self.append(" ");
            self.emit_op(&node.right_operand);
            VisitControl::SkipChildren
        }
        fn visit_unary_operation(&mut self, node: &UnaryOperationNode) -> VisitControl {
            self.emit_op(&node.operator);
            let is_minus = matches!(node.operator.as_ref(), OperationNode::OperatorNode(OperatorNode { operator: Operator::Sub }));
            if !is_minus { self.append(" "); }
            self.emit_op(&node.operand); VisitControl::SkipChildren
        }
        fn visit_function(&mut self, node: &FunctionNode) -> VisitControl {
            self.append(&node.func);
            self.append("(");
            self.emit_list(&node.arguments);
            self.append(")");
            VisitControl::SkipChildren
        }
        fn visit_aggregate_function(&mut self, node: &AggregateFunctionNode) -> VisitControl {
            self.append(&node.func); self.append("(");
            if node.distinct == Some(true) { self.append("distinct "); }
            self.emit_list(&node.aggregated);
            if let Some(order) = &node.order_by { self.append(" "); self.emit(order); }
            self.append(")");
            if let Some(within) = &node.within_group { self.append(" within group ("); self.emit(within); self.append(")"); }
            if let Some(filter) = &node.filter { self.append(" filter("); self.emit(filter); self.append(")"); }
            if let Some(over) = &node.over { self.append(" "); self.emit(over); }
            VisitControl::SkipChildren
        }
        fn visit_over(&mut self, node: &OverNode) -> VisitControl {
            self.append("over(");
            if let Some(partition) = &node.partition_by { self.emit(partition); if node.order_by.is_some() { self.append(" "); } }
            if let Some(order) = &node.order_by { self.emit(order); }
            self.append(")"); VisitControl::SkipChildren
        }
        fn visit_partition_by(&mut self, node: &PartitionByNode) -> VisitControl {
            self.append("partition by ");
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
            self.append("case"); if let Some(value) = &node.value { self.append(" "); self.emit_op(value); }
            if let Some(whens) = &node.when { if !whens.is_empty() { self.append(" "); self.emit_list_with(whens, " "); } }
            if let Some(otherwise) = &node.else_result { self.append(" else "); self.emit_op(otherwise); }
            self.append(" end"); if node.is_statement == Some(true) { self.append(" case"); }
            VisitControl::SkipChildren
        }
        fn visit_when(&mut self, node: &WhenNode) -> VisitControl {
            self.append("when ");
            self.emit_op(&node.condition);
            if let Some(result) = &node.result {
                self.append(" then ");
                self.emit_op(result);
            }
            VisitControl::SkipChildren
        }
        fn visit_cast(&mut self, node: &CastNode) -> VisitControl {
            self.append("cast(");
            self.emit_op(&node.expression);
            self.append(" as ");
            self.emit_op(&node.data_type);
            self.append(")");
            VisitControl::SkipChildren
        }
        fn visit_collate(&mut self, node: &CollateNode) -> VisitControl {
            self.append("collate ");
            self.emit(&node.collation);
            VisitControl::SkipChildren
        }
        fn visit_tuple(&mut self, node: &TupleNode) -> VisitControl {
            self.append("(");
            self.emit_list(&node.values);
            self.append(")");
            VisitControl::SkipChildren
        }

        // The current visitor API does not expose parent-node context. Root-query
        // SQL follows the TypeScript compiler ordering; parent-sensitive wrapping
        // of nested query nodes needs a parent-aware walker extension.
        fn visit_select_query(&mut self, node: &SelectQueryNode) -> VisitControl {
            if let Some(explain) = &node.explain { self.emit(explain); self.append(" "); }
            if let Some(with) = &node.with { self.emit(with); self.append(" "); }
            self.append("select");
            if let Some(distinct_on) = &node.distinct_on { if !distinct_on.is_empty() { self.append(" "); self.append("distinct on ("); self.emit_list(distinct_on); self.append(")"); } }
            if let Some(modifiers) = &node.front_modifiers { if !modifiers.is_empty() { self.append(" "); self.emit_list_with(modifiers, " "); } }
            if let Some(top) = &node.top { self.append(" "); self.emit(top); }
            if let Some(selections) = &node.selections { self.append(" "); self.emit_list(selections); }
            if let Some(from) = &node.from { self.append(" "); self.emit(from); }
            if let Some(joins) = &node.joins { if !joins.is_empty() { self.append(" "); self.emit_list_with(joins, " "); } }
            if let Some(filter) = &node.filter { self.append(" "); self.emit(filter); }
            if let Some(group) = &node.group_by { self.append(" "); self.emit(group); }
            if let Some(having) = &node.having { self.append(" "); self.emit(having); }
            if let Some(sets) = &node.set_operations { if !sets.is_empty() { self.append(" "); self.emit_list_with(sets, " "); } }
            if let Some(order) = &node.order_by { self.append(" "); self.emit(order); }
            if let Some(limit) = &node.limit { self.append(" "); self.emit(limit); }
            if let Some(offset) = &node.offset { self.append(" "); self.emit(offset); }
            if let Some(fetch) = &node.fetch { self.append(" "); self.emit(fetch); }
            if let Some(modifiers) = &node.end_modifiers {
                if !modifiers.is_empty() {
                    let mut sorted = modifiers.clone();
                    sorted.sort_by_key(|item| match item.modifier {
                        Some(SelectModifier::Distinct) => 0,
                        Some(SelectModifier::ForKeyShare | SelectModifier::ForNoKeyUpdate | SelectModifier::ForUpdate | SelectModifier::ForShare) => 1,
                        Some(SelectModifier::NoWait | SelectModifier::SkipLocked) => 2,
                        None => 3,
                    });
                    self.append(" "); self.emit_list_with(&sorted, " ");
                }
            }
            VisitControl::SkipChildren
        }
        fn visit_insert_query(&mut self, node: &InsertQueryNode) -> VisitControl {
            if let Some(explain) = &node.explain { self.emit(explain); self.append(" "); }
            if let Some(with) = &node.with { self.emit(with); self.append(" "); }
            self.append(if node.replace == Some(true) { "replace" } else { "insert" });
            if let Some(action) = &node.or_action { self.append(" "); self.emit(action); }
            if let Some(top) = &node.top { self.append(" "); self.emit(top); }
            if let Some(into) = &node.into { self.append(" into "); self.emit(into); }
            if let Some(columns) = &node.columns { self.append(" ("); self.emit_list(columns); self.append(")"); }
            if let Some(output) = &node.output { self.append(" "); self.emit(output); }
            if let Some(values) = &node.values { self.append(" "); self.emit_op(values); }
            if node.default_values == Some(true) { self.append(" default values"); }
            if let Some(conflict) = &node.on_conflict { self.append(" "); self.emit(conflict); }
            if let Some(duplicate) = &node.on_duplicate_key { self.append(" "); self.emit(duplicate); }
            if let Some(returning) = &node.returning { self.append(" "); self.emit(returning); }
            if let Some(modifiers) = &node.end_modifiers { if !modifiers.is_empty() { self.append(" "); self.emit_list_with(modifiers, " "); } }
            VisitControl::SkipChildren
        }
        fn visit_update_query(&mut self, node: &UpdateQueryNode) -> VisitControl {
            if let Some(explain) = &node.explain { self.emit(explain); self.append(" "); }
            if let Some(with) = &node.with { self.emit(with); self.append(" "); }
            self.append("update ");
            if let Some(top) = &node.top { self.emit(top); self.append(" "); }
            if let Some(table) = &node.table { self.emit_op(table); self.append(" "); }
            self.append("set ");
            if let Some(updates) = &node.updates { self.emit_list(updates); }
            if let Some(output) = &node.output { self.append(" "); self.emit(output); }
            if let Some(from) = &node.from { self.append(" "); self.emit(from); }
            if let Some(joins) = &node.joins { if node.from.is_none() { self.set_error("joins in an update query require a FROM clause in the default compiler"); } else { self.append(" "); self.emit_list_with(joins, " "); } }
            if let Some(filter) = &node.filter { self.append(" "); self.emit(filter); }
            if let Some(returning) = &node.returning { self.append(" "); self.emit(returning); }
            if let Some(order) = &node.order_by { self.append(" "); self.emit(order); }
            if let Some(limit) = &node.limit { self.append(" "); self.emit(limit); }
            if let Some(modifiers) = &node.end_modifiers { if !modifiers.is_empty() { self.append(" "); self.emit_list_with(modifiers, " "); } }
            VisitControl::SkipChildren
        }
        fn visit_delete_query(&mut self, node: &DeleteQueryNode) -> VisitControl {
            if let Some(explain) = &node.explain { self.emit(explain); self.append(" "); }
            if let Some(with) = &node.with { self.emit(with); self.append(" "); }
            self.append("delete ");
            if let Some(top) = &node.top { self.emit(top); self.append(" "); }
            self.emit(&node.from);
            if let Some(output) = &node.output { self.append(" "); self.emit(output); }
            if let Some(using) = &node.using { self.append(" "); self.emit(using); }
            if let Some(joins) = &node.joins { if node.using.is_none() { self.set_error("joins in a delete query require a USING clause"); } else { self.append(" "); self.emit_list_with(joins, " "); } }
            if let Some(filter) = &node.filter { self.append(" "); self.emit(filter); }
            if let Some(returning) = &node.returning { self.append(" "); self.emit(returning); }
            if let Some(order) = &node.order_by { self.append(" "); self.emit(order); }
            if let Some(limit) = &node.limit { self.append(" "); self.emit(limit); }
            if let Some(modifiers) = &node.end_modifiers { if !modifiers.is_empty() { self.append(" "); self.emit_list_with(modifiers, " "); } }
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
            self.append("from ");
            self.emit_list(&node.froms);
            VisitControl::SkipChildren
        }
        fn visit_join(&mut self, node: &JoinNode) -> VisitControl {
            self.append(match node.join_type {
                JoinType::InnerJoin => "inner join ", JoinType::LeftJoin => "left join ",
                JoinType::RightJoin => "right join ", JoinType::FullJoin => "full join ",
                JoinType::CrossJoin => "cross join ", JoinType::LateralInnerJoin => "inner join lateral ",
                JoinType::LateralLeftJoin => "left join lateral ", JoinType::LateralCrossJoin => "cross join lateral ",
                JoinType::Using => "using ", JoinType::OuterApply => "outer apply ", JoinType::CrossApply => "cross apply ",
            });
            self.emit_op(&node.table);
            if let Some(on) = &node.on { self.append(" "); self.emit(on); }
            VisitControl::SkipChildren
        }
        fn visit_on(&mut self, node: &OnNode) -> VisitControl {
            self.append("on ");
            self.emit_op(&node.on);
            VisitControl::SkipChildren
        }
        fn visit_using(&mut self, node: &UsingNode) -> VisitControl {
            self.append("using ");
            self.emit_list(&node.tables);
            VisitControl::SkipChildren
        }
        fn visit_where(&mut self, node: &WhereNode) -> VisitControl {
            self.append("where ");
            self.emit_op(&node.filter);
            VisitControl::SkipChildren
        }
        fn visit_having(&mut self, node: &HavingNode) -> VisitControl {
            self.append("having ");
            self.emit_op(&node.having);
            VisitControl::SkipChildren
        }
        fn visit_group_by(&mut self, node: &GroupByNode) -> VisitControl {
            self.append("group by ");
            self.emit_list(&node.items);
            VisitControl::SkipChildren
        }
        fn visit_group_by_item(&mut self, node: &GroupByItemNode) -> VisitControl {
            self.emit_op(&node.group_by);
            VisitControl::SkipChildren
        }
        fn visit_order_by(&mut self, node: &OrderByNode) -> VisitControl {
            self.append("order by ");
            self.emit_list(&node.items);
            VisitControl::SkipChildren
        }
        fn visit_order_by_item(&mut self, node: &OrderByItemNode) -> VisitControl {
            self.emit_op(&node.order_by);
            if let Some(direction) = &node.direction { self.append(" "); self.emit_op(direction); }
            if let Some(collation) = &node.collation { self.append(" "); self.emit(collation); }
            if let Some(nulls) = node.nulls { self.append(match nulls { NullsOrder::First => " nulls first", NullsOrder::Last => " nulls last" }); }
            VisitControl::SkipChildren
        }
        fn visit_limit(&mut self, node: &LimitNode) -> VisitControl {
            self.append("limit ");
            self.emit_op(&node.limit);
            VisitControl::SkipChildren
        }
        fn visit_offset(&mut self, node: &OffsetNode) -> VisitControl {
            self.append("offset ");
            self.emit_op(&node.offset);
            VisitControl::SkipChildren
        }
        fn visit_returning(&mut self, node: &ReturningNode) -> VisitControl {
            self.append("returning ");
            self.emit_list(&node.selections);
            VisitControl::SkipChildren
        }
        fn visit_with(&mut self, node: &WithNode) -> VisitControl {
            self.append("with ");
            if node.recursive == Some(true) {
                self.append("recursive ");
            }
            for (i, cte) in node.expressions.iter().enumerate() {
                if i > 0 {
                    self.append(", ");
                }
                self.emit(cte);
            }
            VisitControl::SkipChildren
        }
        fn visit_common_table_expression(&mut self, node: &CommonTableExpressionNode) -> VisitControl {
            self.emit(&node.name);
            self.append(" as ");
            if let Some(materialized) = node.materialized {
                if !materialized { self.append("not "); }
                self.append("materialized ");
            }
            self.emit_op(&node.expression);
            VisitControl::SkipChildren
        }
        fn visit_common_table_expression_name(
            &mut self,
            node: &CommonTableExpressionNameNode,
        ) -> VisitControl {
            self.emit(&node.table);
            if let Some(columns) = &node.columns {
                self.append("(");
                self.emit_list(columns);
                self.append(")");
            }
            VisitControl::SkipChildren
        }
        fn visit_values(&mut self, node: &ValuesNode) -> VisitControl {
            self.append("values ");
            for (i, item) in node.values.iter().enumerate() {
                if i > 0 {
                    self.append(", ");
                }
                match item {
                    ValuesItemNode::ValueList(n) => self.emit(n),
                    ValuesItemNode::PrimitiveValueList(n) => self.emit(n),
                }
            }
            VisitControl::SkipChildren
        }
        fn visit_set_operation(&mut self, node: &SetOperationNode) -> VisitControl {
            self.append(match node.operator {
                SetOperator::Union => "union",
                SetOperator::Intersect => "intersect",
                SetOperator::Except => "except",
            });
            if node.all {
                self.append(" all");
            }
            self.append(" ");
            self.emit_op(&node.expression);
            VisitControl::SkipChildren
        }
        fn visit_on_conflict(&mut self, node: &OnConflictNode) -> VisitControl {
            self.append("on conflict");
            if let Some(columns) = &node.columns { self.append(" ("); self.emit_list(columns); self.append(")"); }
            else if let Some(constraint) = &node.constraint { self.append(" on constraint "); self.emit(constraint); }
            else if let Some(expression) = &node.index_expression { self.append(" ("); self.emit_op(expression); self.append(")"); }
            if let Some(where_clause) = &node.index_where { self.append(" "); self.emit(where_clause); }
            if node.do_nothing == Some(true) { self.append(" do nothing"); }
            else if let Some(updates) = &node.updates { self.append(" do update set "); self.emit_list(updates); if let Some(where_clause) = &node.update_where { self.append(" "); self.emit(where_clause); } }
            VisitControl::SkipChildren
        }
        fn visit_on_duplicate_key(&mut self, node: &OnDuplicateKeyNode) -> VisitControl {
            self.append("on duplicate key update "); self.emit_list(&node.updates); VisitControl::SkipChildren
        }
        fn visit_or_action(&mut self, node: &OrActionNode) -> VisitControl {
            self.append(&node.action); VisitControl::SkipChildren
        }
        fn visit_select_modifier(&mut self, node: &SelectModifierNode) -> VisitControl {
            if let Some(raw) = &node.raw_modifier { self.emit_op(raw); }
            else if let Some(modifier) = node.modifier {
                self.append(match modifier {
                    SelectModifier::ForKeyShare => "for key share", SelectModifier::ForNoKeyUpdate => "for no key update",
                    SelectModifier::ForUpdate => "for update", SelectModifier::ForShare => "for share",
                    SelectModifier::NoWait => "nowait", SelectModifier::SkipLocked => "skip locked", SelectModifier::Distinct => "distinct",
                });
            }
            if let Some(of) = &node.of { if !of.is_empty() { self.append(" of "); self.emit_list(of); } }
            VisitControl::SkipChildren
        }
        fn visit_explain(&mut self, node: &ExplainNode) -> VisitControl {
            self.append("explain");
            if node.options.is_some() || node.format.is_some() {
                let left = self.left_explain_options_wrapper();
                let right = self.right_explain_options_wrapper();
                self.append(" "); self.append(left);
                if let Some(options) = &node.options {
                    let before = self.sql_mut().len(); self.emit_op(options);
                    let rendered = self.sql_mut()[before..].to_string();
                    if ["#", ";", ")", "--", "/*"].iter().any(|needle| rendered.contains(needle)) { self.set_error(format!("invalid explain options {rendered}")); }
                    if node.format.is_some() { let delimiter = self.explain_options_delimiter(); self.append(delimiter); }
                }
                if let Some(format) = node.format { self.append("format"); let assignment = self.explain_option_assignment(); self.append(assignment); self.append(match format { ExplainFormat::Text => "text", ExplainFormat::Xml => "xml", ExplainFormat::Json => "json", ExplainFormat::Yaml => "yaml", ExplainFormat::Traditional => "traditional", ExplainFormat::Tree => "tree" }); }
                self.append(right);
            }
            VisitControl::SkipChildren
        }
        fn visit_column_update(&mut self, node: &ColumnUpdateNode) -> VisitControl {
            self.emit_op(&node.column);
            self.append(" = ");
            self.emit_op(&node.value);
            VisitControl::SkipChildren
        }

        fn visit_create_table(&mut self, node: &CreateTableNode) -> VisitControl {
            self.append("create ");
            if let Some(modifiers) = &node.front_modifiers { if !modifiers.is_empty() { self.emit_list_with(modifiers, " "); self.append(" "); } }
            if node.temporary == Some(true) { self.append("temporary "); }
            self.append("table "); if node.if_not_exists == Some(true) { self.append("if not exists "); }
            self.emit(&node.table);
            if node.select_query.is_none() {
                self.append(" ("); let mut first = true;
                for column in &node.columns { if !first { self.append(", "); } first = false; self.emit(column); }
                if let Some(constraints) = &node.constraints { for constraint in constraints { if !first { self.append(", "); } first = false; match constraint { ConstraintNode::PrimaryKey(v) => self.emit(v), ConstraintNode::Unique(v) => self.emit(v), ConstraintNode::Check(v) => self.emit(v), ConstraintNode::ForeignKey(v) => self.emit(v) } } }
                if let Some(indexes) = &node.indexes { for index in indexes { if !first { self.append(", "); } first = false; self.emit(index); } }
                self.append(")");
            }
            if let Some(on_commit) = node.on_commit { self.append(" on commit "); self.append(match on_commit { OnCommitAction::PreserveRows => "preserve rows", OnCommitAction::DeleteRows => "delete rows", OnCommitAction::Drop => "drop" }); }
            if let Some(modifiers) = &node.end_modifiers { if !modifiers.is_empty() { self.append(" "); self.emit_list_with(modifiers, " "); } }
            if let Some(query) = &node.select_query { self.append(" as "); self.emit_op(query); }
            VisitControl::SkipChildren
        }
        fn visit_column_definition(&mut self, node: &ColumnDefinitionNode) -> VisitControl {
            if node.if_not_exists == Some(true) { self.append("if not exists "); }
            self.emit(&node.column); self.append(" "); self.emit_op(&node.data_type);
            if node.unsigned == Some(true) { self.append(" unsigned"); }
            if let Some(modifiers) = &node.front_modifiers { if !modifiers.is_empty() { self.append(" "); self.emit_list_with(modifiers, " "); } }
            if let Some(generated) = &node.generated { self.append(" "); self.emit(generated); }
            if node.identity == Some(true) { self.append(" identity"); }
            if let Some(default) = &node.default_to { self.append(" "); self.emit(default); }
            if node.not_null == Some(true) { self.append(" not null"); }
            if node.unique == Some(true) { self.append(" unique"); }
            if node.nulls_not_distinct == Some(true) { self.append(" nulls not distinct"); }
            if node.primary_key == Some(true) { self.append(" primary key"); }
            if node.auto_increment == Some(true) { let auto = self.auto_increment(); self.append(" "); self.append(auto); }
            if let Some(references) = &node.references { self.append(" "); self.emit(references); }
            if let Some(check) = &node.check { self.append(" "); self.emit(check); }
            if let Some(modifiers) = &node.end_modifiers { if !modifiers.is_empty() { self.append(" "); self.emit_list_with(modifiers, " "); } }
            VisitControl::SkipChildren
        }
        fn visit_add_column(&mut self, node: &AddColumnNode) -> VisitControl {
            self.append("add column ");
            self.emit(&node.column);
            VisitControl::SkipChildren
        }
        fn visit_drop_table(&mut self, node: &DropTableNode) -> VisitControl {
            self.append("drop "); if node.temporary == Some(true) { self.append("temporary "); }
            self.append("table "); if node.if_exists == Some(true) { self.append("if exists "); }
            self.emit(&node.table); if node.cascade == Some(true) { self.append(" cascade"); }
            VisitControl::SkipChildren
        }
        fn visit_data_type(&mut self, node: &DataTypeNode) -> VisitControl {
            let value = match node.data_type {
                ColumnDataType::Varchar => "varchar", ColumnDataType::Char => "char", ColumnDataType::Text => "text",
                ColumnDataType::Integer => "integer", ColumnDataType::Int2 => "int2", ColumnDataType::Int4 => "int4", ColumnDataType::Int8 => "int8",
                ColumnDataType::SmallInt => "smallint", ColumnDataType::BigInt => "bigint", ColumnDataType::Boolean => "boolean",
                ColumnDataType::Real => "real", ColumnDataType::DoublePrecision => "double precision", ColumnDataType::Float4 => "float4", ColumnDataType::Float8 => "float8",
                ColumnDataType::Decimal => "decimal", ColumnDataType::Numeric => "numeric", ColumnDataType::Binary => "binary", ColumnDataType::Bytea => "bytea",
                ColumnDataType::Date => "date", ColumnDataType::DateTime => "datetime", ColumnDataType::Time => "time", ColumnDataType::TimeTz => "time with time zone",
                ColumnDataType::Timestamp => "timestamp", ColumnDataType::TimestampTz => "timestamp with time zone", ColumnDataType::Serial => "serial", ColumnDataType::BigSerial => "bigserial",
                ColumnDataType::Uuid => "uuid", ColumnDataType::Json => "json", ColumnDataType::Jsonb => "jsonb", ColumnDataType::DateTime2 => "datetime2",
                ColumnDataType::Blob => "blob", ColumnDataType::VarBinary => "varbinary", ColumnDataType::Int4Range => "int4range", ColumnDataType::Int4MultiRange => "int4multirange",
                ColumnDataType::Int8Range => "int8range", ColumnDataType::Int8MultiRange => "int8multirange", ColumnDataType::NumRange => "numrange", ColumnDataType::NumMultiRange => "nummultirange",
                ColumnDataType::TsRange => "tsrange", ColumnDataType::TsMultiRange => "tsmultirange", ColumnDataType::TsTzRange => "tstzrange", ColumnDataType::TsTzMultiRange => "tstzmultirange",
                ColumnDataType::DateRange => "daterange", ColumnDataType::DateMultiRange => "datemultirange",
                ColumnDataType::VarcharN(n) => { self.append(&format!("varchar({n})")); return VisitControl::SkipChildren; },
                ColumnDataType::CharN(n) => { self.append(&format!("char({n})")); return VisitControl::SkipChildren; },
                ColumnDataType::DecimalN(p, scale) => { self.append(&format!("decimal({p}, {scale})")); return VisitControl::SkipChildren; },
                ColumnDataType::NumericN(p, scale) => { self.append(&format!("numeric({p}, {scale})")); return VisitControl::SkipChildren; },
                ColumnDataType::BinaryN(n) => { self.append(&format!("binary({n})")); return VisitControl::SkipChildren; },
                ColumnDataType::DateTimeN(n) => { self.append(&format!("datetime({n})")); return VisitControl::SkipChildren; },
                ColumnDataType::DateTime2N(n) => { self.append(&format!("datetime2({n})")); return VisitControl::SkipChildren; },
                ColumnDataType::TimeN(n) => { self.append(&format!("time({n})")); return VisitControl::SkipChildren; },
                ColumnDataType::TimeTzN(n) => { self.append(&format!("time({n}) with time zone")); return VisitControl::SkipChildren; },
                ColumnDataType::TimestampN(n) => { self.append(&format!("timestamp({n})")); return VisitControl::SkipChildren; },
                ColumnDataType::TimestampTzN(n) => { self.append(&format!("timestamp({n}) with time zone")); return VisitControl::SkipChildren; },
                ColumnDataType::VarBinaryN(n) => { self.append(&format!("varbinary({n})")); return VisitControl::SkipChildren; },
            };
            self.append(value); VisitControl::SkipChildren
        }
        fn visit_create_index(&mut self, node: &CreateIndexNode) -> VisitControl {
            self.append("create "); if node.unique == Some(true) { self.append("unique "); }
            self.append("index "); if node.if_not_exists == Some(true) { self.append("if not exists "); }
            self.emit(&node.name);
            if let Some(table) = &node.table { self.append(" on "); self.emit(table); }
            if let Some(using) = &node.using { self.append(" using "); self.emit(using); }
            if let Some(columns) = &node.columns { self.append(" ("); self.emit_list(columns); self.append(")"); }
            if node.nulls_not_distinct == Some(true) { self.append(" nulls not distinct"); }
            if let Some(where_clause) = &node.where_clause { self.append(" "); self.emit(where_clause); }
            VisitControl::SkipChildren
        }
        fn visit_drop_index(&mut self, node: &DropIndexNode) -> VisitControl {
            self.append("drop index "); if node.if_exists == Some(true) { self.append("if exists "); }
            self.emit(&node.name); if let Some(table) = &node.table { self.append(" on "); self.emit(table); }
            if node.cascade == Some(true) { self.append(" cascade"); } VisitControl::SkipChildren
        }
        fn visit_references(&mut self, node: &ReferencesNode) -> VisitControl {
            self.append("references ");
            self.emit(&node.table);
            self.append(" (");
            self.emit_list(&node.columns);
            self.append(")");
            if let Some(action) = node.on_delete {
                self.append(" on delete ");
                self.append(foreign_action(action));
            }
            if let Some(action) = node.on_update {
                self.append(" on update ");
                self.append(foreign_action(action));
            }
            VisitControl::SkipChildren
        }
        fn visit_primary_key_constraint(&mut self, node: &PrimaryKeyConstraintNode) -> VisitControl {
            if let Some(name) = &node.name { self.append("constraint "); self.emit(name); self.append(" "); }
            self.append("primary key ("); self.emit_list(&node.columns); self.append(")");
            if let Some(deferrable) = node.deferrable { self.append(if deferrable { " deferrable" } else { " not deferrable" }); }
            if let Some(initially) = node.initially_deferred { self.append(if initially { " initially deferred" } else { " initially immediate" }); }
            VisitControl::SkipChildren
        }
        fn visit_unique_constraint(&mut self, node: &UniqueConstraintNode) -> VisitControl {
            if let Some(name) = &node.name { self.append("constraint "); self.emit(name); self.append(" "); }
            self.append("unique"); if node.nulls_not_distinct == Some(true) { self.append(" nulls not distinct"); }
            self.append(" ("); self.emit_list(&node.columns); self.append(")");
            if let Some(deferrable) = node.deferrable { self.append(if deferrable { " deferrable" } else { " not deferrable" }); }
            if let Some(initially) = node.initially_deferred { self.append(if initially { " initially deferred" } else { " initially immediate" }); }
            VisitControl::SkipChildren
        }
        fn visit_check_constraint(&mut self, node: &CheckConstraintNode) -> VisitControl {
            if let Some(name) = &node.name {
                self.append("constraint ");
                self.emit(name);
                self.append(" ");
            }
            self.append("check (");
            self.emit_op(&node.expression);
            self.append(")");
            VisitControl::SkipChildren
        }
        fn visit_foreign_key_constraint(&mut self, node: &ForeignKeyConstraintNode) -> VisitControl {
            if let Some(name) = &node.name { self.append("constraint "); self.emit(name); self.append(" "); }
            self.append("foreign key ("); self.emit_list(&node.columns); self.append(") "); self.emit(&node.references);
            if let Some(action) = node.on_delete { self.append(" on delete "); self.append(foreign_action(action)); }
            if let Some(action) = node.on_update { self.append(" on update "); self.append(foreign_action(action)); }
            if let Some(deferrable) = node.deferrable { self.append(if deferrable { " deferrable" } else { " not deferrable" }); }
            if let Some(initially) = node.initially_deferred { self.append(if initially { " initially deferred" } else { " initially immediate" }); }
            VisitControl::SkipChildren
        }
        fn visit_drop_column(&mut self, node: &DropColumnNode) -> VisitControl {
            self.append("drop column ");
            if node.if_exists == Some(true) { self.append("if exists "); }
            self.emit(&node.column);
            VisitControl::SkipChildren
        }

        // ----- Unsupported
        fn visit_json_reference(&mut self, node: &JSONReferenceNode) -> VisitControl {
            self.emit(&node.reference);
            match &node.traversal { JsonTraversalNode::Path(value) => self.emit(value), JsonTraversalNode::OperatorChain(value) => self.emit(value) }
            VisitControl::SkipChildren
        }
        fn visit_json_path(&mut self, node: &JSONPathNode) -> VisitControl {
            if let Some(operator) = &node.in_operator { self.emit(operator); }
            self.append("'$");
            for leg in &node.path_legs { self.emit(leg); }
            self.append("'");
            VisitControl::SkipChildren
        }
        fn visit_json_path_leg(&mut self, node: &JSONPathLegNode) -> VisitControl {
            let value = match &node.value {
                JsonPathLegValue::String(value) => value.clone(),
                JsonPathLegValue::Number(value) => value.to_string(),
            };
            match node.leg_type {
                JsonPathLegType::ArrayLocation => {
                    self.append("[");
                    let escaped = self.sanitize_string_literal(&value);
                    self.append(&escaped);
                    self.append("]");
                }
                JsonPathLegType::Member => {
                    self.append(".\"");
                    let escaped = self.sanitize_json_path_member_value(&value);
                    self.append(&escaped);
                    self.append("\"");
                }
            }
            VisitControl::SkipChildren
        }
        fn visit_json_operator_chain(&mut self, node: &JSONOperatorChainNode) -> VisitControl {
            for (index, value) in node.values.iter().enumerate() {
                if index + 1 == node.values.len() { self.emit(&node.operator); }
                else { self.append("->"); }
                self.emit(value);
            }
            VisitControl::SkipChildren
        }
        fn visit_merge_query(&mut self, node: &MergeQueryNode) -> VisitControl {
            if let Some(with) = &node.with { self.emit(with); self.append(" "); }
            self.append("merge ");
            if let Some(top) = &node.top { self.emit(top); self.append(" "); }
            self.append("into ");
            match &node.into { MergeTargetNode::Table(table) => self.emit(table), MergeTargetNode::Alias(alias) => self.emit(alias) }
            if let Some(using) = &node.using { self.append(" "); self.emit(using); }
            if let Some(whens) = &node.whens { for (index, when) in whens.iter().enumerate() { if index > 0 { self.append(" "); } self.emit(when); } }
            if let Some(returning) = &node.returning { self.append(" "); self.emit(returning); }
            if let Some(output) = &node.output { self.append(" "); self.emit(output); }
            if let Some(modifiers) = &node.end_modifiers { for (index, modifier) in modifiers.iter().enumerate() { if index > 0 { self.append(" "); } self.emit_op(modifier); } }
            VisitControl::SkipChildren
        }
        fn visit_output(&mut self, node: &OutputNode) -> VisitControl {
            self.append("output ");
            self.emit_list(&node.selections);
            VisitControl::SkipChildren
        }
        fn visit_top(&mut self, node: &TopNode) -> VisitControl {
            self.append("top(");
            match &node.expression { NumericLiteral::Number(value) => self.append(&value.to_string()), NumericLiteral::BigInt(value) => self.append(&value.to_string()) }
            self.append(")");
            if let Some(modifier) = node.modifiers {
                self.append(" ");
                self.append(match modifier { TopModifier::Percent => "percent", TopModifier::WithTies => "with ties", TopModifier::PercentWithTies => "percent with ties" });
            }
            VisitControl::SkipChildren
        }
        fn visit_fetch(&mut self, node: &FetchNode) -> VisitControl {
            self.append("fetch next ");
            self.emit(&node.row_count);
            self.append(match node.modifier { FetchModifier::Only => " rows only", FetchModifier::WithTies => " rows with ties" });
            VisitControl::SkipChildren
        }
        fn visit_matched(&mut self, node: &MatchedNode) -> VisitControl {
            if node.not { self.append("not "); }
            self.append("matched");
            if node.by_source { self.append(" by source"); }
            VisitControl::SkipChildren
        }
        fn visit_add_index(&mut self, node: &AddIndexNode) -> VisitControl {
            if node.unique == Some(true) { self.append("unique "); }
            self.append("index ");
            if node.if_not_exists == Some(true) { self.append("if not exists "); }
            self.emit(&node.name);
            if let Some(columns) = &node.columns { self.append(" ("); self.emit_list(columns); self.append(")"); }
            if let Some(using) = &node.using { self.append(" using "); self.emit(using); }
            VisitControl::SkipChildren
        }
        fn visit_create_schema(&mut self, node: &CreateSchemaNode) -> VisitControl {
            self.append("create schema ");
            if node.if_not_exists == Some(true) { self.append("if not exists "); }
            self.emit(&node.schema);
            VisitControl::SkipChildren
        }
        fn visit_drop_schema(&mut self, node: &DropSchemaNode) -> VisitControl {
            self.append("drop schema ");
            if node.if_exists == Some(true) { self.append("if exists "); }
            self.emit(&node.schema);
            if node.cascade == Some(true) { self.append(" cascade"); }
            VisitControl::SkipChildren
        }
        fn visit_alter_table(&mut self, node: &AlterTableNode) -> VisitControl {
            self.append("alter table "); self.emit(&node.table); self.append(" ");
            if let Some(rename_to) = &node.rename_to { self.append("rename to "); self.emit(rename_to); }
            if let Some(schema) = &node.set_schema { self.append("set schema "); self.emit(schema); }
            if let Some(add) = &node.add_constraint { self.emit(add); }
            if let Some(drop) = &node.drop_constraint { self.emit(drop); }
            if let Some(rename) = &node.rename_constraint { self.emit(rename); }
            if let Some(alterations) = &node.column_alterations {
                for (index, alteration) in alterations.iter().enumerate() {
                    if index > 0 { self.append(", "); }
                    match alteration {
                        AlterTableColumnAlterationNode::RenameColumn(value) => self.emit(value),
                        AlterTableColumnAlterationNode::AddColumn(value) => self.emit(value),
                        AlterTableColumnAlterationNode::DropColumn(value) => self.emit(value),
                        AlterTableColumnAlterationNode::AlterColumn(value) => self.emit(value),
                        AlterTableColumnAlterationNode::ModifyColumn(value) => self.emit(value),
                    }
                }
            }
            if let Some(add) = &node.add_index { self.append("add "); self.emit(add); }
            if let Some(drop) = &node.drop_index { self.emit(drop); }
            VisitControl::SkipChildren
        }
        fn visit_modify_column(&mut self, node: &ModifyColumnNode) -> VisitControl {
            self.append("modify column "); self.emit(&node.column); VisitControl::SkipChildren
        }
        fn visit_rename_column(&mut self, node: &RenameColumnNode) -> VisitControl {
            self.append("rename column "); self.emit(&node.column); self.append(" to "); self.emit(&node.rename_to); VisitControl::SkipChildren
        }
        fn visit_alter_column(&mut self, node: &AlterColumnNode) -> VisitControl {
            self.append("alter column "); self.emit(&node.column); self.append(" ");
            if let Some(data_type) = &node.data_type { if self.announces_new_column_data_type() { self.append("type "); } self.emit_op(data_type); if let Some(expression) = &node.data_type_expression { self.append(" using "); self.emit(expression); } }
            if let Some(default) = &node.set_default { self.append("set default "); self.emit_op(default); }
            if node.drop_default { self.append("drop default"); }
            if node.set_not_null { self.append("set not null"); }
            if node.drop_not_null { self.append("drop not null"); }
            VisitControl::SkipChildren
        }
        fn visit_add_constraint(&mut self, node: &AddConstraintNode) -> VisitControl {
            self.append("add ");
            match &node.constraint {
                ConstraintNode::PrimaryKey(value) => self.emit(value),
                ConstraintNode::Unique(value) => self.emit(value),
                ConstraintNode::Check(value) => self.emit(value),
                ConstraintNode::ForeignKey(value) => self.emit(value),
            }
            VisitControl::SkipChildren
        }
        fn visit_drop_constraint(&mut self, node: &DropConstraintNode) -> VisitControl {
            self.append("drop constraint "); if node.if_exists == Some(true) { self.append("if exists "); }
            self.emit(&node.constraint_name);
            if let Some(modifier) = node.modifier { self.append(match modifier { DropConstraintModifier::Cascade => " cascade", DropConstraintModifier::Restrict => " restrict" }); }
            VisitControl::SkipChildren
        }
        fn visit_rename_constraint(&mut self, node: &RenameConstraintNode) -> VisitControl {
            self.append("rename constraint "); self.emit(&node.old_name); self.append(" to "); self.emit(&node.new_name); VisitControl::SkipChildren
        }
        fn visit_create_view(&mut self, node: &CreateViewNode) -> VisitControl {
            self.append("create ");
            if node.or_replace == Some(true) { self.append("or replace "); }
            if node.materialized == Some(true) { self.append("materialized "); }
            if node.temporary == Some(true) { self.append("temporary "); }
            self.append("view "); if node.if_not_exists == Some(true) { self.append("if not exists "); }
            self.emit(&node.name); self.append(" ");
            if let Some(columns) = &node.columns { self.append("("); self.emit_list(columns); self.append(") "); }
            if let Some(query) = &node.as_query { self.append("as "); match query { CreateViewAsNode::SelectQuery(value) => self.emit(value), CreateViewAsNode::Raw(value) => self.emit(value) }; }
            VisitControl::SkipChildren
        }
        fn visit_refresh_materialized_view(&mut self, node: &RefreshMaterializedViewNode) -> VisitControl {
            self.append("refresh materialized view "); if node.concurrently == Some(true) { self.append("concurrently "); }
            self.emit(&node.name); self.append(if node.with_no_data == Some(true) { " with no data" } else { " with data" }); VisitControl::SkipChildren
        }
        fn visit_drop_view(&mut self, node: &DropViewNode) -> VisitControl {
            self.append("drop "); if node.materialized == Some(true) { self.append("materialized "); }
            self.append("view "); if node.if_exists == Some(true) { self.append("if exists "); }
            self.emit(&node.name); if node.cascade == Some(true) { self.append(" cascade"); } VisitControl::SkipChildren
        }
        fn visit_generated(&mut self, node: &GeneratedNode) -> VisitControl {
            self.append("generated "); if node.always == Some(true) { self.append("always "); }
            if node.by_default == Some(true) { self.append("by default "); } self.append("as ");
            if node.identity == Some(true) { self.append("identity"); }
            if let Some(expression) = &node.expression { self.append("("); self.emit_op(expression); self.append(")"); }
            if node.stored == Some(true) { self.append(" stored"); } VisitControl::SkipChildren
        }
        fn visit_create_type(&mut self, node: &CreateTypeNode) -> VisitControl {
            self.append("create type "); self.emit(&node.name);
            if let Some(values) = &node.enum_values { self.append(" as enum "); self.emit(values); }
            VisitControl::SkipChildren
        }
        fn visit_drop_type(&mut self, node: &DropTypeNode) -> VisitControl {
            self.append("drop type "); if node.if_exists == Some(true) { self.append("if exists "); }
            self.emit(&node.name); if let Some(names) = &node.additional_names { if !names.is_empty() { self.append(", "); self.emit_list(names); } }
            if node.cascade == Some(true) { self.append(" cascade"); } VisitControl::SkipChildren
        }
        fn visit_alter_type(&mut self, node: &AlterTypeNode) -> VisitControl {
            self.append("alter type "); self.emit(&node.name); self.append(" ");
            if let Some(value) = &node.add_value { self.emit(value); }
            else if let Some(value) = &node.rename_to { self.append("rename to "); self.emit(value); }
            else if let Some(value) = &node.rename_value { self.emit(value); }
            else if let Some(value) = &node.set_schema { self.append("set schema "); self.emit(value); }
            VisitControl::SkipChildren
        }
        fn visit_add_value(&mut self, node: &AddValueNode) -> VisitControl {
            self.append("add value "); if node.if_not_exists == Some(true) { self.append("if not exists "); }
            self.emit(&node.value); if let Some(neighbor) = &node.neighbor_value { self.append(if node.is_before == Some(true) { " before " } else { " after " }); self.emit(neighbor); }
            VisitControl::SkipChildren
        }
        fn visit_rename_value(&mut self, node: &RenameValueNode) -> VisitControl {
            self.append("rename value "); self.emit(&node.old_value); self.append(" to "); self.emit(&node.new_value); VisitControl::SkipChildren
        }
    }

    template DefaultSqlCompiler {
        fn compile_query(root: &OperationNode) -> Result<CompiledQuery, CompileError> {
            let mut compiler = Self::default();

            let control = walk_node_at(&mut compiler, root);

            if control == VisitControl::Break && compiler.error.is_none() {
                compiler.set_error("SQL compilation stopped unexpectedly");
            }

            if let Some(error) = compiler.error.take() {
                return Err(CompileError(error));
            }

            Ok(CompiledQuery {
                sql: compiler.sql,
                parameters: compiler.parameters,
            })
        }
        fn sql(&self) -> &str {
            &self.sql
        }
        fn sql_mut(&mut self) -> &mut String {
            &mut self.sql
        }
        fn parameters(&self) -> &[SqlValue] {
            &self.parameters
        }
        fn parameters_mut(&mut self) -> &mut Vec<SqlValue> {
            &mut self.parameters
        }
        fn error_mut(&mut self) -> &mut Option<String> {
            &mut self.error
        }

        fn append(&mut self, value: &str) {
            self.sql.push_str(value);
        }
        fn num_parameters(&self) -> usize {
            self.parameters.len()
        }
        fn set_error(&mut self, message: impl Into<String>) {
            if self.error.is_none() {
                self.error = Some(message.into());
            }
        }
        fn unsupported(&mut self, node: &str) -> VisitControl {
            self.set_error(format!("{node} is not supported by this SQL compiler"));
            VisitControl::SkipChildren
        }
        fn emit_op(&mut self, node: &OperationNode) {
            if self.error.is_none() { let _ = walk_node_at(self, node); }
        }
        fn emit<T>(&mut self, node: &T)
        where T: Clone + Into<OperationNode> {
            self.emit_op(&node.clone().into());
        }
        fn emit_list<T>(&mut self, nodes: &[T])
        where T: Clone + Into<OperationNode> {
            for (index, node) in nodes.iter().enumerate() {
                if index > 0 { self.append(", "); }
                self.emit(node);
            }
        }
        fn emit_list_with<T>(&mut self, nodes: &[T], separator: &str)
        where T: Clone + Into<OperationNode> {
            for (index, node) in nodes.iter().enumerate() {
                if index > 0 { self.append(separator); }
                self.emit(node);
            }
        }
    }

    impl SqlCompiler for SqliteDialect using DefaultSqlCompiler {
        fn left_identifier_wrapper(&self) -> &'static str { "\"" }
        fn right_identifier_wrapper(&self) -> &'static str { "\"" }
        fn parameter_placeholder(&self) -> String { "?".into() }
        fn auto_increment(&self) -> &'static str { "autoincrement" }
        fn default_insert_value(&self) -> &'static str { "null" }
        fn left_explain_options_wrapper(&self) -> &'static str { "" }
        fn right_explain_options_wrapper(&self) -> &'static str { "" }
    }

    impl SqlCompiler for MysqlDialect using DefaultSqlCompiler {
        fn left_identifier_wrapper(&self) -> &'static str { "`" }
        fn right_identifier_wrapper(&self) -> &'static str { "`" }
        fn parameter_placeholder(&self) -> String { "?".into() }
        fn left_explain_options_wrapper(&self) -> &'static str { "" }
        fn right_explain_options_wrapper(&self) -> &'static str { "" }
        fn explain_option_assignment(&self) -> &'static str { "=" }
        fn explain_options_delimiter(&self) -> &'static str { " " }
        fn sanitize_string_literal(&self, value: &str) -> String { value.replace('\\', "\\\\").replace('\'', "''") }
    }

    impl SqlCompiler for PostgresDialect using DefaultSqlCompiler {}

    impl OperationNodeVisitor for SqliteDialect using DefaultCompiler {
        fn visit_default_insert_value(&mut self, _node: &DefaultInsertValueNode) -> VisitControl {
            self.append("null");
            VisitControl::SkipChildren
        }

        fn visit_or_action(&mut self, node: &OrActionNode) -> VisitControl {
            self.append("or ");
            self.append(&node.action);
            VisitControl::SkipChildren
        }
    }
    impl OperationNodeVisitor for MysqlDialect using DefaultCompiler {
        fn visit_create_index(&mut self, node: &CreateIndexNode) -> VisitControl {
            self.append("create ");
            if node.unique == Some(true) { self.append("unique "); }
            self.append("index ");
            if node.if_not_exists == Some(true) { self.append("if not exists "); }
            self.emit(&node.name);
            if let Some(using) = &node.using { self.append(" using "); self.emit(using); }
            if let Some(table) = &node.table { self.append(" on "); self.emit(table); }
            if let Some(columns) = &node.columns { self.append(" ("); self.emit_list(columns); self.append(")"); }
            if node.nulls_not_distinct == Some(true) { self.append(" nulls not distinct"); }
            if let Some(where_clause) = &node.where_clause { self.append(" "); self.emit(where_clause); }
            VisitControl::SkipChildren
        }
    }
    impl OperationNodeVisitor for PostgresDialect using DefaultCompiler {}
}
