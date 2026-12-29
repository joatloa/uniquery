//! Column data types referenced by data-type nodes.

// -------------------- Column Data Types --------------------

/// Mirrors Kysely's `ColumnDataType` union.
///
/// TypeScript models the parameterized forms as template literal types such as
/// ``varchar(${number})``. Rust represents each of the 44 simple forms as a
/// unit variant and each of the 12 parameterized forms as a dedicated variant
/// carrying `u32` parameters. Kysely's template literal type accepts any
/// TypeScript `number`; this crate intentionally restricts lengths, precisions,
/// and scales to non-negative integers.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum ColumnDataType {
    Varchar,
    Char,
    Text,
    Integer,
    Int2,
    Int4,
    Int8,
    SmallInt,
    BigInt,
    Boolean,
    Real,
    DoublePrecision,
    Float4,
    Float8,
    Decimal,
    Numeric,
    Binary,
    Bytea,
    Date,
    DateTime,
    Time,
    TimeTz,
    Timestamp,
    TimestampTz,
    Serial,
    BigSerial,
    Uuid,
    Json,
    Jsonb,
    DateTime2,
    Blob,
    VarBinary,
    Int4Range,
    Int4MultiRange,
    Int8Range,
    Int8MultiRange,
    NumRange,
    NumMultiRange,
    TsRange,
    TsMultiRange,
    TsTzRange,
    TsTzMultiRange,
    DateRange,
    DateMultiRange,
    VarcharN(u32),
    CharN(u32),
    DecimalN(u32, u32),
    NumericN(u32, u32),
    BinaryN(u32),
    DateTimeN(u32),
    DateTime2N(u32),
    TimeN(u32),
    TimeTzN(u32),
    TimestampN(u32),
    TimestampTzN(u32),
    VarBinaryN(u32),
    /// A type by name, e.g. `citext`, `geometry(Point, 4326)` or `text[]`.
    /// Only letters, digits, spaces and `_ . , ( ) [ ]` compile.
    Custom(String),
}
