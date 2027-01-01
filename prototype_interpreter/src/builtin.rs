use crate::ast::Mutability::{self, *};
use crate::error::EvalError;
use crate::eval::{Value, ValueEnv};
use crate::resolve::BindingId;
use crate::store::Store;
use crate::typing::{BindingInfo, Type, TypeEnv};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Builtin {
    Not,
    IsZero,
}

pub const BUILTINS: &[Builtin] = &[Builtin::Not, Builtin::IsZero];

impl Builtin {
    pub fn name(&self) -> &'static str {
        match self {
            Self::Not => "not",
            Self::IsZero => "is_zero",
        }
    }

    pub fn ty(&self) -> Type {
        match self {
            Self::Not => Type::Fn(Box::new(Type::Boolean), Box::new(Type::Boolean)),

            Self::IsZero => Type::Fn(Box::new(Type::Int), Box::new(Type::Boolean)),
        }
    }
}

impl Builtin {
    pub fn apply(&self, argument: Value) -> Result<Value, EvalError> {
        match (self, argument) {
            (Self::Not, Value::Boolean(b)) => Ok(Value::Boolean(!b)),

            (Self::IsZero, Value::Int(i)) => Ok(Value::Boolean(i == 0)),

            _ => Err(EvalError::InvalidOperandTypes),
        }
    }
    pub fn initial_type_env() -> TypeEnv {
        BUILTINS
            .iter()
            .map(|b| {
                (
                    BindingId::Builtin(*b),
                    BindingInfo {
                        mutability: Immutable,
                        t: b.ty(),
                    },
                )
            })
            .collect()
    }

    pub fn initial_value_env(store: &mut Store) -> ValueEnv {
        BUILTINS
            .iter()
            .map(|b| (BindingId::Builtin(*b), store.allocate(Value::Builtin(*b))))
            .collect()
    }
}
