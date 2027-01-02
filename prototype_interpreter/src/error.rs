use crate::{ast::BinaryOp, typing::Type};
use std::fmt;

// pub struct TypeError {}
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TypeError {
    UnboundVariable {
        name: String,
    },

    AssignToImmutable {
        name: String,
    },

    TypeMismatch {
        expected: Type,
        found: Type,
    },

    InvalidOperandTypes {
        left: Type,
        right: Type,
    },

    UnsupportedOperandType {
        expected: Type,
        found: Type,
    },

    UnsupportedBinaryOps {
        op: BinaryOp,
        left: Type,
        right: Type,
    },

    NotAFunction {
        found: Type,
    },

    BranchTypeMismatch {
        then_type: Type,
        else_type: Type,
    },

    CannotInferElementType,

    ExpectedList {
        found: Type,
    },

    ExpectedListOrPair {
        found: Type,
    },

    InvalidRecursiveBinding,

    ResolveError(ResolveError),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ResolveError {
    UnboundVariable { name: String },
    NoScopesToResolve,
}

#[derive(Debug)]
pub enum EvalError {
    InvalidOperandTypes,
    InvalidCondition,
    Incomputable,
    Overflow,
    Unimplemented,
    MetaTypeError,
    NotAFunction,
    IndexError,
    InvalidLocation,
}

#[derive(Debug)]
pub enum ParseError {
    LexerError,
    UnexpectedEof,
    UnexpectedToken,
    ParserError,
}

#[derive(Debug)]
pub enum InterpreterError {
    Resolve(ResolveError),
    Type(TypeError),
    Eval(EvalError),
    Parse(ParseError),
}

impl From<TypeError> for InterpreterError {
    fn from(err: TypeError) -> Self {
        Self::Type(err)
    }
}

impl From<EvalError> for InterpreterError {
    fn from(err: EvalError) -> Self {
        Self::Eval(err)
    }
}

impl From<ParseError> for InterpreterError {
    fn from(err: ParseError) -> Self {
        Self::Parse(err)
    }
}

impl From<ResolveError> for InterpreterError {
    fn from(err: ResolveError) -> Self {
        Self::Resolve(err)
    }
}

impl fmt::Display for TypeError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::UnboundVariable { name } => write!(f, "unbound variable: {name}"),
            Self::AssignToImmutable { name } => {
                write!(f, "cannot assign to immutable variable: {name}")
            }
            Self::TypeMismatch { expected, found } => {
                write!(f, "type mismatch: expected {expected:?}, found {found:?}")
            }
            Self::InvalidOperandTypes { left, right } => {
                write!(f, "invalid operand types: {left:?} and {right:?}")
            }
            Self::NotAFunction { found } => write!(f, "expected a function, found {found:?}"),
            Self::BranchTypeMismatch {
                then_type,
                else_type,
            } => write!(
                f,
                "branch type mismatch: then branch is {then_type:?}, else branch is {else_type:?}"
            ),
            Self::CannotInferElementType => write!(f, "cannot infer element type of empty list"),
            Self::ExpectedList { found } => write!(f, "expected List, found {found:?}"),
            Self::ExpectedListOrPair { found } => {
                write!(f, "expected List or Pair, found {found:?}")
            }
            Self::InvalidRecursiveBinding => {
                write!(f, "recursive binding initializer must be a lambda")
            }
            Self::ResolveError(err) => write!(f, "{err}"),

            _ => Ok(()),
        }
    }
}

impl std::error::Error for TypeError {}

impl fmt::Display for ResolveError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::UnboundVariable { name } => write!(f, "unbound variable: {name}"),
            Self::NoScopesToResolve => write!(f, "no scopes available to resolve"),
        }
    }
}

impl std::error::Error for ResolveError {}

impl fmt::Display for EvalError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{self:?}")
    }
}

impl std::error::Error for EvalError {}

impl fmt::Display for ParseError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{self:?}")
    }
}

impl std::error::Error for ParseError {}

impl fmt::Display for InterpreterError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Resolve(err) => write!(f, "resolve error: {err}"),
            Self::Type(err) => write!(f, "type error: {err}"),
            Self::Eval(err) => write!(f, "eval error: {err}"),
            Self::Parse(err) => write!(f, "parse error: {err}"),
        }
    }
}

impl std::error::Error for InterpreterError {}
