use crate::node::{
    OnModifyForeignAction, OperationNode, SetOperationNode, SetOperator, SqlValue,
    values_mut::ValuesMut,
    visitor::{OperationNodeVisitor, OperationNodeWalk, VisitControl},
};

use super::error::{BindError, CompileError};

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

// -------------------- Helpers --------------------

pub(super) fn foreign_action(action: OnModifyForeignAction) -> &'static str {
    match action {
        OnModifyForeignAction::Cascade => "CASCADE",
        OnModifyForeignAction::NoAction => "NO ACTION",
        OnModifyForeignAction::Restrict => "RESTRICT",
        OnModifyForeignAction::SetDefault => "SET DEFAULT",
        OnModifyForeignAction::SetNull => "SET NULL",
    }
}

pub(super) fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|byte| format!("{byte:02x}")).collect()
}

/// Moves the bound values out of `root` into `parameters`.
///
/// `addresses` identifies the value of each parameter. It stays valid because
/// the tree was not moved or changed since it was recorded.
pub(super) fn move_values(
    root: &mut OperationNode,
    addresses: &[usize],
    parameters: &mut [SqlValue],
) -> Result<(), CompileError> {
    if addresses.is_empty() {
        return Ok(());
    }

    let mut moved = vec![false; addresses.len()];
    // Values are mostly rendered in field order, so the next one usually follows
    // the last one found.
    let mut next = 0;
    root.values_mut(&mut |value| {
        let address = std::ptr::from_ref(value).addr();
        let found = (next..addresses.len())
            .chain(0..next)
            .find(|&index| addresses[index] == address);
        if let Some(index) = found {
            parameters[index] = std::mem::replace(value, SqlValue::Null);
            moved[index] = true;
            next = index + 1;
        }
    });

    // A value that was rendered more than once has been moved only once.
    for index in 0..addresses.len() {
        if !moved[index] {
            let original = (0..addresses.len())
                .find(|&other| moved[other] && addresses[other] == addresses[index])
                .ok_or_else(|| CompileError("a bound value was lost".into()))?;
            parameters[index] = parameters[original].clone();
        }
    }
    Ok(())
}

// -------------------- Compiler API --------------------

/// Compiles operation nodes using a dialect-specific state implementation.
pub trait SqlCompiler {
    /// State and visitor type used by the default compile operations.
    type State: Default + Dialect + OperationNodeVisitor;

    /// Fails if the tree has a clause that the database does not have.
    ///
    /// The default accepts everything, which suits a dialect of your own until
    /// you know what to reject.
    fn check(_root: &impl OperationNodeWalk) -> Result<(), CompileError> {
        Ok(())
    }

    /// Compiles a tree.
    ///
    /// # Errors
    ///
    /// Fails if the dialect does not have one of the clauses, and names it.
    /// Also fails if the tree is malformed or cannot be represented.
    fn compile_query(root: &impl OperationNodeWalk) -> Result<CompiledQuery, CompileError> {
        Self::check(root)?;
        Self::compile_query_unchecked(root)
    }

    /// Like [`compile_query`](Self::compile_query), but leaves it to the database
    /// to reject clauses that it does not have.
    ///
    /// Use it for databases that have more than the dialect, such as MariaDB,
    /// which has `RETURNING`.
    fn compile_query_unchecked(
        root: &impl OperationNodeWalk,
    ) -> Result<CompiledQuery, CompileError> {
        let mut compiler = Self::State::default();
        let control = root.walk(&mut compiler);

        if control == VisitControl::Break && compiler.error_mut().is_none() {
            compiler.set_error("SQL compilation stopped unexpectedly");
        }

        if let Some(error) = compiler.error_mut().take() {
            return Err(CompileError(error));
        }

        Ok(CompiledQuery {
            sql: std::mem::take(compiler.sql_mut()),
            parameters: std::mem::take(compiler.parameters_mut()),
        })
    }

    /// Like [`compile_query`](Self::compile_query), for a tree that is not
    /// needed afterwards.
    ///
    /// The built-in dialects move the bound values out of the tree. The default
    /// implementation clones them.
    fn compile_query_owned(root: OperationNode) -> Result<CompiledQuery, CompileError> {
        Self::compile_query(&root)
    }

    /// Compiles the AST once into reusable SQL with positional parameter slots.
    ///
    /// The values present in the AST determine the SQL's parameter layout and
    /// count, but are not retained by the returned template. Supply execution-
    /// specific values with [`CompiledQueryTemplate::bind`].
    fn compile_query_template(
        root: &impl OperationNodeWalk,
    ) -> Result<CompiledQueryTemplate, CompileError> {
        let compiled = Self::compile_query(root)?;

        Ok(CompiledQueryTemplate {
            sql: compiled.sql,
            parameter_count: compiled.parameters.len(),
        })
    }
}

pub trait Dialect {
    // ----- Dialect state
    fn sql(&self) -> &str;
    fn sql_mut(&mut self) -> &mut String;
    fn parameters(&self) -> &[SqlValue];
    fn parameters_mut(&mut self) -> &mut Vec<SqlValue>;
    fn error_mut(&mut self) -> &mut Option<String>;
    /// Above zero inside DDL, where bind parameters are not allowed.
    fn inline_depth_mut(&mut self) -> &mut usize;

    // ----- Dialect configuration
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
    /// Writes the placeholder of the parameter that was bound last.
    ///
    /// The default writes [`parameter_placeholder`](Self::parameter_placeholder).
    /// Override it as well to avoid allocating a string per parameter.
    fn append_placeholder(&mut self) {
        let placeholder = self.parameter_placeholder();
        self.append(&placeholder);
    }
    /// Writes `identifier`, escaped but without its quotes.
    ///
    /// The default writes [`sanitize_identifier`](Self::sanitize_identifier).
    fn append_identifier(&mut self, identifier: &str) {
        let sanitized = self.sanitize_identifier(identifier);
        self.append(&sanitized);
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
            if Some(character) == left || Some(character) == right {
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
            SqlValue::UInt(v) => v.to_string(),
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
        T: OperationNodeWalk;
    fn emit_list<T>(&mut self, nodes: &[T])
    where
        T: OperationNodeWalk;
    fn emit_list_with<T>(&mut self, nodes: &[T], separator: &str)
    where
        T: OperationNodeWalk;
}
