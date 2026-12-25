use crate::{
    builder::expr::{Expr, table},
    node::*,
};

// -------------------- CTE Bodies --------------------

/// The body of a common table expression. Every statement builder converts into
/// one, so `with(name, query)` takes the builder directly.
#[derive(Debug, Clone, PartialEq)]
pub struct Cte {
    pub(crate) query: OperationNode,
    pub(crate) materialized: Option<bool>,
}

impl Cte {
    pub(crate) fn new(query: OperationNode) -> Self {
        Self {
            query,
            materialized: None,
        }
    }

    /// Adds the `MATERIALIZED` or `NOT MATERIALIZED` hint.
    pub(crate) fn with_materialized(mut self, materialized: bool) -> Self {
        self.materialized = Some(materialized);
        self
    }
}

/// Raw SQL or any other expression as a CTE body.
impl From<Expr> for Cte {
    fn from(expr: Expr) -> Self {
        Self::new(expr.into())
    }
}

// -------------------- CTE Names --------------------

/// A CTE name: `"recent"`, or `("recent", ["id", "total"])` to name its columns.
pub trait IntoCteName {
    /// Converts into a node.
    fn into_cte_name(self) -> CommonTableExpressionNameNode;
}

impl IntoCteName for &str {
    fn into_cte_name(self) -> CommonTableExpressionNameNode {
        CommonTableExpressionNameNode {
            table: table(self),
            columns: None,
        }
    }
}

impl IntoCteName for String {
    fn into_cte_name(self) -> CommonTableExpressionNameNode {
        self.as_str().into_cte_name()
    }
}

impl<S: IntoCteName, C: AsRef<str>, const N: usize> IntoCteName for (S, [C; N]) {
    fn into_cte_name(self) -> CommonTableExpressionNameNode {
        let mut name = self.0.into_cte_name();
        name.columns = Some(
            self.1
                .into_iter()
                .map(|column| ColumnNode {
                    column: IdentifierNode {
                        name: column.as_ref().to_owned(),
                    },
                })
                .collect(),
        );
        name
    }
}

// -------------------- Helpers --------------------

pub(crate) fn push_cte(with: &mut Option<WithNode>, name: impl IntoCteName, cte: Cte) {
    let expression = match cte.query {
        node @ OperationNode::ParensNode(_) => node,
        node => ParensNode {
            node: Box::new(node),
        }
        .into(),
    };
    with.get_or_insert_with(empty_with)
        .expressions
        .push(CommonTableExpressionNode {
            name: name.into_cte_name(),
            materialized: cte.materialized,
            expression: Box::new(expression),
        });
}

pub(crate) fn empty_with() -> WithNode {
    WithNode {
        expressions: Vec::new(),
        recursive: None,
    }
}
