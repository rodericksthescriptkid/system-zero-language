use crate::ast::{
    BinaryOp, Expr, ExprKind,
    Mutability::{self, *},
    ResolvedBindingExpr, TypeCheckedExpr,
};
use crate::builtin::{BUILTINS, Builtin};
use crate::error::TypeError;
use crate::resolve::{BindingId, ResolvedName};
use std::collections::{HashMap, HashSet};

pub type TypeEnv = HashMap<BindingId, BindingInfo>;

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum Type {
    Unit,
    MetaType,
    Int,
    Boolean,
    Fn(Box<Type>, Box<Type>),
    List(Box<Type>),
    Pair(Box<Type>, Box<Type>),
}

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct BindingInfo {
    pub t: Type,
    pub mutability: Mutability,
}

impl Type {
    /* #[warn(dead_code)]
    fn is_well_formed_type(&self) -> bool {
        match self {
            Type::MetaType => true,

            Type::Int => true,
            Type::Boolean => true,

            Type::List(x) => x.is_well_formed_type(),
            //Type::Pair(a, b) => {
            //    Self::is_well_formed_type(a.as_ref()) && Self::is_well_formed_type(b.as_ref())
            //}
            Type::Fn(param, result) => {
                Self::is_well_formed_type(param.as_ref())
                    && Self::is_well_formed_type(result.as_ref())
            }
        }
    } */
}

