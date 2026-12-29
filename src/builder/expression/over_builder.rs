use crate::{
    builder::convert::{IntoExprs, IntoSortKeys},
    node::*,
};

// -------------------- Over Builder --------------------

#[derive(Debug, Clone, PartialEq)]
pub struct OverBuilder {
    over_node: OverNode,
}

impl OverBuilder {
    // ----- Construction

    /// Creates a builder from the supplied node or required input.
    ///
    /// # Example
    /// ```rust,ignore
    /// let builder = OverBuilder::new(/* required input */);
    /// ```
    pub fn new(over_node: OverNode) -> Self {
        Self { over_node }
    }

    // ----- Ordering and Grouping

    /// Appends ORDER BY expressions to the window. Repeated calls append.
    pub fn order_by(mut self, items: impl IntoSortKeys) -> Self {
        self.over_node
            .order_by
            .get_or_insert_with(|| OrderByNode { items: Vec::new() })
            .items
            .extend(items.into_sort_keys().into_iter().map(|key| key.0));
        self
    }
    /// Appends PARTITION BY expressions to the window. Repeated calls append.
    pub fn partition_by(mut self, items: impl IntoExprs) -> Self {
        self.over_node
            .partition_by
            .get_or_insert_with(|| PartitionByNode { items: Vec::new() })
            .items
            .extend(
                items
                    .into_exprs()
                    .into_iter()
                    .map(|expression| PartitionByItemNode {
                        partition_by: SimpleReferenceExpressionNode::Expression(Box::new(
                            expression.into(),
                        )),
                    }),
            );
        self
    }

    // ----- Frames

    fn frame(mut self, units: FrameUnits, start: FrameBound, end: FrameBound) -> Self {
        self.over_node.frame = Some(WindowFrame { units, start, end });
        self
    }

    /// `ROWS BETWEEN start AND end`.
    ///
    /// ```
    /// use uniquery::builder::*;
    /// use uniquery::node::FrameBound::{CurrentRow, Preceding};
    /// let running = sum("amount").over(window().order_by("id").rows(Preceding(2), CurrentRow));
    /// # let _ = running;
    /// ```
    pub fn rows(self, start: FrameBound, end: FrameBound) -> Self {
        self.frame(FrameUnits::Rows, start, end)
    }

    /// `RANGE BETWEEN start AND end`.
    pub fn range(self, start: FrameBound, end: FrameBound) -> Self {
        self.frame(FrameUnits::Range, start, end)
    }

    /// `GROUPS BETWEEN start AND end` (SQLite, PostgreSQL).
    pub fn groups(self, start: FrameBound, end: FrameBound) -> Self {
        self.frame(FrameUnits::Groups, start, end)
    }

    // ----- Build

    /// Consumes the builder and returns its operation node.
    ///
    /// # Example
    /// ```rust,ignore
    /// let node = builder.build();
    /// ```
    pub fn build(self) -> OverNode {
        self.over_node
    }
}

// -------------------- Trait Implementations --------------------

impl Default for OverBuilder {
    fn default() -> Self {
        Self {
            over_node: OverNode {
                order_by: None,
                partition_by: None,
                frame: None,
            },
        }
    }
}

impl From<OverBuilder> for OverNode {
    fn from(builder: OverBuilder) -> Self {
        builder.build()
    }
}
