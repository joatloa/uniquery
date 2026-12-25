pub mod builder;
pub mod compiler;
pub mod node;

pub use builder::{
    Aliased, AlterColumn, AlterTable, AlterType, Column, Constraint, CreateIndex, CreateSchema,
    CreateTable, CreateType, CreateView, Delete, DropConstraint, DropIndex, DropSchema, DropTable,
    DropType, DropView, Expr, Insert, Join, Matched, Merge, NotMatched, Reference,
    RefreshMaterializedView, Select, SortKey, Star, Update, agg, all, any, avg, case, case_of,
    cast, coalesce, col, count, count_all, default_value, dense_rank, exists, function, json_agg,
    lit, max, min, neg, not_exists, null, rank, row_number, sql, sum, table, to_json, tuple, val,
    window,
};

/// Compiles the README examples as part of `cargo test`.
#[cfg(doctest)]
#[doc = include_str!("../README.md")]
pub struct ReadmeDoctests;
