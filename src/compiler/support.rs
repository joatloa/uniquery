//! Finds clauses that a built-in dialect does not have.

use super::{CompileError, DialectKind};
use crate::node::{
    visitor::{OperationNodeVisitor, OperationNodeWalk, VisitControl},
    *,
};

// -------------------- Entry Point --------------------

/// Fails on the first clause below `root` that `dialect` does not have.
pub(super) fn check(
    dialect: DialectKind,
    root: &impl OperationNodeWalk,
) -> Result<(), CompileError> {
    let mut checker = Checker {
        dialect,
        unsupported: None,
    };
    let _ = root.walk(&mut checker);

    match checker.unsupported {
        None => Ok(()),
        Some(clause) => {
            let dialect = match dialect {
                DialectKind::Postgres => "PostgreSQL",
                DialectKind::Mysql => "MySQL",
                DialectKind::Sqlite => "SQLite",
            };
            Err(CompileError(format!(
                "{clause} is not supported by {dialect}"
            )))
        }
    }
}

// -------------------- Checker --------------------

struct Checker {
    dialect: DialectKind,
    unsupported: Option<&'static str>,
}

impl Checker {
    /// Continues only if the dialect is one of `supported`.
    fn only(&mut self, supported: &[DialectKind], clause: &'static str) -> VisitControl {
        if supported.contains(&self.dialect) {
            VisitControl::Continue
        } else {
            self.unsupported = Some(clause);
            VisitControl::Break
        }
    }
}

const POSTGRES: DialectKind = DialectKind::Postgres;
const MYSQL: DialectKind = DialectKind::Mysql;
const SQLITE: DialectKind = DialectKind::Sqlite;

// -------------------- Visitor --------------------

impl OperationNodeVisitor for Checker {
    // ----- Queries

    fn visit_select_query(&mut self, node: &SelectQueryNode) -> VisitControl {
        if node.distinct_on.as_ref().is_some_and(|on| !on.is_empty()) {
            return self.only(&[POSTGRES], "DISTINCT ON");
        }
        VisitControl::Continue
    }

    fn visit_insert_query(&mut self, node: &InsertQueryNode) -> VisitControl {
        if node.replace == Some(true) {
            return self.only(&[MYSQL, SQLITE], "REPLACE");
        }
        VisitControl::Continue
    }

    fn visit_merge_query(&mut self, _node: &MergeQueryNode) -> VisitControl {
        self.only(&[POSTGRES], "MERGE")
    }

    // ----- Clauses

    fn visit_returning(&mut self, _node: &ReturningNode) -> VisitControl {
        self.only(&[POSTGRES, SQLITE], "RETURNING")
    }

    fn visit_on_conflict(&mut self, _node: &OnConflictNode) -> VisitControl {
        self.only(&[POSTGRES, SQLITE], "ON CONFLICT")
    }

    fn visit_on_duplicate_key(&mut self, _node: &OnDuplicateKeyNode) -> VisitControl {
        self.only(&[MYSQL], "ON DUPLICATE KEY")
    }

    fn visit_join(&mut self, node: &JoinNode) -> VisitControl {
        match node.join_type {
            JoinType::FullJoin => self.only(&[POSTGRES, SQLITE], "FULL JOIN"),
            JoinType::LateralInnerJoin | JoinType::LateralLeftJoin | JoinType::LateralCrossJoin => {
                self.only(&[POSTGRES, MYSQL], "LATERAL")
            }
            JoinType::OuterApply | JoinType::CrossApply => self.only(&[], "APPLY"),
            _ => VisitControl::Continue,
        }
    }

    fn visit_select_modifier(&mut self, node: &SelectModifierNode) -> VisitControl {
        match node.modifier {
            Some(SelectModifier::ForKeyShare | SelectModifier::ForNoKeyUpdate) => {
                self.only(&[POSTGRES], "FOR KEY SHARE or FOR NO KEY UPDATE")
            }
            Some(
                SelectModifier::ForUpdate
                | SelectModifier::ForShare
                | SelectModifier::NoWait
                | SelectModifier::SkipLocked,
            ) => self.only(&[POSTGRES, MYSQL], "row locking"),
            _ => VisitControl::Continue,
        }
    }

    fn visit_fetch(&mut self, _node: &FetchNode) -> VisitControl {
        self.only(&[POSTGRES], "FETCH")
    }

    fn visit_top(&mut self, _node: &TopNode) -> VisitControl {
        self.only(&[], "TOP")
    }

    fn visit_output(&mut self, _node: &OutputNode) -> VisitControl {
        self.only(&[], "OUTPUT")
    }

    // ----- Schema Statements

    fn visit_create_schema(&mut self, _node: &CreateSchemaNode) -> VisitControl {
        self.only(&[POSTGRES, MYSQL], "CREATE SCHEMA")
    }

    fn visit_drop_schema(&mut self, _node: &DropSchemaNode) -> VisitControl {
        self.only(&[POSTGRES, MYSQL], "DROP SCHEMA")
    }

    fn visit_create_type(&mut self, _node: &CreateTypeNode) -> VisitControl {
        self.only(&[POSTGRES], "CREATE TYPE")
    }

    fn visit_alter_type(&mut self, _node: &AlterTypeNode) -> VisitControl {
        self.only(&[POSTGRES], "ALTER TYPE")
    }

    fn visit_drop_type(&mut self, _node: &DropTypeNode) -> VisitControl {
        self.only(&[POSTGRES], "DROP TYPE")
    }

    fn visit_create_view(&mut self, node: &CreateViewNode) -> VisitControl {
        if node.materialized == Some(true) {
            return self.only(&[POSTGRES], "CREATE MATERIALIZED VIEW");
        }
        VisitControl::Continue
    }

    fn visit_drop_view(&mut self, node: &DropViewNode) -> VisitControl {
        if node.materialized == Some(true) {
            return self.only(&[POSTGRES], "DROP MATERIALIZED VIEW");
        }
        VisitControl::Continue
    }

    fn visit_refresh_materialized_view(
        &mut self,
        _node: &RefreshMaterializedViewNode,
    ) -> VisitControl {
        self.only(&[POSTGRES], "REFRESH MATERIALIZED VIEW")
    }
}
