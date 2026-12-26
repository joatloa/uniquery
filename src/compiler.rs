//! Turns a syntax tree into SQL for PostgreSQL, MySQL or SQLite.
//!
//! [`PostgresDialect`], [`MysqlDialect`] and [`SqliteDialect`] implement
//! [`SqlCompiler`]. The result is a [`CompiledQuery`]: the SQL text and its
//! parameters, in placeholder order. A statement that is incomplete, or uses a
//! [`Feature`] the dialect lacks, is a [`CompileError`]. Not every
//! unsupported construct is detected yet.
//!
//! Query builders have a `compile` method. Any tree can also be compiled
//! directly:
//!
//! ```
//! use uniquery::builder::{Select, col};
//! use uniquery::compiler::{MysqlDialect, SqlCompiler};
//! use uniquery::node::OperationNode;
//!
//! let tree: OperationNode = Select::from("users")
//!     .select("id")
//!     .where_(col("age").gte(18))
//!     .into();
//! let compiled = MysqlDialect::compile_query(&tree)?;
//! assert_eq!(compiled.sql, "SELECT `id` FROM `users` WHERE `age` >= ?");
//! # Ok::<(), uniquery::compiler::CompileError>(())
//! ```
//!
//! To support another engine, implement [`SqlCompiler`] and override the hooks
//! where its syntax differs.
//!
//! The shared implementation follows the semantics of Kysely's
//! `DefaultQueryCompiler`.

use std::{error, fmt};

use redundancy::reimpl;

use crate::node::{
    FrameBound, FrameUnits,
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
    inline_depth: usize,
}

#[derive(Default)]
pub struct MysqlDialect {
    sql: String,
    parameters: Vec<SqlValue>,
    error: Option<String>,
    inline_depth: usize,
}

#[derive(Default)]
pub struct PostgresDialect {
    sql: String,
    parameters: Vec<SqlValue>,
    error: Option<String>,
    inline_depth: usize,
}

fn foreign_action(action: OnModifyForeignAction) -> &'static str {
    match action {
        OnModifyForeignAction::Cascade => "CASCADE",
        OnModifyForeignAction::NoAction => "NO ACTION",
        OnModifyForeignAction::Restrict => "RESTRICT",
        OnModifyForeignAction::SetDefault => "SET DEFAULT",
        OnModifyForeignAction::SetNull => "SET NULL",
    }
}

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|byte| format!("{byte:02x}")).collect()
}

/// `node` without the parentheses around it.
fn unwrapped(mut node: &OperationNode) -> &OperationNode {
    while let OperationNode::ParensNode(parens) = node {
        node = &parens.node;
    }
    node
}

/// The name a table is referred to by: its alias, or its own name.
fn exposed_name(node: &OperationNode) -> Option<&str> {
    match node {
        OperationNode::TableNode(table) => Some(&table.table.identifier.name),
        OperationNode::AliasNode(alias) => match &*alias.alias {
            OperationNode::IdentifierNode(name) => Some(&name.name),
            _ => None,
        },
        _ => None,
    }
}

// -------------------- Compiler API --------------------

