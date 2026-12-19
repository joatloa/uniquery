use super::aggregate_function_builder::AggregateFunctionBuilder;
use crate::node::*;

#[derive(Debug, Clone, Copy, Default)]
pub struct FunctionModule;

impl FunctionModule {
    pub fn function<I, A>(name: impl Into<String>, args: I) -> OperationNode
    where
        I: IntoIterator<Item = A>,
        A: Into<OperationNode>,
    {
        FunctionNode {
            func: name.into(),
            arguments: args.into_iter().map(Into::into).collect(),
        }
        .into()
    }

    pub fn agg<I, A>(name: impl Into<String>, args: I) -> AggregateFunctionBuilder
    where
        I: IntoIterator<Item = A>,
        A: Into<OperationNode>,
    {
        AggregateFunctionBuilder::new(AggregateFunctionNode {
            func: name.into(),
            aggregated: args.into_iter().map(Into::into).collect(),
            distinct: None,
            order_by: None,
            within_group: None,
            filter: None,
            over: None,
        })
    }

    pub fn avg(expr: impl Into<OperationNode>) -> AggregateFunctionBuilder {
        Self::agg("avg", vec![expr.into()])
    }

    pub fn coalesce<I, A>(args: I) -> OperationNode
    where
        I: IntoIterator<Item = A>,
        A: Into<OperationNode>,
    {
        Self::function("coalesce", args)
    }

    pub fn count(expr: impl Into<OperationNode>) -> AggregateFunctionBuilder {
        Self::agg("count", vec![expr.into()])
    }

    pub fn count_all(all_expression: impl Into<OperationNode>) -> AggregateFunctionBuilder {
        Self::agg("count", vec![all_expression.into()])
    }

    pub fn max(expr: impl Into<OperationNode>) -> AggregateFunctionBuilder {
        Self::agg("max", vec![expr.into()])
    }

    pub fn min(expr: impl Into<OperationNode>) -> AggregateFunctionBuilder {
        Self::agg("min", vec![expr.into()])
    }

    pub fn sum(expr: impl Into<OperationNode>) -> AggregateFunctionBuilder {
        Self::agg("sum", vec![expr.into()])
    }

    pub fn any(expr: impl Into<OperationNode>) -> OperationNode {
        Self::function("any", vec![expr.into()])
    }

    pub fn json_agg(expr: impl Into<OperationNode>) -> AggregateFunctionBuilder {
        Self::agg("json_agg", vec![expr.into()])
    }

    pub fn to_json(expr: impl Into<OperationNode>) -> OperationNode {
        Self::function("to_json", vec![expr.into()])
    }
}
