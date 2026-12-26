use std::{error, fmt};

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

/// A statement could not be compiled safely or faithfully.
///
/// This covers safety checks such as empty identifiers, invalid custom data
/// type names, non-finite inline floats and unsafe raw `EXPLAIN` options, as
/// well as compiler limitations and node kinds the compiler cannot represent.
/// Unsupported SQL features and invalid statement shapes are emitted for the
/// database to validate instead.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CompileError(pub String);
impl fmt::Display for CompileError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}
impl error::Error for CompileError {}
