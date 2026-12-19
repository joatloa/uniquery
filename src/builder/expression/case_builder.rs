use crate::node::*;

#[derive(Debug, Clone, PartialEq)]
pub struct CaseBuilder {
    node: CaseNode,
}

impl CaseBuilder {
    pub fn new(node: CaseNode) -> Self {
        Self { node }
    }

    pub fn when(mut self, condition: impl Into<OperationNode>) -> CaseThenBuilder {
        self.node.when.get_or_insert_with(Vec::new).push(WhenNode {
            condition: Box::new(condition.into()),
            result: None,
        });

        CaseThenBuilder { node: self.node }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct CaseThenBuilder {
    node: CaseNode,
}

impl CaseThenBuilder {
    pub fn then(mut self, result: impl Into<OperationNode>) -> CaseWhenBuilder {
        if let Some(when) = self.node.when.as_mut().and_then(|items| items.last_mut()) {
            when.result = Some(Box::new(result.into()));
        }

        CaseWhenBuilder { node: self.node }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct CaseWhenBuilder {
    node: CaseNode,
}

impl CaseWhenBuilder {
    pub fn when(mut self, condition: impl Into<OperationNode>) -> CaseThenBuilder {
        self.node.when.get_or_insert_with(Vec::new).push(WhenNode {
            condition: Box::new(condition.into()),
            result: None,
        });

        CaseThenBuilder { node: self.node }
    }

    pub fn else_(mut self, result: impl Into<OperationNode>) -> CaseEndBuilder {
        self.node.else_result = Some(Box::new(result.into()));
        CaseEndBuilder { node: self.node }
    }

    pub fn end(mut self) -> OperationNode {
        self.node.is_statement = Some(false);
        self.node.into()
    }

    pub fn end_case(mut self) -> OperationNode {
        self.node.is_statement = Some(true);
        self.node.into()
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct CaseEndBuilder {
    node: CaseNode,
}

impl CaseEndBuilder {
    pub fn end(mut self) -> OperationNode {
        self.node.is_statement = Some(false);
        self.node.into()
    }

    pub fn end_case(mut self) -> OperationNode {
        self.node.is_statement = Some(true);
        self.node.into()
    }
}
