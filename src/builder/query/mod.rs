//! `SELECT`, `INSERT`, `UPDATE`, `DELETE` and `MERGE`.

#[macro_use]
mod shared;
mod cte;
mod delete;
mod insert;
mod join;
mod merge;
mod select;
mod update;

pub use cte::{Cte, IntoCteName};
pub use delete::Delete;
pub use insert::{ConflictUpdate, Insert, InsertConflict, default_value};
pub use join::Join;
pub use merge::{Matched, Merge, MergeUpdate, MergeWhen, NotMatched};
pub use select::Select;
pub use update::Update;