impl TypeCheckedExpr {
    fn check(expr: &ResolvedBindingExpr, env: &TypeEnv) -> Result<Self, TypeError> {
        match &expr.kind {
            ExprKind::Unit => Ok(Self {
                kind: ExprKind::Unit,
                t: Type::Unit,
            }),
            ExprKind::Seq(first, second) => {
                let first_checked = Self::check(first, env)?;
                let second_checked = Self::check(second, env)?;

                let t = second_checked.t.clone();

                Ok(Self {
                    kind: ExprKind::Seq(Box::new(first_checked), Box::new(second_checked)),
                    t,
                })
            }
            ExprKind::Int(i) => Ok(Self {
                kind: ExprKind::Int(*i),
                t: Type::Int,
            }),

            ExprKind::Boolean(b) => Ok(Self {
                kind: ExprKind::Boolean(*b),
                t: Type::Boolean,
            }),

            ExprKind::List(elements) => {
                let checked_elements: Vec<_> = elements
                    .iter()
                    .map(|element| Self::check(element, env))
                    .collect::<Result<_, _>>()?;

                let element_type = checked_elements
                    .first()
                    .ok_or(TypeError::CannotInferElementType)?
                    .t
                    .clone();
                if let Some(element) = checked_elements
                    .iter()
                    .find(|element| element.t != element_type)
                {
                    return Err(TypeError::TypeMismatch {
                        expected: element_type,
                        found: element.t.clone(),
                    });
                }

                Ok(Self {
                    kind: ExprKind::List(checked_elements),
                    t: Type::List(Box::new(element_type)),
                })
            }
            /* ExprKind::List(v) => {
                let init = Self::check(&v[0], env)?;
                let v_map = v
                    .iter()
                    .map(|e| -> Result<Self, TypeError> { Ok(Self::check(e, env)?) });
                let v_result: Vec<Result<Self, TypeError>> = v_map.collect();
                let mut v_checked: VecDeque<Self> = VecDeque::new();
                for e in v_result {
                    match e {
                        Err(TypeError {}) => {
                            return e;
                        }
                        Ok(expr) => {
                            if &expr.t == &init.t {
                                v_checked.push_front(expr);
                            } else {
                                return Err(TypeError {});
                            }
                        }
                    }
                }
                Ok(Self {
                    kind: ExprKind::List(v_checked.into()),
                    t: init.t,
                })
            } */
            ExprKind::EmptyList(t) => Ok(Self {
                kind: ExprKind::List(vec![]),
                t: Type::List(Box::new(t.clone())),
            }),
            ExprKind::Pair(a, b) => {
                let a_checked = Self::check(a.as_ref(), env)?;
                let b_checked = Self::check(b.as_ref(), env)?;
                let t: (Type, Type) = (a_checked.t.clone(), b_checked.t.clone());

                Ok(Self {
                    kind: ExprKind::Pair(Box::new(a_checked), Box::new(b_checked)),
                    t: Type::Pair(Box::new(t.0), Box::new(t.1)),
                })
            }

            ExprKind::Binary { op, lhs, rhs } => {
                let left = Self::check(lhs.as_ref(), env)?;
                let right = Self::check(rhs.as_ref(), env)?;
                Ok(Self {
                    kind: ExprKind::Binary {
                        op: *op,
                        lhs: Box::new(left.clone()),
                        rhs: Box::new(right.clone()),
                    },
                    t: op.result_type(&left.t, &right.t)?,
                })
            }

            /*
            ExprKind::Add(lhs, rhs) => {
                let left = Self::check(lhs.as_ref(), env)?;
                let right = Self::check(rhs.as_ref(), env)?;

                let t = match (&left.t, &right.t) {
                    (Type::Int, Type::Int) => Type::Int,
                    (Type::Boolean, Type::Boolean) => Type::Boolean,
                    (t1, t2) => {
                        return Err(TypeError::InvalidOperandTypes {
                            left: t1.clone(),
                            right: t2.clone(),
                        });
                    }
                };

                Ok(Self {
                    kind: ExprKind::Add(Box::new(left), Box::new(right)),
                    t,
                })
            }

            ExprKind::Equals(lhs, rhs) => {
                let left = Self::check(lhs.as_ref(), env)?;
                let right = Self::check(rhs.as_ref(), env)?;
                match (&left.t, &right.t) {
                    (Type::Unit, Type::Unit)
                    | (Type::Int, Type::Int)
                    | (Type::Boolean, Type::Boolean) => Ok(Self {
                        kind: ExprKind::Equals(Box::new(left), Box::new(right)),
                        t: Type::Boolean,
                    }),
                    (
                        t1 @ (Type::Unit | Type::Int | Type::Boolean),
                        t2 @ (Type::Unit | Type::Int | Type::Boolean),
                    ) => Err(TypeError::TypeMismatch {
                        expected: t1.clone(),
                        found: t2.clone(),
                    }),
                    (t1, _) => Err(TypeError::UnsupportedOperandType {
                        expected: Type::Int,
                        found: t1.clone(),
                    }),
                }
            }
            */
            ExprKind::Cond(pred, then, orelse) => {
                let predchild = Self::check(pred.as_ref(), env)?;
                if &predchild.t != &Type::Boolean {
                    Err(TypeError::TypeMismatch {
                        expected: Type::Boolean,
                        found: predchild.t.clone(),
                    })?
                }
                let thenchild = Self::check(then.as_ref(), env)?;
                let elsechild = Self::check(orelse.as_ref(), env)?;
                let t = match (&thenchild.t, &elsechild.t) {
                    (t1, t2) if t1 == t2 => t1,
                    (t3, t4) if t3 != t4 => Err(TypeError::BranchTypeMismatch {
                        then_type: t3.clone(),
                        else_type: t4.clone(),
                    })?,
                    (_, _) => unreachable!(),
                }
                .clone();
                Ok(Self {
                    kind: ExprKind::Cond(
                        Box::new(predchild),
                        Box::new(thenchild),
                        Box::new(elsechild),
                    ),
                    t: t,
                })
            }

            ExprKind::While { pred, body } => {
                let checked_pred = Self::check(pred, env)?;
                if checked_pred.t != Type::Boolean {
                    return Err(TypeError::TypeMismatch {
                        expected: Type::Boolean,
                        found: checked_pred.t,
                    });
                }

                let checked_body = Self::check(body, env)?;

                if checked_body.t != Type::Unit {
                    return Err(TypeError::TypeMismatch {
                        expected: Type::Unit,
                        found: checked_body.t,
                    });
                }
                Ok(Self {
                    kind: ExprKind::While {
                        pred: Box::new(checked_pred),
                        body: Box::new(checked_body),
                    },
                    t: Type::Unit,
                })
            }

            ExprKind::First(l) => {
                let checked = Self::check(l, env)?;

                let t = match &checked.t {
                    Type::List(elem_type) => elem_type.as_ref().clone(),
                    Type::Pair(a_type, _) => a_type.as_ref().clone(),
                    actual_type => Err(TypeError::ExpectedListOrPair {
                        found: actual_type.clone(),
                    })?,
                };

                Ok(Self {
                    kind: ExprKind::First(Box::new(checked)),
                    t,
                })
            }
            ExprKind::Last(l) => {
                let checked = Self::check(l, env)?;

                let t = match &checked.t {
                    Type::List(elem_type) => elem_type.as_ref().clone(),
                    Type::Pair(_, b_type) => b_type.as_ref().clone(),
                    actual_type => Err(TypeError::ExpectedListOrPair {
                        found: actual_type.clone(),
                    })?,
                };

                Ok(Self {
                    kind: ExprKind::Last(Box::new(checked)),
                    t,
                })
            }
            ExprKind::Length(l) => {
                let e = Self::check(l, env)?;
                if let TypeCheckedExpr {
                    kind: _,
                    t: Type::List(_) | Type::Pair(_, _),
                } = e
                {
                    Ok(Self {
                        kind: ExprKind::Length(Box::new(e)),
                        t: Type::Int,
                    })
                } else {
                    Err(TypeError::ExpectedListOrPair { found: e.t })
                }
            }

            ExprKind::Cons(head, list) => {
                let head_checked = Self::check(head.as_ref(), env)?;
                let list_checked = Self::check(list.as_ref(), env)?;
                let list_type = list_checked.t.clone();
                match (&head_checked.t, &list_type) {
                    (h, Type::List(l)) => {
                        if h == l.as_ref() {
                            Ok(Self {
                                kind: ExprKind::Cons(
                                    Box::new(head_checked),
                                    Box::new(list_checked),
                                ),
                                t: list_type,
                            })
                        } else {
                            Err(TypeError::TypeMismatch {
                                expected: l.as_ref().clone(),
                                found: h.clone(),
                            })
                        }
                    }
                    _ => Err(TypeError::ExpectedList { found: list_type }),
                }
            }

            ExprKind::Tail(l) => {
                let checked = Self::check(l, env)?;

                let t = match &checked.t {
                    Type::List(elem_type) => elem_type.as_ref().clone(),
                    //Type::Pair(_, b_type) => b_type.as_ref().clone(),
                    actual_type => Err(TypeError::ExpectedList {
                        found: actual_type.clone(),
                    })?,
                };

                Ok(Self {
                    kind: ExprKind::Tail(Box::new(checked)),
                    t: Type::List(Box::new(t)),
                })
            }
            ExprKind::IsEmpty(list) => {
                let list_typed = Self::check(list, env)?;
                match &list_typed.t {
                    Type::List(_) => Ok(Self {
                        kind: ExprKind::IsEmpty(Box::new(list_typed)),
                        t: Type::Boolean,
                    }),
                    actual_type => Err(TypeError::ExpectedList {
                        found: actual_type.clone(),
                    }),
                }
            }

            ExprKind::TypeOf(e) => {
                let te = Self::check(e.as_ref(), env)?;
                Ok(Self {
                    kind: ExprKind::TypeLiteral(te.t),
                    t: Type::MetaType,
                })
            }

            ExprKind::TypeLiteral(t) => Ok(Self {
                kind: ExprKind::TypeLiteral(t.clone()),
                t: Type::MetaType,
            }),

            ExprKind::Var(v) => {
                let info = env
                    .get(&v.bind)
                    .ok_or_else(|| TypeError::UnboundVariable {
                        name: v.name.to_string(),
                    })?
                    .clone();
                Ok(Self {
                    kind: ExprKind::Var(v.clone()),
                    t: info.t.clone(),
                })
            }

            ExprKind::Let {
                name,
                mutability,
                init,
                body,
            } => {
                let checked_init = Self::check(init, env)?;
                let mut new_env = env.clone();
                new_env.insert(
                    name.bind,
                    BindingInfo {
                        t: checked_init.t.clone(),
                        mutability: *mutability,
                    },
                );
                let checked_body = Self::check(body, &new_env)?;

                let t = checked_body.t.clone();

                Ok(Self {
                    kind: ExprKind::Let {
                        name: name.clone(),
                        mutability: *mutability,
                        init: Box::new(checked_init),
                        body: Box::new(checked_body),
                    },
                    t,
                })
            }
            ExprKind::LetRec {
                name,
                mutability,
                declared_type,
                init,
                body,
            } => {
                if !matches!(&init.kind, ExprKind::Lambda { .. }) {
                    Err(TypeError::InvalidRecursiveBinding)?;
                }
                let mut letrec_env = env.clone();
                letrec_env.insert(
                    name.bind,
                    BindingInfo {
                        t: declared_type.clone(),
                        mutability: Immutable,
                    },
                );
                let checked_init = Self::check(init, &letrec_env)?;
                if declared_type != &checked_init.t {
                    return Err(TypeError::TypeMismatch {
                        expected: declared_type.clone(),
                        found: checked_init.t,
                    });
                }
                let checked_body = Self::check(body, &letrec_env)?;
                let t = checked_body.t.clone();
                Ok(Self {
                    kind: ExprKind::LetRec {
                        name: name.clone(),
                        mutability: *mutability,
                        declared_type: declared_type.clone(),
                        init: Box::new(checked_init),
                        body: Box::new(checked_body),
                    },
                    t: t,
                })
            }
            ExprKind::Assign { target, value } => {
                let original_info = env.get(&target.bind).ok_or(TypeError::UnboundVariable {
                    name: target.name.to_string(),
                })?;
                let value_checked = Self::check(value, env)?;

                if original_info.t != value_checked.t {
                    Err(TypeError::TypeMismatch {
                        expected: original_info.t.clone(),
                        found: value_checked.t.clone(),
                    })?
                }
                if original_info.mutability == Mutability::Immutable {
                    Err(TypeError::AssignToImmutable {
                        name: target.name.to_string(),
                    })?
                }
                Ok(Self {
                    kind: ExprKind::Assign {
                        target: target.clone(),
                        value: Box::new(value_checked),
                    },
                    t: Type::Unit,
                })
            }
            ExprKind::Lambda {
                param,
                param_type,
                body,
            } => {
                let mut fn_env = env.clone();
                fn_env.insert(
                    param.bind,
                    BindingInfo {
                        t: param_type.clone(),
                        mutability: Immutable,
                    },
                );
                let body_typed = Self::check(body, &fn_env)?;
                let body_type = body_typed.t.clone();
                let function_type = Type::Fn(Box::new(param_type.clone()), Box::new(body_type));

                Ok(Self {
                    kind: ExprKind::Lambda {
                        param: param.clone(),
                        param_type: param_type.clone(),
                        body: Box::new(body_typed),
                    },
                    t: function_type,
                })
            }
            ExprKind::Apply(func, arg) => {
                let typed_func = Self::check(func.as_ref(), env)?;
                let argument = Self::check(arg, env)?;
                let result_type = match &typed_func.t {
                    Type::Fn(parameter_type, result_type) => {
                        if parameter_type.as_ref() != &argument.t {
                            return Err(TypeError::TypeMismatch {
                                expected: parameter_type.as_ref().clone(),
                                found: argument.t,
                            });
                        }
                        result_type.as_ref().clone()
                    }
                    actual_type => {
                        return Err(TypeError::NotAFunction {
                            found: actual_type.clone(),
                        });
                    }
                };
                Ok(Self {
                    kind: ExprKind::Apply(Box::new(typed_func), Box::new(argument)),
                    t: result_type,
                })

                //match (Self::check(func, env)?, Self::check(arg, env)?) {
                /* (
                    typed_func @ TypeCheckedExpr {
                        kind:
                            ExprKind::Lambda {
                                param: _,
                                param_type: _,
                                body: _,
                            },
                        t: _,
                    },
                    argument,
                ) => match (&typed_func.ty(), &argument.t) {
                    (ft @ Type::Fn(_, x), a) => {
                        // "f" == t
                        if x.as_ref() != a {
                            Err(TypeError {})?
                        } else {
                            Ok(Self {
                                kind: ExprKind::Apply(
                                    Box::new(typed_func.clone()),
                                    Box::new(argument.clone()),
                                ),
                                t: ft.clone(),
                            })
                        }
                    }
                    (_, _) => Err(TypeError {}),
                }, */
                // (TypeCheckedExpr { kind: _, .. }, _) => Err(TypeError {}),
            }
        }
    }
    pub fn free_variables(&self) -> HashSet<ResolvedName> {
        use ExprKind::*;
        match &self.kind {
            Unit | Int(_) | Boolean(_) => HashSet::new(),
            Seq(first, second) => {
                let mut first_fv = first.free_variables();
                first_fv.extend(second.free_variables());
                first_fv
            }
            Binary { op: _, lhs, rhs } | Pair(lhs, rhs) => {
                let mut lhs_fv = lhs.free_variables();
                lhs_fv.extend(rhs.free_variables());
                lhs_fv
            }
            Cond(pred, then, orelse) => {
                let mut fv = pred.free_variables();
                fv.extend(then.free_variables());
                fv.extend(orelse.free_variables());
                fv
            }
            While { pred, body } => {
                let mut fv = pred.free_variables();
                fv.extend(body.free_variables());
                fv
            }
            EmptyList(_) => HashSet::new(),
            List(v) => {
                let mut fv = HashSet::new();
                for e in v {
                    fv.extend(e.free_variables());
                }
                fv
            }
            First(l) | Last(l) | Length(l) | Tail(l) | IsEmpty(l) => l.free_variables(),
            Cons(head, tail) => {
                let mut fv = head.free_variables();
                fv.extend(tail.free_variables());
                fv
            }
            TypeOf(e) => e.free_variables(),
            TypeLiteral(_) => HashSet::new(),

            Var(n) => {
                let mut fv = HashSet::<ResolvedName>::new();
                fv.insert(n.clone());
                fv
            }
            Let {
                name,
                mutability: _,
                init,
                body,
            } => {
                let mut fv = body.free_variables();
                fv.remove(&name);
                fv.extend(init.free_variables());
                fv
            }
            LetRec {
                name, init, body, ..
            } => {
                let mut fv = body.free_variables();
                fv.extend(init.free_variables());
                fv.remove(&name);
                fv
            }
            Lambda {
                param,
                param_type: _,
                body,
            } => {
                let mut fv = body.free_variables();
                fv.remove(&param);
                fv
            }
            Apply(func, arg) => {
                let mut fv = arg.free_variables();
                fv.extend(func.free_variables());
                fv
            }
            Assign { target, value } => {
                let mut fv = value.free_variables();
                fv.insert(target.clone());
                fv
            }
        }
    }
}

