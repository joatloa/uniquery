use super::aggregate_function_builder::AggregateFunctionBuilder;
use crate::node::{AggregateFunctionNode, FunctionNode, OperationNode};

#[derive(Debug, Clone, Copy, Default)]
pub struct FunctionModule;

impl FunctionModule {
    pub fn function(name: impl Into<String>, args: Vec<OperationNode>) -> OperationNode {
        FunctionNode {
            func: name.into(),
            arguments: args,
        }
        .into()
    }

    pub fn agg(name: impl Into<String>, args: Vec<OperationNode>) -> AggregateFunctionBuilder {
        AggregateFunctionBuilder::new(AggregateFunctionNode {
            func: name.into(),
            aggregated: args,
            distinct: None,
            order_by: None,
            within_group: None,
            filter: None,
            over: None,
        })
    }

    pub fn avg(expr: OperationNode) -> AggregateFunctionBuilder {
        Self::agg("avg", vec![expr])
    }

    pub fn coalesce(args: Vec<OperationNode>) -> OperationNode {
        Self::function("coalesce", args)
    }

    pub fn count(expr: OperationNode) -> AggregateFunctionBuilder {
        Self::agg("count", vec![expr])
    }

    pub fn count_all(all_expression: OperationNode) -> AggregateFunctionBuilder {
        Self::agg("count", vec![all_expression])
    }

    pub fn max(expr: OperationNode) -> AggregateFunctionBuilder {
        Self::agg("max", vec![expr])
    }

    pub fn min(expr: OperationNode) -> AggregateFunctionBuilder {
        Self::agg("min", vec![expr])
    }

    pub fn sum(expr: OperationNode) -> AggregateFunctionBuilder {
        Self::agg("sum", vec![expr])
    }

    pub fn any(expr: OperationNode) -> OperationNode {
        Self::function("any", vec![expr])
    }

    pub fn json_agg(expr: OperationNode) -> AggregateFunctionBuilder {
        Self::agg("json_agg", vec![expr])
    }

    pub fn to_json(expr: OperationNode) -> OperationNode {
        Self::function("to_json", vec![expr])
    }
}
