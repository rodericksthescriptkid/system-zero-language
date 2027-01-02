use crate::ExprKind::Boolean;
use crate::ast::{BinaryOp, ExprKind, TypeCheckedExpr};
use crate::builtin::Builtin;
use crate::error::{EvalError, InterpreterError};
use crate::resolve::{BindingId, ResolvedName};
use crate::store::Store;
use crate::store::{self, Location};
use crate::typing::{self, Type};
use std::{collections::HashMap, ops::Index};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Value {
    Unit,
    Int(i64),
    Boolean(bool),
    Type(Type),
    Closure(Box<Closure>),
    Builtin(Builtin),
    List(Vec<Value>),
    Pair(Box<Value>, Box<Value>),
}

pub type ValueEnv = HashMap<BindingId, Location>;

pub struct Evaluator {
    store: Store,
    globals: ValueEnv,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Closure {
    param: ResolvedName,
    body: TypeCheckedExpr,
    env: ValueEnv,
}

impl Evaluator {
    pub fn new() -> Self {
        let mut store = Store::new();
        let evaluator = Evaluator {
            globals: Builtin::initial_value_env(&mut store),
            store: store,
        };
        evaluator
    }
    pub fn eval(&mut self, expr: &TypeCheckedExpr) -> Result<Value, EvalError> {
        self.eval_env(expr, &self.globals.clone())
    }

