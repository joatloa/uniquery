//! Join types referenced by join nodes.

/// Mirrors Kysely's `JoinType` union.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum JoinType {
    InnerJoin,
    LeftJoin,
    RightJoin,
    FullJoin,
    CrossJoin,
    LateralInnerJoin,
    LateralLeftJoin,
    LateralCrossJoin,
    Using,
    OuterApply,
    CrossApply,
}
