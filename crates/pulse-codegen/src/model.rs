use crate::{expression::Expression, module::Type};
use serde::Deserialize;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum EntryTarget {
    Setup,
    Loop,
    Event,
    Function,
}

#[derive(Clone, Debug)]
pub enum Statement {
    Evaluate(Expression),
    Capture {
        output: String,
        expression: Expression,
    },
    CaptureRoutine {
        expression: Expression,
        result_type: String,
        fields: Vec<(String, String)>,
    },
    SetVariable {
        data_type: Type,
        expression: Expression,
    },
}
impl Statement {
    pub fn expression(&self) -> &Expression {
        match self {
            Self::Evaluate(expression)
            | Self::Capture { expression, .. }
            | Self::CaptureRoutine { expression, .. }
            | Self::SetVariable { expression, .. } => expression,
        }
    }
}
#[derive(Clone, Debug)]
pub enum LoweredNode {
    Boundary,
    Emit {
        call: Expression,
    },
    Return {
        values: Vec<Expression>,
    },
    Entry {
        target: EntryTarget,
        next: String,
    },
    Expression {
        output: String,
        expression: Expression,
    },
    RoutineCall {
        symbol: String,
        arguments: Vec<Expression>,
        fields: Vec<(String, String)>,
    },
    Statement {
        entry: String,
        next: String,
        body: Vec<Statement>,
        setup: Vec<Statement>,
    },
    Branch {
        entry: String,
        condition: Expression,
        when_true: String,
        when_false: String,
    },
}
impl LoweredNode {
    pub fn execution_outputs(&self) -> Vec<&str> {
        match self {
            Self::Entry { next, .. } | Self::Statement { next, .. } => vec![next],
            Self::Branch {
                when_true,
                when_false,
                ..
            } => vec![when_true, when_false],
            Self::Boundary
            | Self::Emit { .. }
            | Self::Return { .. }
            | Self::Expression { .. }
            | Self::RoutineCall { .. } => Vec::new(),
        }
    }
    pub fn expressions(&self) -> Vec<&Expression> {
        match self {
            Self::Boundary | Self::Entry { .. } => Vec::new(),
            Self::Expression { expression, .. }
            | Self::Branch {
                condition: expression,
                ..
            } => vec![expression],
            Self::Emit { call } => vec![call],
            Self::Return { values } => values.iter().collect(),
            Self::RoutineCall { arguments, .. } => arguments.iter().collect(),
            Self::Statement { body, setup, .. } => body
                .iter()
                .chain(setup)
                .map(Statement::expression)
                .collect(),
        }
    }
}