    fn eval_env(&mut self, expr: &TypeCheckedExpr, env: &ValueEnv) -> Result<Value, EvalError> {
        // ...
        use crate::ast::ExprKind::*;
        match &expr.kind {
            Unit => Ok(Value::Unit),
            Seq(first, second) => {
                self.eval_env(first, env)?;
                self.eval_env(second, env)
            }
            Int(i) => Ok(Value::Int(*i)),
            Boolean(b) => Ok(Value::Boolean(*b)),

            List(elements) => {
                let values = elements
                    .iter()
                    .map(|element| self.eval_env(element, env))
                    .collect::<Result<Vec<_>, _>>()?;

                Ok(Value::List(values))
            }

            EmptyList(_) => Ok(Value::List(vec![])),
            Pair(a, b) => {
                let values: (Value, Value) = (self.eval_env(a, env)?, self.eval_env(b, env)?);

                Ok(Value::Pair(Box::new(values.0), Box::new(values.1)))
            }

            Binary { op, lhs, rhs } => {
                let lv = self.eval_env(lhs, env)?;
                let rv = self.eval_env(rhs, env)?;

                op.apply(lv, rv)

                /*
                let lv = self.eval_env(lhs, env)?;
                let rv = self.eval_env(rhs, env)?;
                match (lv, rv) {
                    // (Value::Int(li), Value::Int(ri)) => Ok(Value::Int(li + ri)),
                    (Value::Unit, _) | (_, Value::Unit) => Err(EvalError::InvalidOperandTypes),
                    (Value::Int(li), Value::Int(ri)) => match kind {
                        Add(_, _) => {
                            if let Some(sum) = li.checked_add(ri) {
                                Ok(Value::Int(sum))
                            } else {
                                Err(EvalError::Overflow)
                            }
                        }
                        Subtract(_, _) => {
                            if let Some(sum) = li.checked_sub(ri) {
                                Ok(Value::Int(sum))
                            } else {
                                Err(EvalError::Overflow)
                            }
                        }
                        _ => unreachable!(),
                    },
                    (Value::Boolean(lb), Value::Boolean(rb)) => Ok(Value::Boolean(lb || rb)),
                    (Value::Boolean(_), Value::Int(_)) | (Value::Int(_), Value::Boolean(_)) => {
                        Err(EvalError::InvalidOperandTypes)
                    }

                    (Value::List(_), Value::List(_)) => todo!(),
                    (Value::List(_), _) | (_, Value::List(_)) => {
                        Err(EvalError::InvalidOperandTypes)
                    }
                    (Value::Pair(_, _), _) | (_, Value::Pair(_, _)) => {
                        Err(EvalError::InvalidOperandTypes)
                    }

                    (Value::Type(_), _) | (_, Value::Type(_)) => unimplemented!(),

                    (Value::Closure(_), _) | (_, Value::Closure(_)) => unimplemented!(),

                    (Value::Builtin(_), _) | (_, Value::Builtin(_)) => todo!(),
                }
                */
            }
            /*
            Equals(lhs, rhs) => {
                let lv = self.eval_env(lhs, env)?;
                let rv = self.eval_env(rhs, env)?;
                match (lv, rv) {
                    (Value::Unit, Value::Unit) => Ok(Value::Boolean(true)),
                    (Value::Int(li), Value::Int(ri)) => Ok(Value::Boolean(li == ri)),
                    (Value::Boolean(b1), Value::Boolean(b2)) => Ok(Value::Boolean(b1 == b2)),
                    (Value::List(l1), Value::List(l2)) => Err(EvalError::Unimplemented),
                    (Value::Pair(a1, b1), Value::Pair(a2, b2)) => Err(EvalError::Unimplemented),
                    (Value::Type(t1), Value::Type(t2)) => Ok(Value::Boolean(t1 == t2)),
                    _ => Err(EvalError::InvalidOperandTypes),
                }
            }
            */
            Cond(pred, then, orelse) => {
                //predicate在eval前应已完成类型检查,
                //then与orelse同理
                match self.eval_env(pred, env)? {
                    Value::Boolean(true) => self.eval_env(then, env),
                    Value::Boolean(false) => self.eval_env(orelse, env),
                    _ => Err(EvalError::InvalidCondition),
                }
            }
            While { pred, body } => loop {
                match self.eval_env(pred, env)? {
                    Value::Boolean(true) => {
                        self.eval_env(body, env)?;
                    }

                    Value::Boolean(false) => {
                        break Ok(Value::Unit);
                    }

                    _ => {
                        break Err(EvalError::InvalidCondition);
                    }
                }
            },
            First(e) => {
                //We'll make it lazy some time later
                match self.eval_env(e, env)? {
                    Value::List(values) => values.into_iter().next().ok_or(EvalError::IndexError),
                    Value::Pair(first, _) => Ok(*first),
                    _ => Err(EvalError::InvalidOperandTypes),
                }
            }
            Last(e) => {
                //We'll make it lazy some time later
                match self.eval_env(e, env)? {
                    Value::List(values) => {
                        values.into_iter().next_back().ok_or(EvalError::IndexError)
                    }
                    Value::Pair(_, last) => Ok(*last),
                    _ => Err(EvalError::InvalidOperandTypes),
                }
            }
            Length(l) => match self.eval_env(l, env)? {
                Value::List(v) => v
                    .len()
                    .try_into()
                    .map(Value::Int)
                    .map_err(|_| EvalError::Overflow),
                Value::Pair(_, _) => Ok(Value::Int(2)),
                _ => Err(EvalError::InvalidOperandTypes),
            },
            Cons(head, tail) => {
                let head_eval = self.eval_env(head, env)?;
                let tail_eval = self.eval_env(tail, env)?;
                match tail_eval {
                    Value::List(mut v) => {
                        v.insert(0, head_eval);
                        Ok(Value::List(v))
                    }
                    _ => Err(EvalError::InvalidOperandTypes),
                }
            }

            Tail(list) => {
                let list_eval = self.eval_env(list, env)?;
                match list_eval {
                    Value::List(mut values) => {
                        if values.is_empty() {
                            Err(EvalError::IndexError)
                        } else {
                            Ok(Value::List(values.split_off(1)))
                        }
                    }
                    //Value::Pair(_, last) => Ok(*last),
                    _ => Err(EvalError::InvalidOperandTypes),
                }
            }
            IsEmpty(list) => {
                let list_eval = self.eval_env(list, env)?;
                match list_eval {
                    Value::List(values) => Ok(Value::Boolean(values.is_empty())),
                    _ => Err(EvalError::InvalidOperandTypes),
                }
            }

            TypeOf(e) => Ok(Value::Type(e.t.clone())),
            TypeLiteral(t) => Ok(Value::Type(t.clone())),
            Var(ResolvedName { name: _, bind: id }) => {
                let location: Location = env.get(id).copied().ok_or(EvalError::InvalidLocation)?;
                Ok(self.store.read(location).clone())
            }
            Let {
                name,
                mutability,
                init,
                body,
            } => {
                let init_value = self.eval_env(init, env)?;
                let location = self.store.allocate(init_value);
                let mut extended_env = env.clone();
                extended_env.insert(name.bind, location);
                self.eval_env(body, &extended_env)
            }
            LetRec {
                name,
                mutability: _,
                declared_type: _,
                init,
                body,
            } => {
                let init_value = self.eval_env(init, env)?;
                if let Value::Closure(mut c) = init_value {
                    let location = self.store.allocate(Value::Unit);
                    c.env.insert(name.bind, location);
                    self.store.write(location, Value::Closure(c));
                    let mut extended_env = env.clone();
                    extended_env.insert(name.bind, location);
                    self.eval_env(body, &extended_env)
                } else {
                    Err(EvalError::NotAFunction)
                }
            }
            Assign { target, value } => {
                let evaled_value = self.eval_env(value, env)?;
                let location = env
                    .get(&target.bind)
                    .copied()
                    .ok_or(EvalError::InvalidLocation)?;
                self.store.write(location, evaled_value);
                Ok(Value::Unit)
            }

            Lambda {
                param,
                param_type: _,
                body,
            } => {
                let mut free_vars = body.free_variables();
                free_vars.remove(&param);
                let captured_env: ValueEnv = free_vars
                    .into_iter()
                    .filter_map(|id| env.get(&id.bind).copied().map(|loc| (id.bind, loc)))
                    .collect();

                Ok(Value::Closure(Box::new(Closure {
                    param: param.clone(),
                    body: body.as_ref().clone(),
                    env: captured_env,
                })))
            }
            Apply(func, arg) => {
                let function = self.eval_env(func, env)?;
                let argument = self.eval_env(arg, env)?;

                match function {
                    Value::Closure(closure) => {
                        let mut call_env = closure.env;
                        let argument_location = self.store.allocate(argument);
                        call_env.insert(closure.param.bind, argument_location);
                        self.eval_env(&closure.body, &call_env)
                    }
                    Value::Builtin(builtin) => builtin.apply(argument),
                    _ => Err(EvalError::NotAFunction),
                }
            }
        }
    }
}

impl BinaryOp {
    pub fn apply(self, lhs: Value, rhs: Value) -> Result<Value, EvalError> {
        use BinaryOp::*;
        use Value::{Boolean, Int, Unit};
        use typing::Type::Fn;
        match (self, lhs, rhs) {
            (Add, Unit, Unit) => Ok(Unit),
            (Subtract, Unit, Unit) => Ok(Unit),
            (Equal, Unit, Unit) => Ok(Boolean(true)),

            (Equal, Value::Type(t), Value::Type(u)) => Ok(Boolean(match (t, u) {
                // We're gonna solve some questions in recursive types, this will lay foundation for
                // generics and reflection
                // Probably a recursive equal function
                (Fn(param_a, res_a), Fn(param_b, res_b)) => {
                    (param_a == param_b) && (res_a == res_b)
                }
                (typing::Type::List(a), typing::Type::List(b)) => a == b,
                (typing::Type::Pair(a1, a2), typing::Type::Pair(b1, b2)) => {
                    (a1 == b1) && (a2 == b2)
                }
                (
                    a @ (typing::Type::Int
                    | typing::Type::Boolean
                    | typing::Type::Unit
                    | typing::Type::MetaType),
                    b @ (typing::Type::Int
                    | typing::Type::Boolean
                    | typing::Type::Unit
                    | typing::Type::MetaType),
                ) => a == b,
                _ => false,
            })),

            (Add, Int(a), Int(b)) => a
                .checked_add(b)
                .map(|i| Value::Int(i))
                .ok_or(EvalError::Overflow),
            (Subtract, Int(a), Int(b)) => a
                .checked_sub(b)
                .map(|i| Value::Int(i))
                .ok_or(EvalError::Overflow),
            (Equal, Int(a), Int(b)) => Ok(Value::Boolean(a == b)),

            (Add, Boolean(a), Boolean(b)) => Ok(Boolean(a || b)),
            (Equal, Boolean(a), Boolean(b)) => Ok(Value::Boolean(a == b)),

            _ => Err(EvalError::InvalidOperandTypes),
        }
    }
}

impl TypeCheckedExpr {
    pub fn run(&self) -> Result<Value, InterpreterError> {
        let mut evaluator = Evaluator::new();
        Ok(evaluator.eval(self)?)
    }
}
