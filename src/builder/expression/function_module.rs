use super::aggregate_function_builder::AggregateFunctionBuilder;
use crate::node::*;

#[derive(Debug, Clone, Copy, Default)]
pub struct FunctionModule;

impl FunctionModule {
    // ---------- Function Constructors

    /// Creates a function-call expression.
    ///
    /// # Example
    /// ```rust,ignore
    /// let expression = FunctionModule::function(/* arguments */);
    /// ```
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
    /// Creates an aggregate-function expression.
    ///
    /// # Example
    /// ```rust,ignore
    /// let expression = FunctionModule::agg(/* arguments */);
    /// ```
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
    /// Creates an AVG aggregate expression.
    ///
    /// # Example
    /// ```rust,ignore
    /// let expression = FunctionModule::avg(/* arguments */);
    /// ```
    pub fn avg(expr: impl Into<OperationNode>) -> AggregateFunctionBuilder {
        Self::agg("avg", vec![expr.into()])
    }
    /// Creates a COALESCE expression.
    ///
    /// # Example
    /// ```rust,ignore
    /// let expression = FunctionModule::coalesce(/* arguments */);
    /// ```
    pub fn coalesce<I, A>(args: I) -> OperationNode
    where
        I: IntoIterator<Item = A>,
        A: Into<OperationNode>,
    {
        Self::function("coalesce", args)
    }
    /// Creates a COUNT expression.
    ///
    /// # Example
    /// ```rust,ignore
    /// let expression = FunctionModule::count(/* arguments */);
    /// ```
    pub fn count(expr: impl Into<OperationNode>) -> AggregateFunctionBuilder {
        Self::agg("count", vec![expr.into()])
    }
    /// Creates a COUNT(*) expression.
    ///
    /// # Example
    /// ```rust,ignore
    /// let count = FunctionModule::count_all();
    /// ```
    pub fn count_all(all_expression: impl Into<OperationNode>) -> AggregateFunctionBuilder {
        Self::agg("count", vec![all_expression.into()])
    }
    /// Creates a MAX aggregate expression.
    ///
    /// # Example
    /// ```rust,ignore
    /// let expression = FunctionModule::max(/* arguments */);
    /// ```
    pub fn max(expr: impl Into<OperationNode>) -> AggregateFunctionBuilder {
        Self::agg("max", vec![expr.into()])
    }
    /// Creates a MIN aggregate expression.
    ///
    /// # Example
    /// ```rust,ignore
    /// let expression = FunctionModule::min(/* arguments */);
    /// ```
    pub fn min(expr: impl Into<OperationNode>) -> AggregateFunctionBuilder {
        Self::agg("min", vec![expr.into()])
    }
    /// Creates a SUM aggregate expression.
    ///
    /// # Example
    /// ```rust,ignore
    /// let expression = FunctionModule::sum(/* arguments */);
    /// ```
    pub fn sum(expr: impl Into<OperationNode>) -> AggregateFunctionBuilder {
        Self::agg("sum", vec![expr.into()])
    }
    /// Creates an ANY expression.
    ///
    /// # Example
    /// ```rust,ignore
    /// let expression = FunctionModule::any(/* arguments */);
    /// ```
    pub fn any(expr: impl Into<OperationNode>) -> OperationNode {
        Self::function("any", vec![expr.into()])
    }
    /// Creates a JSON aggregation expression.
    ///
    /// # Example
    /// ```rust,ignore
    /// let expression = FunctionModule::json_agg(/* arguments */);
    /// ```
    pub fn json_agg(expr: impl Into<OperationNode>) -> AggregateFunctionBuilder {
        Self::agg("json_agg", vec![expr.into()])
    }
    /// Creates a TO_JSON expression.
    ///
    /// # Example
    /// ```rust,ignore
    /// let expression = FunctionModule::to_json(/* arguments */);
    /// ```
    pub fn to_json(expr: impl Into<OperationNode>) -> OperationNode {
        Self::function("to_json", vec![expr.into()])
    }
}