/// SQL that only some engines accept. A dialect that lacks one refuses to
/// compile it instead of emitting SQL the engine would reject.
#[non_exhaustive]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Feature {
    Returning,
    OnConflict,
    OnConstraint,
    OnDuplicateKey,
    OrIgnore,
    OrReplace,
    Replace,
    DistinctOn,
    Lateral,
    Apply,
    FullJoin,
    RowLock,
    KeyLock,
    Merge,
    ILike,
    ViewMaterialized,
    CteMaterialized,
    CreateType,
    Schema,
    AlterColumnType,
    ModifyColumn,
    InlineIndex,
    MutationLimit,
    GroupsFrame,
    /// `FETCH NEXT n ROWS`.
    Fetch,
    OffsetWithoutLimit,
    DeleteUsing,
    /// More than one table in `DELETE FROM`.
    MultiTableDelete,
    /// `INSERT`, `UPDATE`, `DELETE` or `MERGE` inside `WITH`.
    CteMutation,
    WithinGroup,
    ExplainAnalyze,
    ColumnIfNotExists,
    AddColumnIfNotExists,
    DropColumnIfExists,
    /// Adding a primary key or unique column.
    AddKeyColumn,
    /// Adding a primary key, unique or foreign key constraint.
    AddKeyConstraint,
    AlterDropIndex,
    MultipleAlterations,
    AlterColumnDefault,
    RenameConstraint,
    SetSchema,
    DropConstraintModifier,
    /// Auto increment on other than an `integer primary key` column.
    AutoIncrementAnyColumn,
    Identity,
    NullsNotDistinct,
    /// Deferrable primary key and unique constraints.
    DeferrableKey,
    OnCommit,
    IndexMethod,
    IndexNullsOrder,
    DropIndexOnTable,
    DropIndexCascade,
    DropCascade,
    DropTemporaryTable,
    ViewOrReplace,
    /// `ON CONFLICT` after a `SELECT` without `WHERE`.
    UpsertFromUnfilteredSelect,
    UpdateFrom,
    /// `DELETE ... USING` that does not list the deleted table.
    DeleteUsingWithoutTarget,
    /// `ORDER BY` or `LIMIT` on a multi-table `DELETE`.
    MultiTableMutationLimit,
    /// `WITH` before `INSERT`.
    InsertWith,
    DefaultValues,
    AggregateOrderBy,
    AggregateFilter,
    DistinctFrom,
    NullsOrder,
    /// `LIMIT` in the subquery of `IN`.
    LimitInSubquery,
    /// Chained `->` and `->>`.
    JsonOperatorChain,
    DeferrableForeignKey,
    IndexIfNotExists,
    PartialIndex,
    DropIndexWithoutTable,
    DropIndexIfExists,
    DropSchemaCascade,
    ViewIfNotExists,
    TemporaryView,
    /// A row lock with `DISTINCT`, `GROUP BY`, `HAVING` or a set operation.
    LockedDistinct,
    /// `RENAME COLUMN` beside other changes.
    CombinedRenameColumn,
    AutoIncrement,
    Unsigned,
    VirtualColumn,
}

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
    /// Above zero inside DDL, where bind parameters are not allowed.
    fn inline_depth_mut(&mut self) -> &mut usize;

    // ----- Dialect configuration
    /// Whether the engine accepts `feature`. Custom dialects accept everything
    /// unless they override this.
    fn supports(&self, _feature: Feature) -> bool {
        true
    }
    fn require(&mut self, feature: Feature) {
        if !self.supports(feature) {
            self.set_error(format!("{feature:?} is not supported by this dialect"));
        }
    }
    /// Whether a column can have `data_type`.
    fn supports_data_type(&self, _data_type: &ColumnDataType) -> bool {
        true
    }
    /// Whether `CAST` can convert to `data_type`.
    fn supports_cast_type(&self, _data_type: &ColumnDataType) -> bool {
        true
    }
    /// Whether `EXPLAIN` accepts `format`, with or without `ANALYZE`.
    fn supports_explain_format(&self, _format: ExplainFormat, _analyze: bool) -> bool {
        true
    }
    /// Refuses the index options this dialect lacks.
    fn check_create_index(&mut self, node: &CreateIndexNode) {
        if node.table.is_none() || node.columns.as_ref().is_none_or(|c| c.is_empty()) {
            self.set_error("CREATE INDEX needs a table and at least one column");
        }
        if node.if_not_exists == Some(true) {
            self.require(Feature::IndexIfNotExists);
        }
        if node.using.is_some() {
            self.require(Feature::IndexMethod);
        }
        if node.nulls_not_distinct == Some(true) {
            self.require(Feature::NullsNotDistinct);
        }
        if node.where_clause.is_some() {
            self.require(Feature::PartialIndex);
        }
        if node
            .columns
            .iter()
            .flatten()
            .any(|c| matches!(c, OperationNode::OrderByItemNode(item) if item.nulls.is_some()))
        {
            self.require(Feature::IndexNullsOrder);
        }
    }
    /// Whether expression defaults must be parenthesized.
    fn wraps_default_expressions(&self) -> bool {
        false
    }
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
        "AUTO_INCREMENT"
    }
    fn default_insert_value(&self) -> &'static str {
        "DEFAULT"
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

    /// Opens a set operand that has clauses of its own. Closed by `)`.
    fn set_operand_open(&self) -> &'static str {
        "("
    }
    /// The positions of set operations that need everything before them grouped.
    fn intersect_groups(&self, operations: &[SetOperationNode]) -> Vec<usize> {
        (1..operations.len())
            .filter(|&i| {
                operations[i].operator == SetOperator::Intersect
                    && operations[i - 1].operator != SetOperator::Intersect
            })
            .collect()
    }
    /// A binary string literal.
    fn bytes_literal(&self, bytes: &[u8]) -> String {
        format!("X'{}'", hex(bytes))
    }

    /// Writes `value` into the SQL text instead of binding it.
    fn append_literal(&mut self, value: &SqlValue) {
        let literal = match value {
            SqlValue::Null => "NULL".to_owned(),
            SqlValue::Bool(v) => if *v { "TRUE" } else { "FALSE" }.to_owned(),
            SqlValue::Int(v) => v.to_string(),
            SqlValue::Float(v) if v.is_finite() => v.to_string(),
            SqlValue::Float(_) => return self.set_error("a literal float must be finite"),
            SqlValue::Text(v) => format!("'{}'", self.sanitize_string_literal(v)),
            SqlValue::Bytes(v) => self.bytes_literal(v),
            #[cfg(feature = "decimal")]
            SqlValue::Decimal(v) => v.to_string(),
            #[cfg(feature = "uuid")]
            SqlValue::Uuid(v) => format!("'{v}'"),
            #[cfg(feature = "json")]
            SqlValue::Json(v) => format!("'{}'", self.sanitize_string_literal(&v.to_string())),
            #[cfg(feature = "chrono")]
            SqlValue::Date(v) => format!("'{v}'"),
            #[cfg(feature = "chrono")]
            SqlValue::Time(v) => format!("'{v}'"),
            #[cfg(feature = "chrono")]
            SqlValue::Timestamp(v) => format!("'{v}'"),
            #[cfg(feature = "chrono")]
            SqlValue::TimestampTz(v) => format!("'{}'", v.format("%Y-%m-%d %H:%M:%S%.f+00:00")),
        };
        self.append(&literal);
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
        // ----- Identifiers and references

        fn visit_identifier(&mut self, node: &IdentifierNode) -> VisitControl {
            if node.name.is_empty() { self.set_error("empty or invalid identifier"); }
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
            if node.column.name.is_empty() { self.set_error("expected a plain, unqualified column name"); }
            self.emit(&node.column);
            VisitControl::SkipChildren
        }

        fn visit_table(&mut self, node: &TableNode) -> VisitControl {
            self.emit(&node.table);
            VisitControl::SkipChildren
        }

        fn visit_alias(&mut self, node: &AliasNode) -> VisitControl {
            self.emit_op(&node.node);
            self.append(" AS ");
            self.emit_op(&node.alias);
            VisitControl::SkipChildren
        }

        fn visit_select_all(&mut self, _node: &SelectAllNode) -> VisitControl {
            self.append("*");
            VisitControl::SkipChildren
        }

        // ----- Values

        fn visit_value(&mut self, node: &ValueNode) -> VisitControl {
            if node.immediate == Some(true) || self.inline_depth > 0 {
                self.append_literal(&node.value);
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
                if self.inline_depth > 0 {
                    self.append_literal(value);
                } else {
                    self.parameters_mut().push(value.clone());
                    let placeholder = self.parameter_placeholder();
                    self.append(&placeholder);
                }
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
            self.append("DEFAULT ");
            let wrap = self.wraps_default_expressions()
                && !matches!(&*node.default_value, OperationNode::ValueNode(_) | OperationNode::ParensNode(_));
            if wrap { self.append("("); }
            self.inline_depth += 1;
            self.emit_op(&node.default_value);
            self.inline_depth -= 1;
            if wrap { self.append(")"); }
            VisitControl::SkipChildren
        }

        // ----- Expressions

        fn visit_and(&mut self, node: &AndNode) -> VisitControl {
            self.emit_op(&node.left);
            self.append(" AND ");
            self.emit_op(&node.right);
            VisitControl::SkipChildren
        }

        fn visit_or(&mut self, node: &OrNode) -> VisitControl {
            self.emit_op(&node.left);
            self.append(" OR ");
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
            if matches!(node.operator, Operator::ILike | Operator::NotILike) { self.require(Feature::ILike); }
            self.append(&node.operator.as_str().to_ascii_uppercase());
            VisitControl::SkipChildren
        }

        fn visit_binary_operation(&mut self, node: &BinaryOperationNode) -> VisitControl {
            if let OperationNode::OperatorNode(operator) = &*node.operator {
                if matches!(operator.operator, Operator::IsDistinctFrom | Operator::IsNotDistinctFrom) { self.require(Feature::DistinctFrom); }
                if matches!(operator.operator, Operator::In | Operator::NotIn)
                    && matches!(unwrapped(&node.right_operand), OperationNode::SelectQueryNode(q) if q.limit.is_some())
                {
                    self.require(Feature::LimitInSubquery);
                }
            }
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
            if node.order_by.is_some() && !node.func.eq_ignore_ascii_case("group_concat") { self.require(Feature::AggregateOrderBy); }
            if node.filter.is_some() { self.require(Feature::AggregateFilter); }
            if node.within_group.is_some() { self.require(Feature::WithinGroup); }
            self.append(&node.func); self.append("(");
            if node.distinct == Some(true) { self.append("DISTINCT "); }
            self.emit_list(&node.aggregated);
            if let Some(order) = &node.order_by { self.append(" "); self.emit(order); }
            self.append(")");
            if let Some(within) = &node.within_group { self.append(" WITHIN GROUP ("); self.emit(within); self.append(")"); }
            if let Some(filter) = &node.filter { self.append(" FILTER("); self.emit(filter); self.append(")"); }
            if let Some(over) = &node.over { self.append(" "); self.emit(over); }
            VisitControl::SkipChildren
        }

        fn visit_over(&mut self, node: &OverNode) -> VisitControl {
            self.append("OVER(");
            if let Some(partition) = &node.partition_by { self.emit(partition); if node.order_by.is_some() { self.append(" "); } }
            if let Some(order) = &node.order_by { self.emit(order); }
            if let Some(frame) = node.frame {
                if frame.units == FrameUnits::Groups { self.require(Feature::GroupsFrame); }
                if frame.start == FrameBound::UnboundedFollowing || frame.end == FrameBound::UnboundedPreceding { self.set_error("invalid window frame bounds"); }
                if node.partition_by.is_some() || node.order_by.is_some() { self.append(" "); }
                self.append(match frame.units { FrameUnits::Rows => "ROWS", FrameUnits::Range => "RANGE", FrameUnits::Groups => "GROUPS" });
                let bound = |bound: FrameBound| match bound {
                    FrameBound::UnboundedPreceding => "UNBOUNDED PRECEDING".to_owned(),
                    FrameBound::Preceding(n) => format!("{n} PRECEDING"),
                    FrameBound::CurrentRow => "CURRENT ROW".to_owned(),
                    FrameBound::Following(n) => format!("{n} FOLLOWING"),
                    FrameBound::UnboundedFollowing => "UNBOUNDED FOLLOWING".to_owned(),
                };
                self.append(&format!(" BETWEEN {} AND {}", bound(frame.start), bound(frame.end)));
            }
            self.append(")"); VisitControl::SkipChildren
        }

        fn visit_partition_by(&mut self, node: &PartitionByNode) -> VisitControl {
            self.append("PARTITION BY ");
            self.emit_list(&node.items);
            VisitControl::SkipChildren
        }

        fn visit_partition_by_item(&mut self, node: &PartitionByItemNode) -> VisitControl {
            match &node.partition_by {
                SimpleReferenceExpressionNode::Column(c) => self.emit(c),
                SimpleReferenceExpressionNode::Reference(r) => self.emit(r),
                SimpleReferenceExpressionNode::Expression(e) => self.emit_op(e),
            }
            VisitControl::SkipChildren
        }

        fn visit_case(&mut self, node: &CaseNode) -> VisitControl {
            self.append("CASE"); if let Some(value) = &node.value { self.append(" "); self.emit_op(value); }
            if let Some(whens) = &node.when { if !whens.is_empty() { self.append(" "); self.emit_list_with(whens, " "); } }
            if let Some(otherwise) = &node.else_result { self.append(" ELSE "); self.emit_op(otherwise); }
            self.append(" END"); if node.is_statement == Some(true) { self.append(" CASE"); }
            VisitControl::SkipChildren
        }

        fn visit_when(&mut self, node: &WhenNode) -> VisitControl {
            self.append("WHEN ");
            self.emit_op(&node.condition);
            if let Some(result) = &node.result {
                self.append(" THEN ");
                self.emit_op(result);
            }
            VisitControl::SkipChildren
        }

        fn visit_cast(&mut self, node: &CastNode) -> VisitControl {
            if let OperationNode::DataTypeNode(target) = &*node.data_type {
                if !self.supports_cast_type(&target.data_type) { self.set_error(format!("CAST to {:?} is not supported by this dialect", target.data_type)); }
            }
            self.append("CAST(");
            self.emit_op(&node.expression);
            self.append(" AS ");
            self.emit_op(&node.data_type);
            self.append(")");
            VisitControl::SkipChildren
        }

        fn visit_collate(&mut self, node: &CollateNode) -> VisitControl {
            self.append("COLLATE ");
            self.emit(&node.collation);
            VisitControl::SkipChildren
        }

        fn visit_tuple(&mut self, node: &TupleNode) -> VisitControl {
            self.append("(");
            self.emit_list(&node.values);
            self.append(")");
            VisitControl::SkipChildren
        }

        // ----- Statements

        // The current visitor API does not expose parent-node context. Root-query
        // SQL follows the TypeScript compiler ordering; parent-sensitive wrapping
        // of nested query nodes needs a parent-aware walker extension.
        fn visit_select_query(&mut self, node: &SelectQueryNode) -> VisitControl {
            if node.fetch.is_some() {
                self.require(Feature::Fetch);
                if node.limit.is_some() { self.set_error("use LIMIT or FETCH, not both"); }
                if node.order_by.is_none() && node.fetch.as_ref().is_some_and(|f| matches!(f.modifier, FetchModifier::WithTies)) {
                    self.set_error("FETCH ... WITH TIES needs ORDER BY");
                }
            }
            if node.offset.is_some() && node.limit.is_none() && node.fetch.is_none() { self.require(Feature::OffsetWithoutLimit); }
            let modifiers = node.end_modifiers.as_deref().unwrap_or_default();
            let locks = modifiers.iter().any(|m| matches!(m.modifier, Some(SelectModifier::ForUpdate | SelectModifier::ForShare | SelectModifier::ForNoKeyUpdate | SelectModifier::ForKeyShare)));
            let waits = modifiers.iter().any(|m| matches!(m.modifier, Some(SelectModifier::NoWait | SelectModifier::SkipLocked)));
            if waits && !locks && modifiers.iter().all(|m| m.raw_modifier.is_none()) {
                self.set_error("NOWAIT and SKIP LOCKED need a row lock such as FOR UPDATE");
            }
            let distinct = node.front_modifiers.iter().flatten().any(|m| matches!(m.modifier, Some(SelectModifier::Distinct)))
                || node.distinct_on.as_ref().is_some_and(|d| !d.is_empty());
            if locks && (distinct || node.set_operations.is_some() || node.group_by.is_some() || node.having.is_some()) {
                self.require(Feature::LockedDistinct);
            }
            if node.distinct_on.as_ref().is_some_and(|d| !d.is_empty()) { self.require(Feature::DistinctOn); }
            if let Some(explain) = &node.explain { self.emit(explain); self.append(" "); }
            if let Some(with) = &node.with { self.emit(with); self.append(" "); }
            // `INTERSECT` binds tighter than `UNION` and `EXCEPT` outside SQLite,
            // so the operations before it are grouped to keep call order.
            let groups = self.intersect_groups(node.set_operations.as_deref().unwrap_or_default());
            for _ in 0..groups.len() { self.append("("); }
            self.append("SELECT");
            if let Some(distinct_on) = &node.distinct_on { if !distinct_on.is_empty() { self.append(" "); self.append("DISTINCT ON ("); self.emit_list(distinct_on); self.append(")"); } }
            if let Some(modifiers) = &node.front_modifiers { if !modifiers.is_empty() { self.append(" "); self.emit_list_with(modifiers, " "); } }
            if let Some(top) = &node.top { self.append(" "); self.emit(top); }
            match &node.selections { Some(selections) if !selections.is_empty() => { self.append(" "); self.emit_list(selections); } _ => self.set_error("a select query needs at least one selection") }
            if let Some(from) = &node.from { self.append(" "); self.emit(from); }
            if let Some(joins) = &node.joins { if !joins.is_empty() { self.append(" "); self.emit_list_with(joins, " "); } }
            if let Some(filter) = &node.filter { self.append(" "); self.emit(filter); }
            if let Some(group) = &node.group_by { self.append(" "); self.emit(group); }
            if let Some(having) = &node.having { self.append(" "); self.emit(having); }
            if let Some(sets) = &node.set_operations { for (index, set) in sets.iter().enumerate() { if groups.contains(&index) { self.append(")"); } self.append(" "); self.emit(set); } }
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
            if node.replace == Some(true) && (node.or_action.is_some() || node.on_duplicate_key.is_some()) {
                self.set_error("REPLACE cannot be combined with IGNORE, OR or ON DUPLICATE KEY");
            }
            if node.with.is_some() { self.require(Feature::InsertWith); }
            if node.default_values == Some(true) { self.require(Feature::DefaultValues); }
            if node.on_conflict.is_some() && matches!(node.values.as_deref(), Some(OperationNode::SelectQueryNode(q)) if q.filter.is_none()) {
                self.require(Feature::UpsertFromUnfilteredSelect);
            }
            if node.replace == Some(true) { self.require(Feature::Replace); }
            if let Some(action) = &node.or_action { self.require(if action.action.eq_ignore_ascii_case("ignore") { Feature::OrIgnore } else { Feature::OrReplace }); }
            if let Some(explain) = &node.explain { self.emit(explain); self.append(" "); }
            if let Some(with) = &node.with { self.emit(with); self.append(" "); }
            self.append(if node.replace == Some(true) { "REPLACE" } else { "INSERT" });
            if let Some(action) = &node.or_action { self.append(" "); self.emit(action); }
            if let Some(top) = &node.top { self.append(" "); self.emit(top); }
            if let Some(into) = &node.into { self.append(" INTO "); self.emit(into); }
            if let Some(columns) = &node.columns { if columns.is_empty() { self.set_error("an insert column list cannot be empty"); }
                if let Some(OperationNode::ValuesNode(values)) = node.values.as_deref() {
                    let width = |item: &ValuesItemNode| match item { ValuesItemNode::ValueList(n) => n.values.len(), ValuesItemNode::PrimitiveValueList(n) => n.values.len() };
                    if values.values.iter().any(|item| width(item) != columns.len()) { self.set_error("each inserted row needs one value per column"); }
                } self.append(" ("); self.emit_list(columns); self.append(")"); }
            if let Some(output) = &node.output { self.append(" "); self.emit(output); }
            if let Some(values) = &node.values { self.append(" "); self.emit_op(values); }
            if node.default_values == Some(true) { self.append(" DEFAULT VALUES"); }
            else if node.values.is_none() { self.set_error("an insert needs values, a query or default values"); }
            if let Some(conflict) = &node.on_conflict { self.append(" "); self.emit(conflict); }
            if let Some(duplicate) = &node.on_duplicate_key { self.append(" "); self.emit(duplicate); }
            if let Some(returning) = &node.returning { self.append(" "); self.emit(returning); }
            if let Some(modifiers) = &node.end_modifiers { if !modifiers.is_empty() { self.append(" "); self.emit_list_with(modifiers, " "); } }
            VisitControl::SkipChildren
        }

        fn visit_update_query(&mut self, node: &UpdateQueryNode) -> VisitControl {
            if node.from.is_some() { self.require(Feature::UpdateFrom); }
            if node.order_by.is_some() || node.limit.is_some() { self.require(Feature::MutationLimit); }
            if let Some(explain) = &node.explain { self.emit(explain); self.append(" "); }
            if let Some(with) = &node.with { self.emit(with); self.append(" "); }
            self.append("UPDATE ");
            if let Some(top) = &node.top { self.emit(top); self.append(" "); }
            if let Some(table) = &node.table { self.emit_op(table); self.append(" "); }
            self.append("SET ");
            match &node.updates { Some(updates) if !updates.is_empty() => self.emit_list(updates), _ => self.set_error("an update needs at least one assignment") }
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
            let targets = &node.from.froms;
            if targets.len() > 1 {
                self.require(Feature::MultiTableDelete);
                if node.using.is_none() { self.set_error("deleting from several tables needs a USING clause"); }
            }
            if let Some(using) = &node.using {
                self.require(Feature::DeleteUsing);
                let sources: Vec<_> = using.tables.iter().chain(node.joins.iter().flatten().map(|join| &*join.table)).filter_map(exposed_name).collect();
                if targets.iter().filter_map(exposed_name).any(|target| !sources.contains(&target)) {
                    self.require(Feature::DeleteUsingWithoutTarget);
                }
            }
            if (targets.len() > 1 || node.using.is_some()) && (node.order_by.is_some() || node.limit.is_some()) {
                self.require(Feature::MultiTableMutationLimit);
            }
            if node.order_by.is_some() || node.limit.is_some() { self.require(Feature::MutationLimit); }
            if let Some(explain) = &node.explain { self.emit(explain); self.append(" "); }
            if let Some(with) = &node.with { self.emit(with); self.append(" "); }
            self.append("DELETE ");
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

        fn visit_merge_query(&mut self, node: &MergeQueryNode) -> VisitControl {
            if node.with.as_ref().is_some_and(|with| with.recursive == Some(true)) { self.set_error("MERGE cannot follow WITH RECURSIVE"); }
            self.require(Feature::Merge);
            if let Some(explain) = &node.explain { self.emit(explain); self.append(" "); }
            if let Some(with) = &node.with { self.emit(with); self.append(" "); }
            self.append("MERGE ");
            if let Some(top) = &node.top { self.emit(top); self.append(" "); }
            self.append("INTO ");
            match &node.into { MergeTargetNode::Table(table) => self.emit(table), MergeTargetNode::Alias(alias) => self.emit(alias) }
            match &node.using { Some(using) => { self.append(" "); self.emit(using); } None => self.set_error("a merge needs a USING source") }
            if node.whens.as_ref().is_none_or(|whens| whens.is_empty()) { self.set_error("a merge needs at least one WHEN branch"); }
            if let Some(whens) = &node.whens { for when in whens { self.append(" "); self.emit(when); } }
            if let Some(returning) = &node.returning { self.append(" "); self.emit(returning); }
            if let Some(output) = &node.output { self.append(" "); self.emit(output); }
            if let Some(modifiers) = &node.end_modifiers { for (index, modifier) in modifiers.iter().enumerate() { if index > 0 { self.append(" "); } self.emit_op(modifier); } }
            VisitControl::SkipChildren
        }

        // ----- Query clauses

        fn visit_selection(&mut self, node: &SelectionNode) -> VisitControl {
            match &node.selection {
                SelectionExpressionNode::Column(n) => self.emit(n),
                SelectionExpressionNode::Reference(n) => self.emit(n),
                SelectionExpressionNode::Alias(n) => self.emit(n),
                SelectionExpressionNode::SelectAll(n) => self.emit(n),
                SelectionExpressionNode::Expression(e) => self.emit_op(e),
            }
            VisitControl::SkipChildren
        }

        fn visit_from(&mut self, node: &FromNode) -> VisitControl {
            self.append("FROM ");
            self.emit_list(&node.froms);
            VisitControl::SkipChildren
        }

        fn visit_join(&mut self, node: &JoinNode) -> VisitControl {
            match node.join_type {
                JoinType::LateralInnerJoin | JoinType::LateralLeftJoin | JoinType::LateralCrossJoin => self.require(Feature::Lateral),
                JoinType::OuterApply | JoinType::CrossApply => self.require(Feature::Apply),
                JoinType::FullJoin => self.require(Feature::FullJoin),
                _ => {}
            }
            self.append(match node.join_type {
                JoinType::InnerJoin => "INNER JOIN ", JoinType::LeftJoin => "LEFT JOIN ",
                JoinType::RightJoin => "RIGHT JOIN ", JoinType::FullJoin => "FULL JOIN ",
                JoinType::CrossJoin => "CROSS JOIN ", JoinType::LateralInnerJoin => "INNER JOIN LATERAL ",
                JoinType::LateralLeftJoin => "LEFT JOIN LATERAL ", JoinType::LateralCrossJoin => "CROSS JOIN LATERAL ",
                JoinType::Using => "USING ", JoinType::OuterApply => "OUTER APPLY ", JoinType::CrossApply => "CROSS APPLY ",
            });
            self.emit_op(&node.table);
            if let Some(on) = &node.on { self.append(" "); self.emit(on); }
            VisitControl::SkipChildren
        }

        fn visit_on(&mut self, node: &OnNode) -> VisitControl {
            self.append("ON ");
            self.emit_op(&node.on);
            VisitControl::SkipChildren
        }

        fn visit_using(&mut self, node: &UsingNode) -> VisitControl {
            self.append("USING ");
            self.emit_list(&node.tables);
            VisitControl::SkipChildren
        }

        fn visit_where(&mut self, node: &WhereNode) -> VisitControl {
            self.append("WHERE ");
            self.emit_op(&node.filter);
            VisitControl::SkipChildren
        }

        fn visit_having(&mut self, node: &HavingNode) -> VisitControl {
            self.append("HAVING ");
            self.emit_op(&node.having);
            VisitControl::SkipChildren
        }

        fn visit_group_by(&mut self, node: &GroupByNode) -> VisitControl {
            self.append("GROUP BY ");
            self.emit_list(&node.items);
            VisitControl::SkipChildren
        }

        fn visit_group_by_item(&mut self, node: &GroupByItemNode) -> VisitControl {
            self.emit_op(&node.group_by);
            VisitControl::SkipChildren
        }

        fn visit_order_by(&mut self, node: &OrderByNode) -> VisitControl {
            self.append("ORDER BY ");
            self.emit_list(&node.items);
            VisitControl::SkipChildren
        }

        fn visit_order_by_item(&mut self, node: &OrderByItemNode) -> VisitControl {
            if node.nulls.is_some() && self.inline_depth == 0 { self.require(Feature::NullsOrder); }
            self.emit_op(&node.order_by);
            if let Some(direction) = &node.direction { self.append(" "); self.emit_op(direction); }
            if let Some(collation) = &node.collation { self.append(" "); self.emit(collation); }
            if let Some(nulls) = node.nulls { self.append(match nulls { NullsOrder::First => " NULLS FIRST", NullsOrder::Last => " NULLS LAST" }); }
            VisitControl::SkipChildren
        }

        fn visit_limit(&mut self, node: &LimitNode) -> VisitControl {
            self.append("LIMIT ");
            self.emit_op(&node.limit);
            VisitControl::SkipChildren
        }

        fn visit_offset(&mut self, node: &OffsetNode) -> VisitControl {
            self.append("OFFSET ");
            self.emit_op(&node.offset);
            VisitControl::SkipChildren
        }

        fn visit_fetch(&mut self, node: &FetchNode) -> VisitControl {
            self.append("FETCH NEXT ");
            self.emit(&node.row_count);
            self.append(match node.modifier { FetchModifier::Only => " ROWS ONLY", FetchModifier::WithTies => " ROWS WITH TIES" });
            VisitControl::SkipChildren
        }

        fn visit_top(&mut self, node: &TopNode) -> VisitControl {
            self.append("TOP(");
            match &node.expression { NumericLiteral::Number(value) => self.append(&value.to_string()), NumericLiteral::BigInt(value) => self.append(&value.to_string()) }
            self.append(")");
            if let Some(modifier) = node.modifiers {
                self.append(" ");
                self.append(match modifier { TopModifier::Percent => "PERCENT", TopModifier::WithTies => "WITH TIES", TopModifier::PercentWithTies => "PERCENT WITH TIES" });
            }
            VisitControl::SkipChildren
        }

        fn visit_returning(&mut self, node: &ReturningNode) -> VisitControl {
            self.require(Feature::Returning);
            if node.selections.is_empty() { self.set_error("a returning list cannot be empty"); }
            self.append("RETURNING ");
            self.emit_list(&node.selections);
            VisitControl::SkipChildren
        }

        fn visit_output(&mut self, node: &OutputNode) -> VisitControl {
            self.append("OUTPUT ");
            self.emit_list(&node.selections);
            VisitControl::SkipChildren
        }

        fn visit_with(&mut self, node: &WithNode) -> VisitControl {
            self.append("WITH ");
            if node.recursive == Some(true) {
                self.append("RECURSIVE ");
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
            if matches!(unwrapped(&node.expression), OperationNode::InsertQueryNode(_) | OperationNode::UpdateQueryNode(_) | OperationNode::DeleteQueryNode(_) | OperationNode::MergeQueryNode(_)) {
                self.require(Feature::CteMutation);
            }
            if node.materialized.is_some() { self.require(Feature::CteMaterialized); }
            self.emit(&node.name);
            self.append(" AS ");
            if let Some(materialized) = node.materialized {
                if !materialized { self.append("NOT "); }
                self.append("MATERIALIZED ");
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
            if node.values.is_empty() || node.values.iter().any(|item| match item { ValuesItemNode::ValueList(n) => n.values.is_empty(), ValuesItemNode::PrimitiveValueList(n) => n.values.is_empty() }) {
                self.set_error("VALUES needs at least one row, and each row at least one value");
            }
            self.append("VALUES ");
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
                SetOperator::Union => "UNION",
                SetOperator::Intersect => "INTERSECT",
                SetOperator::Except => "EXCEPT",
            });
            if node.all {
                self.append(" ALL");
            }
            self.append(" ");
            let compound = matches!(node.expression.as_ref(), OperationNode::SelectQueryNode(query)
                if query.set_operations.is_some() || query.order_by.is_some() || query.limit.is_some()
                    || query.offset.is_some() || query.fetch.is_some() || query.with.is_some()
                    || query.end_modifiers.is_some() || query.explain.is_some());
            if compound { let open = self.set_operand_open(); self.append(open); }
            self.emit_op(&node.expression);
            if compound { self.append(")"); }
            VisitControl::SkipChildren
        }

        fn visit_on_conflict(&mut self, node: &OnConflictNode) -> VisitControl {
            self.require(Feature::OnConflict); if node.constraint.is_some() { self.require(Feature::OnConstraint); }
            self.append("ON CONFLICT");
            if node.columns.as_ref().is_some_and(|columns| columns.is_empty()) { self.set_error("an ON CONFLICT column list cannot be empty"); }
            if let Some(columns) = &node.columns { self.append(" ("); self.emit_list(columns); self.append(")"); }
            else if let Some(constraint) = &node.constraint { self.append(" ON CONSTRAINT "); self.emit(constraint); }
            else if let Some(expression) = &node.index_expression { self.append(" ("); self.emit_op(expression); self.append(")"); }
            if let Some(where_clause) = &node.index_where { self.append(" "); self.emit(where_clause); }
            if node.do_nothing == Some(true) { self.append(" DO NOTHING"); }
            else if let Some(updates) = &node.updates { self.append(" DO UPDATE SET "); self.emit_list(updates); if let Some(where_clause) = &node.update_where { self.append(" "); self.emit(where_clause); } }
            VisitControl::SkipChildren
        }

        fn visit_on_duplicate_key(&mut self, node: &OnDuplicateKeyNode) -> VisitControl {
            self.require(Feature::OnDuplicateKey);
            self.append("ON DUPLICATE KEY UPDATE "); self.emit_list(&node.updates); VisitControl::SkipChildren
        }

        fn visit_or_action(&mut self, node: &OrActionNode) -> VisitControl {
            self.append(&node.action.to_ascii_uppercase()); VisitControl::SkipChildren
        }

        fn visit_column_update(&mut self, node: &ColumnUpdateNode) -> VisitControl {
            self.emit_op(&node.column);
            self.append(" = ");
            self.emit_op(&node.value);
            VisitControl::SkipChildren
        }

        fn visit_matched(&mut self, node: &MatchedNode) -> VisitControl {
            if node.not { self.append("NOT "); }
            self.append("MATCHED");
            if node.by_source { self.append(" BY SOURCE"); }
            VisitControl::SkipChildren
        }

        fn visit_select_modifier(&mut self, node: &SelectModifierNode) -> VisitControl {
            match node.modifier {
                Some(SelectModifier::ForNoKeyUpdate | SelectModifier::ForKeyShare) => self.require(Feature::KeyLock),
                Some(SelectModifier::ForUpdate | SelectModifier::ForShare | SelectModifier::NoWait | SelectModifier::SkipLocked) => self.require(Feature::RowLock),
                _ => {}
            }
            if let Some(raw) = &node.raw_modifier { self.emit_op(raw); }
            else if let Some(modifier) = node.modifier {
                self.append(match modifier {
                    SelectModifier::ForKeyShare => "FOR KEY SHARE", SelectModifier::ForNoKeyUpdate => "FOR NO KEY UPDATE",
                    SelectModifier::ForUpdate => "FOR UPDATE", SelectModifier::ForShare => "FOR SHARE",
                    SelectModifier::NoWait => "NOWAIT", SelectModifier::SkipLocked => "SKIP LOCKED", SelectModifier::Distinct => "DISTINCT",
                });
            }
            if let Some(of) = &node.of { if !of.is_empty() { self.append(" OF "); self.emit_list(of); } }
            VisitControl::SkipChildren
        }

        fn visit_explain(&mut self, node: &ExplainNode) -> VisitControl {
            let analyze = matches!(node.options.as_deref(), Some(OperationNode::RawNode(raw)) if raw.sql_fragments.iter().any(|f| f.to_ascii_uppercase().contains("ANALYZE")));
            if analyze { self.require(Feature::ExplainAnalyze); }
            if let Some(format) = node.format {
                if !self.supports_explain_format(format, analyze) { self.set_error(format!("EXPLAIN format {format:?} is not supported by this dialect")); }
            }
            self.append("EXPLAIN");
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
                if let Some(format) = node.format { self.append("FORMAT"); let assignment = self.explain_option_assignment(); self.append(assignment); self.append(match format { ExplainFormat::Text => "TEXT", ExplainFormat::Xml => "XML", ExplainFormat::Json => "JSON", ExplainFormat::Yaml => "YAML", ExplainFormat::Traditional => "TRADITIONAL", ExplainFormat::Tree => "TREE" }); }
                self.append(right);
            }
            VisitControl::SkipChildren
        }

        // ----- JSON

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
            if node.values.len() > 1 { self.require(Feature::JsonOperatorChain); }
            for (index, value) in node.values.iter().enumerate() {
                if index + 1 == node.values.len() { self.emit(&node.operator); }
                else { self.append("->"); }
                self.emit(value);
            }
            VisitControl::SkipChildren
        }

        // ----- Tables and columns

        fn visit_create_table(&mut self, node: &CreateTableNode) -> VisitControl {
            if node.columns.iter().any(|c| c.if_not_exists == Some(true)) {
                self.require(Feature::ColumnIfNotExists);
            }
            if node.on_commit.is_some() {
                self.require(Feature::OnCommit);
                if node.temporary != Some(true) && node.front_modifiers.is_none() { self.set_error("ON COMMIT needs a temporary table"); }
            }
            self.append("CREATE ");
            if let Some(modifiers) = &node.front_modifiers { if !modifiers.is_empty() { self.emit_list_with(modifiers, " "); self.append(" "); } }
            if node.temporary == Some(true) { self.append("TEMPORARY "); }
            self.append("TABLE "); if node.if_not_exists == Some(true) { self.append("IF NOT EXISTS "); }
            self.emit(&node.table);
            if node.select_query.is_some() && (!node.columns.is_empty() || node.constraints.is_some() || node.indexes.is_some()) {
                self.set_error("CREATE TABLE ... AS SELECT cannot also define columns, constraints or indexes");
            }
            if node.select_query.is_none() {
                self.append(" ("); let mut first = true;
                for column in &node.columns { if !first { self.append(", "); } first = false; self.emit(column); }
                if let Some(constraints) = &node.constraints { for constraint in constraints { if !first { self.append(", "); } first = false; match constraint { ConstraintNode::PrimaryKey(v) => self.emit(v), ConstraintNode::Unique(v) => self.emit(v), ConstraintNode::Check(v) => self.emit(v), ConstraintNode::ForeignKey(v) => self.emit(v) } } }
                if let Some(indexes) = &node.indexes { for index in indexes { if !first { self.append(", "); } first = false; self.emit(index); } }
                self.append(")");
            }
            if let Some(on_commit) = node.on_commit { self.append(" ON COMMIT "); self.append(match on_commit { OnCommitAction::PreserveRows => "PRESERVE ROWS", OnCommitAction::DeleteRows => "DELETE ROWS", OnCommitAction::Drop => "DROP" }); }
            if let Some(modifiers) = &node.end_modifiers { if !modifiers.is_empty() { self.append(" "); self.emit_list_with(modifiers, " "); } }
            if let Some(query) = &node.select_query { self.append(" AS "); self.emit_op(query); }
            VisitControl::SkipChildren
        }

        fn visit_drop_table(&mut self, node: &DropTableNode) -> VisitControl {
            if node.temporary == Some(true) { self.require(Feature::DropTemporaryTable); }
            if node.cascade == Some(true) { self.require(Feature::DropCascade); }
            self.append("DROP "); if node.temporary == Some(true) { self.append("TEMPORARY "); }
            self.append("TABLE "); if node.if_exists == Some(true) { self.append("IF EXISTS "); }
            self.emit(&node.table); if node.cascade == Some(true) { self.append(" CASCADE"); }
            VisitControl::SkipChildren
        }

        fn visit_alter_table(&mut self, node: &AlterTableNode) -> VisitControl {
            let changes = node.column_alterations.as_deref().unwrap_or_default();
            if node.set_schema.is_some() { self.require(Feature::SetSchema); }
            if changes.len() > 1 {
                self.require(Feature::MultipleAlterations);
                if changes.iter().any(|c| matches!(c, AlterTableColumnAlterationNode::RenameColumn(_))) { self.require(Feature::CombinedRenameColumn); }
            }
            for change in changes {
                match change {
                    AlterTableColumnAlterationNode::AddColumn(add) => {
                        if add.column.if_not_exists == Some(true) { self.require(Feature::AddColumnIfNotExists); }
                        if add.column.primary_key == Some(true) || add.column.unique == Some(true) { self.require(Feature::AddKeyColumn); }
                    }
                    AlterTableColumnAlterationNode::AddConstraint(add) => {
                        if !matches!(add.constraint, ConstraintNode::Check(_)) { self.require(Feature::AddKeyConstraint); }
                    }
                    AlterTableColumnAlterationNode::DropIndex(_) => self.require(Feature::AlterDropIndex),
                    _ => {}
                }
            }
            self.append("ALTER TABLE "); self.emit(&node.table); self.append(" ");
            let alterations = node.column_alterations.as_deref().unwrap_or_default();
            let actions = alterations.len();
            let standalone = [node.rename_to.is_some(), node.set_schema.is_some(), node.rename_constraint.is_some()]
                .into_iter().filter(|present| *present).count();
            if actions + standalone == 0 { self.set_error("ALTER TABLE needs at least one change"); }
            if standalone > 1 || (standalone == 1 && actions > 0) {
                self.set_error("renaming or moving cannot be combined with other ALTER TABLE changes");
            }
            if let Some(rename_to) = &node.rename_to { self.append("RENAME TO "); self.emit(rename_to); }
            if let Some(schema) = &node.set_schema { self.append("SET SCHEMA "); self.emit(schema); }
            if let Some(rename) = &node.rename_constraint { self.emit(rename); }
            let mut separator = "";
            for alteration in alterations {
                self.append(separator); separator = ", ";
                match alteration {
                    AlterTableColumnAlterationNode::RenameColumn(value) => self.emit(value),
                    AlterTableColumnAlterationNode::AddColumn(value) => self.emit(value),
                    AlterTableColumnAlterationNode::DropColumn(value) => self.emit(value),
                    AlterTableColumnAlterationNode::AlterColumn(value) => self.emit(value),
                    AlterTableColumnAlterationNode::ModifyColumn(value) => self.emit(value),
                    AlterTableColumnAlterationNode::AddConstraint(value) => self.emit(value),
                    AlterTableColumnAlterationNode::DropConstraint(value) => self.emit(value),
                    AlterTableColumnAlterationNode::AddIndex(value) => { self.append("ADD "); self.emit(value); }
                    AlterTableColumnAlterationNode::DropIndex(value) => {
                        self.append("DROP INDEX ");
                        if value.if_exists == Some(true) { self.require(Feature::DropIndexIfExists); self.append("IF EXISTS "); }
                        self.emit(&value.name);
                        if value.table.is_some() || value.cascade == Some(true) { self.set_error("ALTER TABLE ... DROP INDEX takes only a name"); }
                    }
                }
            }
            VisitControl::SkipChildren
        }

        fn visit_column_definition(&mut self, node: &ColumnDefinitionNode) -> VisitControl {
            if node.auto_increment == Some(true) {
                self.require(Feature::AutoIncrement);
                let integer_key = node.primary_key == Some(true)
                    && matches!(&*node.data_type, OperationNode::DataTypeNode(t) if t.data_type == ColumnDataType::Integer);
                if !integer_key { self.require(Feature::AutoIncrementAnyColumn); }
            }
            if node.unsigned == Some(true) { self.require(Feature::Unsigned); }
            if node.identity == Some(true) { self.require(Feature::Identity); }
            if node.nulls_not_distinct == Some(true) { self.require(Feature::NullsNotDistinct); }
            if node.if_not_exists == Some(true) { self.append("IF NOT EXISTS "); }
            self.emit(&node.column); self.append(" "); self.emit_op(&node.data_type);
            if node.unsigned == Some(true) { self.append(" UNSIGNED"); }
            if let Some(modifiers) = &node.front_modifiers { if !modifiers.is_empty() { self.append(" "); self.emit_list_with(modifiers, " "); } }
            if let Some(generated) = &node.generated { self.append(" "); self.emit(generated); }
            if node.identity == Some(true) { self.append(" IDENTITY"); }
            if let Some(default) = &node.default_to { self.append(" "); self.emit(default); }
            if node.not_null == Some(true) { self.append(" NOT NULL"); }
            if node.unique == Some(true) { self.append(" UNIQUE"); }
            if node.nulls_not_distinct == Some(true) { self.append(" NULLS NOT DISTINCT"); }
            if node.primary_key == Some(true) { self.append(" PRIMARY KEY"); }
            if node.auto_increment == Some(true) { let auto = self.auto_increment(); self.append(" "); self.append(auto); }
            if let Some(references) = &node.references { self.append(" "); self.emit(references); }
            if let Some(check) = &node.check { self.append(" "); self.emit(check); }
            if let Some(modifiers) = &node.end_modifiers { if !modifiers.is_empty() { self.append(" "); self.emit_list_with(modifiers, " "); } }
            VisitControl::SkipChildren
        }

        fn visit_data_type(&mut self, node: &DataTypeNode) -> VisitControl {
            if !self.supports_data_type(&node.data_type) { self.set_error(format!("{:?} is not supported by this dialect", node.data_type)); }
            let value = match &node.data_type {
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
                ColumnDataType::Custom(name) => {
                    if name.trim().is_empty() || !name.chars().all(|c| c.is_alphanumeric() || " _.,()[]".contains(c)) { self.set_error(format!("invalid data type name {name}")); }
                    self.append(name); return VisitControl::SkipChildren;
                },
            };
            self.append(value); VisitControl::SkipChildren
        }

        fn visit_generated(&mut self, node: &GeneratedNode) -> VisitControl {
            if node.identity == Some(true) { self.require(Feature::Identity); }
            else if node.stored != Some(true) { self.require(Feature::VirtualColumn); }
            self.append("GENERATED "); if node.always == Some(true) { self.append("ALWAYS "); }
            if node.by_default == Some(true) { self.append("BY DEFAULT "); } self.append("AS ");
            if node.identity == Some(true) { self.append("IDENTITY"); }
            if let Some(expression) = &node.expression { self.append("("); self.inline_depth += 1; self.emit_op(expression); self.inline_depth -= 1; self.append(")"); }
            if node.stored == Some(true) { self.append(" STORED"); } VisitControl::SkipChildren
        }

        fn visit_add_column(&mut self, node: &AddColumnNode) -> VisitControl {
            self.append("ADD COLUMN ");
            self.emit(&node.column);
            VisitControl::SkipChildren
        }

        fn visit_modify_column(&mut self, node: &ModifyColumnNode) -> VisitControl {
            self.require(Feature::ModifyColumn);
            self.append("MODIFY COLUMN "); self.emit(&node.column); VisitControl::SkipChildren
        }

        fn visit_alter_column(&mut self, node: &AlterColumnNode) -> VisitControl {
            if node.set_default.is_some() || node.drop_default { self.require(Feature::AlterColumnDefault); }
            if node.data_type.is_some() || node.set_not_null || node.drop_not_null { self.require(Feature::AlterColumnType); }
            // Each change is its own `ALTER COLUMN` action.
            let mut separator = "";
            macro_rules! action {
                () => {{
                    self.append(separator);
                    separator = ", ";
                    self.append("ALTER COLUMN "); self.emit(&node.column); self.append(" ");
                }};
            }
            if let Some(data_type) = &node.data_type {
                action!();
                if self.announces_new_column_data_type() { self.append("TYPE "); }
                self.emit_op(data_type);
                if let Some(expression) = &node.data_type_expression { self.append(" USING "); self.inline_depth += 1; self.emit(expression); self.inline_depth -= 1; }
            }
            if let Some(default) = &node.set_default { action!(); self.append("SET DEFAULT "); self.inline_depth += 1; self.emit_op(default); self.inline_depth -= 1; }
            if node.drop_default { action!(); self.append("DROP DEFAULT"); }
            if node.set_not_null { action!(); self.append("SET NOT NULL"); }
            if node.drop_not_null { action!(); self.append("DROP NOT NULL"); }
            if separator.is_empty() { self.set_error("ALTER COLUMN needs at least one change"); }
            VisitControl::SkipChildren
        }

        fn visit_rename_column(&mut self, node: &RenameColumnNode) -> VisitControl {
            self.append("RENAME COLUMN "); self.emit(&node.column); self.append(" TO "); self.emit(&node.rename_to); VisitControl::SkipChildren
        }

        fn visit_drop_column(&mut self, node: &DropColumnNode) -> VisitControl {
            if node.if_exists == Some(true) { self.require(Feature::DropColumnIfExists); }
            self.append("DROP COLUMN ");
            if node.if_exists == Some(true) { self.append("IF EXISTS "); }
            self.emit(&node.column);
            VisitControl::SkipChildren
        }

        // ----- Constraints and indexes

        fn visit_references(&mut self, node: &ReferencesNode) -> VisitControl {
            self.append("REFERENCES ");
            self.emit(&node.table);
            self.append(" (");
            self.emit_list(&node.columns);
            self.append(")");
            if let Some(action) = node.on_delete {
                self.append(" ON DELETE ");
                self.append(foreign_action(action));
            }
            if let Some(action) = node.on_update {
                self.append(" ON UPDATE ");
                self.append(foreign_action(action));
            }
            VisitControl::SkipChildren
        }

        fn visit_primary_key_constraint(&mut self, node: &PrimaryKeyConstraintNode) -> VisitControl {
            if node.deferrable.is_some() || node.initially_deferred.is_some() { self.require(Feature::DeferrableKey); }
            if let Some(name) = &node.name { self.append("CONSTRAINT "); self.emit(name); self.append(" "); }
            self.append("PRIMARY KEY ("); self.emit_list(&node.columns); self.append(")");
            if let Some(deferrable) = node.deferrable { self.append(if deferrable { " DEFERRABLE" } else { " NOT DEFERRABLE" }); }
            if let Some(initially) = node.initially_deferred { self.append(if initially { " INITIALLY DEFERRED" } else { " INITIALLY IMMEDIATE" }); }
            VisitControl::SkipChildren
        }

        fn visit_unique_constraint(&mut self, node: &UniqueConstraintNode) -> VisitControl {
            if node.deferrable.is_some() || node.initially_deferred.is_some() { self.require(Feature::DeferrableKey); }
            if node.nulls_not_distinct == Some(true) { self.require(Feature::NullsNotDistinct); }
            if let Some(name) = &node.name { self.append("CONSTRAINT "); self.emit(name); self.append(" "); }
            self.append("UNIQUE"); if node.nulls_not_distinct == Some(true) { self.append(" NULLS NOT DISTINCT"); }
            self.append(" ("); self.emit_list(&node.columns); self.append(")");
            if let Some(deferrable) = node.deferrable { self.append(if deferrable { " DEFERRABLE" } else { " NOT DEFERRABLE" }); }
            if let Some(initially) = node.initially_deferred { self.append(if initially { " INITIALLY DEFERRED" } else { " INITIALLY IMMEDIATE" }); }
            VisitControl::SkipChildren
        }

        fn visit_check_constraint(&mut self, node: &CheckConstraintNode) -> VisitControl {
            if let Some(name) = &node.name {
                self.append("CONSTRAINT ");
                self.emit(name);
                self.append(" ");
            }
            self.append("CHECK (");
            self.inline_depth += 1;
            self.emit_op(&node.expression);
            self.inline_depth -= 1;
            self.append(")");
            VisitControl::SkipChildren
        }

        fn visit_foreign_key_constraint(&mut self, node: &ForeignKeyConstraintNode) -> VisitControl {
            if node.deferrable.is_some() || node.initially_deferred.is_some() { self.require(Feature::DeferrableForeignKey); }
            if let Some(name) = &node.name { self.append("CONSTRAINT "); self.emit(name); self.append(" "); }
            self.append("FOREIGN KEY ("); self.emit_list(&node.columns); self.append(") ");
            let mut references = node.references.clone();
            if node.on_delete.is_some() { references.on_delete = None; }
            if node.on_update.is_some() { references.on_update = None; }
            self.emit(&references);
            if let Some(action) = node.on_delete { self.append(" ON DELETE "); self.append(foreign_action(action)); }
            if let Some(action) = node.on_update { self.append(" ON UPDATE "); self.append(foreign_action(action)); }
            if let Some(deferrable) = node.deferrable { self.append(if deferrable { " DEFERRABLE" } else { " NOT DEFERRABLE" }); }
            if let Some(initially) = node.initially_deferred { self.append(if initially { " INITIALLY DEFERRED" } else { " INITIALLY IMMEDIATE" }); }
            VisitControl::SkipChildren
        }

        fn visit_add_constraint(&mut self, node: &AddConstraintNode) -> VisitControl {
            self.append("ADD ");
            match &node.constraint {
                ConstraintNode::PrimaryKey(value) => self.emit(value),
                ConstraintNode::Unique(value) => self.emit(value),
                ConstraintNode::Check(value) => self.emit(value),
                ConstraintNode::ForeignKey(value) => self.emit(value),
            }
            VisitControl::SkipChildren
        }

        fn visit_drop_constraint(&mut self, node: &DropConstraintNode) -> VisitControl {
            if node.if_exists == Some(true) || node.modifier.is_some() { self.require(Feature::DropConstraintModifier); }
            self.append("DROP CONSTRAINT "); if node.if_exists == Some(true) { self.append("IF EXISTS "); }
            self.emit(&node.constraint_name);
            if let Some(modifier) = node.modifier { self.append(match modifier { DropConstraintModifier::Cascade => " CASCADE", DropConstraintModifier::Restrict => " RESTRICT" }); }
            VisitControl::SkipChildren
        }

        fn visit_rename_constraint(&mut self, node: &RenameConstraintNode) -> VisitControl {
            self.require(Feature::RenameConstraint);
            self.append("RENAME CONSTRAINT "); self.emit(&node.old_name); self.append(" TO "); self.emit(&node.new_name); VisitControl::SkipChildren
        }

        fn visit_create_index(&mut self, node: &CreateIndexNode) -> VisitControl {
            self.check_create_index(node);
            self.append("CREATE "); if node.unique == Some(true) { self.append("UNIQUE "); }
            self.append("INDEX "); if node.if_not_exists == Some(true) { self.append("IF NOT EXISTS "); }
            self.emit(&node.name);
            if let Some(table) = &node.table { self.append(" ON "); self.emit(table); }
            if let Some(using) = &node.using { self.append(" USING "); self.emit(using); }
            if let Some(columns) = &node.columns { self.append(" ("); self.inline_depth += 1; self.emit_list(columns); self.inline_depth -= 1; self.append(")"); }
            if node.nulls_not_distinct == Some(true) { self.append(" NULLS NOT DISTINCT"); }
            if let Some(where_clause) = &node.where_clause { self.append(" "); self.inline_depth += 1; self.emit(where_clause); self.inline_depth -= 1; }
            VisitControl::SkipChildren
        }

        fn visit_drop_index(&mut self, node: &DropIndexNode) -> VisitControl {
            if node.table.is_none() { self.require(Feature::DropIndexWithoutTable); } else { self.require(Feature::DropIndexOnTable); }
            if node.if_exists == Some(true) { self.require(Feature::DropIndexIfExists); }
            if node.cascade == Some(true) { self.require(Feature::DropIndexCascade); }
            self.append("DROP INDEX "); if node.if_exists == Some(true) { self.append("IF EXISTS "); }
            self.emit(&node.name); if let Some(table) = &node.table { self.append(" ON "); self.emit(table); }
            if node.cascade == Some(true) { self.append(" CASCADE"); } VisitControl::SkipChildren
        }

        fn visit_add_index(&mut self, node: &AddIndexNode) -> VisitControl {
            self.require(Feature::InlineIndex);
            if node.unique == Some(true) { self.append("UNIQUE "); }
            self.append("INDEX ");
            if node.if_not_exists == Some(true) { self.append("IF NOT EXISTS "); }
            self.emit(&node.name);
            if let Some(columns) = &node.columns { self.append(" ("); self.emit_list(columns); self.append(")"); }
            if let Some(using) = &node.using { self.append(" USING "); self.emit(using); }
            VisitControl::SkipChildren
        }

        // ----- Views, schemas and types

        fn visit_create_view(&mut self, node: &CreateViewNode) -> VisitControl {
            let materialized = node.materialized == Some(true);
            if node.or_replace == Some(true) {
                self.require(Feature::ViewOrReplace);
                if materialized || node.if_not_exists == Some(true) { self.set_error("OR REPLACE cannot be combined with MATERIALIZED or IF NOT EXISTS"); }
            }
            if node.temporary == Some(true) {
                self.require(Feature::TemporaryView);
                if materialized { self.set_error("a materialized view cannot be temporary"); }
            }
            if node.if_not_exists == Some(true) && !materialized { self.require(Feature::ViewIfNotExists); }
            if node.materialized == Some(true) { self.require(Feature::ViewMaterialized); }
            self.append("CREATE ");
            if node.or_replace == Some(true) { self.append("OR REPLACE "); }
            if node.materialized == Some(true) { self.append("MATERIALIZED "); }
            if node.temporary == Some(true) { self.append("TEMPORARY "); }
            self.append("VIEW "); if node.if_not_exists == Some(true) { self.append("IF NOT EXISTS "); }
            self.emit(&node.name); self.append(" ");
            if let Some(columns) = &node.columns { self.append("("); self.emit_list(columns); self.append(") "); }
            if let Some(query) = &node.as_query { self.append("AS "); self.inline_depth += 1; match query { CreateViewAsNode::SelectQuery(value) => self.emit(value), CreateViewAsNode::Raw(value) => self.emit(value) }; self.inline_depth -= 1; }
            VisitControl::SkipChildren
        }

        fn visit_drop_view(&mut self, node: &DropViewNode) -> VisitControl {
            if node.cascade == Some(true) { self.require(Feature::DropCascade); }
            if node.materialized == Some(true) { self.require(Feature::ViewMaterialized); }
            self.append("DROP "); if node.materialized == Some(true) { self.append("MATERIALIZED "); }
            self.append("VIEW "); if node.if_exists == Some(true) { self.append("IF EXISTS "); }
            self.emit(&node.name); if node.cascade == Some(true) { self.append(" CASCADE"); } VisitControl::SkipChildren
        }

        fn visit_refresh_materialized_view(&mut self, node: &RefreshMaterializedViewNode) -> VisitControl {
            if node.concurrently == Some(true) && node.with_no_data == Some(true) { self.set_error("CONCURRENTLY cannot be combined with WITH NO DATA"); }
            self.require(Feature::ViewMaterialized);
            self.append("REFRESH MATERIALIZED VIEW "); if node.concurrently == Some(true) { self.append("CONCURRENTLY "); }
            self.emit(&node.name); self.append(if node.with_no_data == Some(true) { " WITH NO DATA" } else { " WITH DATA" }); VisitControl::SkipChildren
        }

        fn visit_create_schema(&mut self, node: &CreateSchemaNode) -> VisitControl {
            self.require(Feature::Schema);
            self.append("CREATE SCHEMA ");
            if node.if_not_exists == Some(true) { self.append("IF NOT EXISTS "); }
            self.emit(&node.schema);
            VisitControl::SkipChildren
        }

        fn visit_drop_schema(&mut self, node: &DropSchemaNode) -> VisitControl {
            if node.cascade == Some(true) { self.require(Feature::DropSchemaCascade); }
            self.require(Feature::Schema);
            self.append("DROP SCHEMA ");
            if node.if_exists == Some(true) { self.append("IF EXISTS "); }
            self.emit(&node.schema);
            if node.cascade == Some(true) { self.append(" CASCADE"); }
            VisitControl::SkipChildren
        }

        fn visit_create_type(&mut self, node: &CreateTypeNode) -> VisitControl {
            self.require(Feature::CreateType);
            self.append("CREATE TYPE "); self.emit(&node.name);
            if let Some(values) = &node.enum_values { self.append(" AS ENUM "); self.emit(values); }
            VisitControl::SkipChildren
        }

        fn visit_alter_type(&mut self, node: &AlterTypeNode) -> VisitControl {
            self.require(Feature::CreateType);
            self.append("ALTER TYPE "); self.emit(&node.name); self.append(" ");
            if let Some(value) = &node.add_value { self.emit(value); }
            else if let Some(value) = &node.rename_to { self.append("RENAME TO "); self.emit(value); }
            else if let Some(value) = &node.rename_value { self.emit(value); }
            else if let Some(value) = &node.set_schema { self.append("SET SCHEMA "); self.emit(value); }
            VisitControl::SkipChildren
        }

        fn visit_drop_type(&mut self, node: &DropTypeNode) -> VisitControl {
            self.require(Feature::CreateType);
            self.append("DROP TYPE "); if node.if_exists == Some(true) { self.append("IF EXISTS "); }
            self.emit(&node.name); if let Some(names) = &node.additional_names { if !names.is_empty() { self.append(", "); self.emit_list(names); } }
            if node.cascade == Some(true) { self.append(" CASCADE"); } VisitControl::SkipChildren
        }

        fn visit_add_value(&mut self, node: &AddValueNode) -> VisitControl {
            self.append("ADD VALUE "); if node.if_not_exists == Some(true) { self.append("IF NOT EXISTS "); }
            self.emit(&node.value); if let Some(neighbor) = &node.neighbor_value { self.append(if node.is_before == Some(true) { " BEFORE " } else { " AFTER " }); self.emit(neighbor); }
            VisitControl::SkipChildren
        }

        fn visit_rename_value(&mut self, node: &RenameValueNode) -> VisitControl {
            self.append("RENAME VALUE "); self.emit(&node.old_value); self.append(" TO "); self.emit(&node.new_value); VisitControl::SkipChildren
        }
    }

    template DefaultSqlCompiler {
        // ----- Compilation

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

        // ----- State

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
        fn inline_depth_mut(&mut self) -> &mut usize {
            &mut self.inline_depth
        }

        // ----- Output helpers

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

    // -------------------- Dialect Settings --------------------

    impl SqlCompiler for SqliteDialect using DefaultSqlCompiler {
        fn supports(&self, feature: Feature) -> bool {
            !matches!(
                feature,
                Feature::OnConstraint
                | Feature::OnDuplicateKey
                | Feature::DistinctOn
                | Feature::Lateral
                | Feature::Apply
                | Feature::RowLock
                | Feature::KeyLock
                | Feature::Merge
                | Feature::ILike
                | Feature::ViewMaterialized
                | Feature::CreateType
                | Feature::Schema
                | Feature::AlterColumnType
                | Feature::ModifyColumn
                | Feature::InlineIndex
                | Feature::Fetch
                | Feature::OffsetWithoutLimit
                | Feature::DeleteUsing
                | Feature::MultiTableDelete
                | Feature::MutationLimit
                | Feature::CteMutation
                | Feature::WithinGroup
                | Feature::ExplainAnalyze
                | Feature::ColumnIfNotExists
                | Feature::AddColumnIfNotExists
                | Feature::DropColumnIfExists
                | Feature::AddKeyColumn
                | Feature::AddKeyConstraint
                | Feature::AlterDropIndex
                | Feature::MultipleAlterations
                | Feature::AlterColumnDefault
                | Feature::RenameConstraint
                | Feature::SetSchema
                | Feature::DropConstraintModifier
                | Feature::AutoIncrementAnyColumn
                | Feature::Identity
                | Feature::NullsNotDistinct
                | Feature::DeferrableKey
                | Feature::OnCommit
                | Feature::IndexMethod
                | Feature::IndexNullsOrder
                | Feature::DropIndexOnTable
                | Feature::DropIndexCascade
                | Feature::DropCascade
                | Feature::DropTemporaryTable
                | Feature::ViewOrReplace
                | Feature::UpsertFromUnfilteredSelect
            )
        }
        fn supports_explain_format(&self, _format: ExplainFormat, _analyze: bool) -> bool { false }
        fn wraps_default_expressions(&self) -> bool { true }
        fn left_identifier_wrapper(&self) -> &'static str { "\"" }
        fn right_identifier_wrapper(&self) -> &'static str { "\"" }
        fn parameter_placeholder(&self) -> String { "?".into() }
        fn auto_increment(&self) -> &'static str { "AUTOINCREMENT" }
        fn default_insert_value(&self) -> &'static str { "NULL" }
        fn left_explain_options_wrapper(&self) -> &'static str { "" }
        fn right_explain_options_wrapper(&self) -> &'static str { "" }
        fn set_operand_open(&self) -> &'static str { "SELECT * FROM (" }
        fn intersect_groups(&self, _operations: &[SetOperationNode]) -> Vec<usize> { Vec::new() }
    }

    impl SqlCompiler for MysqlDialect using DefaultSqlCompiler {
        fn supports(&self, feature: Feature) -> bool {
            !matches!(
                feature,
                Feature::Returning
                | Feature::OnConflict
                | Feature::OnConstraint
                | Feature::OrReplace
                | Feature::DistinctOn
                | Feature::Apply
                | Feature::FullJoin
                | Feature::KeyLock
                | Feature::Merge
                | Feature::ILike
                | Feature::ViewMaterialized
                | Feature::CteMaterialized
                | Feature::CreateType
                | Feature::GroupsFrame
                | Feature::Fetch
                | Feature::OffsetWithoutLimit
                | Feature::UpdateFrom
                | Feature::DeleteUsingWithoutTarget
                | Feature::MultiTableMutationLimit
                | Feature::CteMutation
                | Feature::InsertWith
                | Feature::DefaultValues
                | Feature::AggregateOrderBy
                | Feature::AggregateFilter
                | Feature::WithinGroup
                | Feature::DistinctFrom
                | Feature::NullsOrder
                | Feature::LimitInSubquery
                | Feature::JsonOperatorChain
                | Feature::ColumnIfNotExists
                | Feature::AddColumnIfNotExists
                | Feature::DropColumnIfExists
                | Feature::RenameConstraint
                | Feature::SetSchema
                | Feature::DropConstraintModifier
                | Feature::AlterColumnType
                | Feature::Identity
                | Feature::NullsNotDistinct
                | Feature::DeferrableKey
                | Feature::DeferrableForeignKey
                | Feature::OnCommit
                | Feature::IndexIfNotExists
                | Feature::PartialIndex
                | Feature::IndexNullsOrder
                | Feature::DropIndexWithoutTable
                | Feature::DropIndexIfExists
                | Feature::DropIndexCascade
                | Feature::DropSchemaCascade
                | Feature::ViewIfNotExists
                | Feature::TemporaryView
            )
        }
        fn supports_data_type(&self, data_type: &ColumnDataType) -> bool {
            use ColumnDataType::*;
            !matches!(data_type, Varchar | VarBinary | BigSerial | Bytea | DateTime2 | DateTime2N(_) | TimeTz | TimeTzN(_)
                | TimestampTz | TimestampTzN(_) | Uuid | Jsonb | Int4Range | Int4MultiRange | Int8Range | Int8MultiRange
                | NumRange | NumMultiRange | TsRange | TsMultiRange | TsTzRange | TsTzMultiRange | DateRange | DateMultiRange)
        }
        fn supports_cast_type(&self, data_type: &ColumnDataType) -> bool {
            use ColumnDataType::*;
            matches!(data_type, Char | CharN(_) | Binary | BinaryN(_) | Date | DateTime | DateTimeN(_) | Decimal | DecimalN(..)
                | DoublePrecision | Real | Float4 | Float8 | Json | Time | TimeN(_) | Custom(_))
        }
        fn supports_explain_format(&self, format: ExplainFormat, analyze: bool) -> bool {
            match format {
                ExplainFormat::Tree => true,
                ExplainFormat::Json | ExplainFormat::Traditional => !analyze,
                _ => false,
            }
        }
        fn wraps_default_expressions(&self) -> bool { true }
        fn left_identifier_wrapper(&self) -> &'static str { "`" }
        fn right_identifier_wrapper(&self) -> &'static str { "`" }
        fn parameter_placeholder(&self) -> String { "?".into() }
        fn left_explain_options_wrapper(&self) -> &'static str { "" }
        fn right_explain_options_wrapper(&self) -> &'static str { "" }
        fn explain_option_assignment(&self) -> &'static str { "=" }
        fn explain_options_delimiter(&self) -> &'static str { " " }
        fn sanitize_string_literal(&self, value: &str) -> String { value.replace('\\', "\\\\").replace('\'', "''") }
    }

    impl SqlCompiler for PostgresDialect using DefaultSqlCompiler {
        fn supports(&self, feature: Feature) -> bool {
            !matches!(
                feature,
                Feature::OnDuplicateKey
                | Feature::OrIgnore
                | Feature::OrReplace
                | Feature::Replace
                | Feature::Apply
                | Feature::ModifyColumn
                | Feature::InlineIndex
                | Feature::MutationLimit
                | Feature::MultiTableDelete
                | Feature::LockedDistinct
                | Feature::ColumnIfNotExists
                | Feature::AlterDropIndex
                | Feature::CombinedRenameColumn
                | Feature::AutoIncrement
                | Feature::Unsigned
                | Feature::VirtualColumn
                | Feature::DropIndexOnTable
                | Feature::DropTemporaryTable
                | Feature::ViewIfNotExists
            )
        }
        fn supports_data_type(&self, data_type: &ColumnDataType) -> bool {
            use ColumnDataType::*;
            !matches!(data_type, Binary | BinaryN(_) | Blob | DateTime | DateTimeN(_) | DateTime2 | DateTime2N(_) | VarBinary | VarBinaryN(_))
        }
        fn supports_explain_format(&self, format: ExplainFormat, _analyze: bool) -> bool {
            !matches!(format, ExplainFormat::Traditional | ExplainFormat::Tree)
        }
        fn bytes_literal(&self, bytes: &[u8]) -> String { format!("'\\x{}'", hex(bytes)) }
    }

    // -------------------- Dialect Overrides --------------------

    impl OperationNodeVisitor for SqliteDialect using DefaultCompiler {
        fn visit_default_insert_value(&mut self, _node: &DefaultInsertValueNode) -> VisitControl {
            self.append("NULL");
            VisitControl::SkipChildren
        }

        fn visit_or_action(&mut self, node: &OrActionNode) -> VisitControl {
            self.append("OR ");
            self.append(&node.action.to_ascii_uppercase());
            VisitControl::SkipChildren
        }
    }
    impl OperationNodeVisitor for MysqlDialect using DefaultCompiler {
        fn visit_create_index(&mut self, node: &CreateIndexNode) -> VisitControl {
            self.check_create_index(node);
            self.append("CREATE ");
            if node.unique == Some(true) { self.append("UNIQUE "); }
            self.append("INDEX ");
            if node.if_not_exists == Some(true) { self.append("IF NOT EXISTS "); }
            self.emit(&node.name);
            if let Some(using) = &node.using { self.append(" USING "); self.emit(using); }
            if let Some(table) = &node.table { self.append(" ON "); self.emit(table); }
            if let Some(columns) = &node.columns { self.append(" ("); self.inline_depth += 1;
                for (index, column) in columns.iter().enumerate() {
                    if index > 0 { self.append(", "); }
                    let mut column = column.clone();
                    if let OperationNode::OrderByItemNode(item) = &mut column {
                        if !matches!(*item.order_by, OperationNode::ReferenceNode(_) | OperationNode::ColumnNode(_) | OperationNode::ParensNode(_) | OperationNode::RawNode(_)) {
                            item.order_by = Box::new(ParensNode { node: item.order_by.clone() }.into());
                        }
                    } else if matches!(column, OperationNode::FunctionNode(_) | OperationNode::BinaryOperationNode(_)) {
                        column = ParensNode { node: Box::new(column) }.into();
                    }
                    self.emit_op(&column);
                }
                self.inline_depth -= 1; self.append(")"); }
            if node.nulls_not_distinct == Some(true) { self.append(" NULLS NOT DISTINCT"); }
            if let Some(where_clause) = &node.where_clause { self.append(" "); self.inline_depth += 1; self.emit(where_clause); self.inline_depth -= 1; }
            VisitControl::SkipChildren
        }
    }
    impl OperationNodeVisitor for PostgresDialect using DefaultCompiler {}
}
