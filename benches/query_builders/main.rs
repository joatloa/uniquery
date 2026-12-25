//! Uniquery against SeaQuery, one realistic statement per root, on PostgreSQL.
//!
//! Each pair is measured twice: building the statement, and building it and
//! compiling it to SQL. Before measuring, the two outputs are compared, so a
//! pair that stops doing the same work fails instead of reporting a number.
//! `cargo bench -- --test` runs that comparison without timing anything.

mod queries;
mod schema;
mod support;

use criterion::{criterion_group, criterion_main};

criterion_group!(benches, queries::benches, schema::benches);
criterion_main!(benches);
