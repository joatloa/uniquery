//! Expression operation nodes.
//!
//! Each concrete node and each source union lives in its own file.

mod aggregate_function_node;
mod and_node;
mod binary_operation_node;
mod case_node;
mod cast_node;
mod collate_node;
mod function_node;
mod operator;
mod operator_node;
mod or_node;
mod over_node;
mod parens_node;
mod partition_by_item_node;
mod partition_by_node;
mod tuple_node;
mod unary_operation_node;
mod when_node;

// Node-specific traversal implementations.
pub use self::{
    aggregate_function_node::AggregateFunctionNode,
    and_node::AndNode,
    binary_operation_node::BinaryOperationNode,
    case_node::CaseNode,
    cast_node::CastNode,
    collate_node::CollateNode,
    function_node::FunctionNode,
    operator::Operator,
    operator_node::OperatorNode,
    or_node::OrNode,
    over_node::{FrameBound, FrameUnits, OverNode, WindowFrame},
    parens_node::ParensNode,
    partition_by_item_node::PartitionByItemNode,
    partition_by_node::PartitionByNode,
    tuple_node::TupleNode,
    unary_operation_node::UnaryOperationNode,
    when_node::WhenNode,
};
pub(crate) use self::{
    aggregate_function_node::walk_aggregate_function, and_node::walk_and,
    binary_operation_node::walk_binary_operation, case_node::walk_case, cast_node::walk_cast,
    collate_node::walk_collate, function_node::walk_function, operator_node::walk_operator,
    or_node::walk_or, over_node::walk_over, parens_node::walk_parens,
    partition_by_item_node::walk_partition_by_item, partition_by_node::walk_partition_by,
    tuple_node::walk_tuple, unary_operation_node::walk_unary_operation, when_node::walk_when,
};
