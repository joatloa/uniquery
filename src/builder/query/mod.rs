//! `SELECT`, `INSERT`, `UPDATE`, `DELETE` and `MERGE`.

#[macro_use]
mod shared;
mod cte;
mod delete;
mod insert;
mod merge;
mod select;
mod update;

pub use cte::{Cte, IntoCteName};
pub use delete::Delete;
pub use insert::{ConflictUpdate, Insert, InsertConflict};
pub use merge::{Merge, MergeUpdate, MergeWhen};
pub use select::Select;
pub use update::Update;
