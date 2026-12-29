//! Operators referenced by operator nodes.

// -------------------- Operator --------------------

/// The complete Kysely 0.29.10 `Operator` union.
///
/// This includes comparison, arithmetic, concatenation, JSON access, unary,
/// and `between` operators. Parser/builder-only pseudo-operators such as
/// `->$` and `->>$` are intentionally not part of the source `Operator` type.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Operator {
    /// `=`
    Eq,
    /// `==`
    DoubleEq,
    /// `!=`
    NotEq,
    /// `<>`
    NotEqAngle,
    /// `>`
    Gt,
    /// `>=`
    Gte,
    /// `<`
    Lt,
    /// `<=`
    Lte,
    /// `in`
    In,
    /// `not in`
    NotIn,
    /// `is`
    Is,
    /// `is not`
    IsNot,
    /// `like`
    Like,
    /// `not like`
    NotLike,
    /// `match`
    Match,
    /// `ilike`
    ILike,
    /// `not ilike`
    NotILike,
    /// `@>`
    Contains,
    /// `<@`
    ContainedBy,
    /// `^@`
    StartsWith,
    /// `&&`
    Overlaps,
    /// `?`
    HasKey,
    /// `?&`
    HasAllKeys,
    /// `?|`
    HasAnyKey,
    /// `!<`
    NotLt,
    /// `!>`
    NotGt,
    /// `<=>`
    NullSafeEq,
    /// `!~`
    NotRegex,
    /// `~`
    Regex,
    /// `~*`
    RegexInsensitive,
    /// `!~*`
    NotRegexInsensitive,
    /// `@@`
    TsMatch,
    /// `@@@`
    TsMatchPath,
    /// `!!`
    Prefix,
    /// `<->`
    Distance,
    /// `regexp`
    Regexp,
    /// `is distinct from`
    IsDistinctFrom,
    /// `is not distinct from`
    IsNotDistinctFrom,
    /// `+`
    Add,
    /// `-`
    Sub,
    /// `*`
    Mul,
    /// `/`
    Div,
    /// `%`
    Mod,
    /// `^`
    Pow,
    /// `&`
    BitAnd,
    /// `|`
    BitOr,
    /// `#`
    BitXor,
    /// `<<`
    Shl,
    /// `>>`
    Shr,
    /// `||`
    Concat,
    /// `->`
    JsonGet,
    /// `->>`
    JsonGetText,
    /// `not`
    Not,
    /// `exists`
    Exists,
    /// `not exists`
    NotExists,
    /// `between`
    Between,
    /// `between symmetric`
    BetweenSymmetric,
}

impl Operator {
    /// Returns the TypeScript operator spelling represented by this variant.
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Eq => "=",
            Self::DoubleEq => "==",
            Self::NotEq => "!=",
            Self::NotEqAngle => "<>",
            Self::Gt => ">",
            Self::Gte => ">=",
            Self::Lt => "<",
            Self::Lte => "<=",
            Self::In => "in",
            Self::NotIn => "not in",
            Self::Is => "is",
            Self::IsNot => "is not",
            Self::Like => "like",
            Self::NotLike => "not like",
            Self::Match => "match",
            Self::ILike => "ilike",
            Self::NotILike => "not ilike",
            Self::Contains => "@>",
            Self::ContainedBy => "<@",
            Self::StartsWith => "^@",
            Self::Overlaps => "&&",
            Self::HasKey => "?",
            Self::HasAllKeys => "?&",
            Self::HasAnyKey => "?|",
            Self::NotLt => "!<",
            Self::NotGt => "!>",
            Self::NullSafeEq => "<=>",
            Self::NotRegex => "!~",
            Self::Regex => "~",
            Self::RegexInsensitive => "~*",
            Self::NotRegexInsensitive => "!~*",
            Self::TsMatch => "@@",
            Self::TsMatchPath => "@@@",
            Self::Prefix => "!!",
            Self::Distance => "<->",
            Self::Regexp => "regexp",
            Self::IsDistinctFrom => "is distinct from",
            Self::IsNotDistinctFrom => "is not distinct from",
            Self::Add => "+",
            Self::Sub => "-",
            Self::Mul => "*",
            Self::Div => "/",
            Self::Mod => "%",
            Self::Pow => "^",
            Self::BitAnd => "&",
            Self::BitOr => "|",
            Self::BitXor => "#",
            Self::Shl => "<<",
            Self::Shr => ">>",
            Self::Concat => "||",
            Self::JsonGet => "->",
            Self::JsonGetText => "->>",
            Self::Not => "not",
            Self::Exists => "exists",
            Self::NotExists => "not exists",
            Self::Between => "between",
            Self::BetweenSymmetric => "between symmetric",
        }
    }
}