impl BinaryOp {
    pub fn result_type(self, lhs: &Type, rhs: &Type) -> Result<Type, TypeError> {
        use BinaryOp::*;
        use Type::*;
        match (self, lhs, rhs) {
            (Add | Subtract, Unit, Unit) => Ok(Unit),
            (Add | Subtract, Int, Int) => Ok(Int),
            (Add, Boolean, Boolean) => Ok(Boolean),

            (Subtract, Boolean, Boolean) => Err(TypeError::UnsupportedBinaryOps {
                op: Subtract,
                left: lhs.clone(),
                right: rhs.clone(),
            }),

            (Equal, Unit, Unit)
            | (Equal, MetaType, MetaType)
            | (Equal, Int, Int)
            | (Equal, Boolean, Boolean) => Ok(Boolean),

            _ => Err(TypeError::UnsupportedBinaryOps {
                op: self,
                left: lhs.clone(),
                right: rhs.clone(),
            }),
        }
    }
}

impl TryFrom<&Expr> for TypeCheckedExpr {
    type Error = TypeError;

    fn try_from(expr: &Expr) -> Result<Self, Self::Error> {
        // Self::check(expr, &TypeEnv::new())
        Self::check(
            &expr.resolve().map_err(|e| TypeError::ResolveError(e))?,
            &Builtin::initial_type_env(),
        )
    }
}

impl TryFrom<&ResolvedBindingExpr> for TypeCheckedExpr {
    type Error = TypeError;

    fn try_from(expr: &ResolvedBindingExpr) -> Result<Self, Self::Error> {
        Self::check(expr, &Builtin::initial_type_env())
    }
}
