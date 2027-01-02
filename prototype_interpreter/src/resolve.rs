use std::collections::HashMap;
use std::rc::Rc;

use crate::Value;
use crate::ast::{ExprKind, Mutability, ResolvedBindingExpr};
use crate::builtin::{BUILTINS, Builtin};
use crate::error::ResolveError;
use crate::eval::ValueEnv;
use crate::{Expr, Type};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum BindingId {
    Builtin(Builtin),
    Local(u32),
}

pub struct BindingMetadata {
    pub name: String,
}

pub type BindingTable = HashMap<BindingId, BindingMetadata>;

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct ResolvedName {
    pub name: Rc<str>,
    pub bind: BindingId,
}

pub struct Resolver {
    next_id: u32,
    scopes: Vec<HashMap<String, BindingId>>,
}

impl Resolver {
    /* pub fn new() -> Self {
        let mut resolver = Self {
            next_id: 1,
            scopes: Vec::new(),
        };
        let mut builtins_map: ValueEnv = HashMap::new();
        for b in BUILTINS {
            builtins_map.insert(BindingId::Builtin(*b), Value::Builtin(*b));
        }
        resolver
    } */
    pub fn new() -> Self {
        let builtins = BUILTINS
            .iter()
            .map(|b| (b.name().to_string(), BindingId::Builtin(*b)))
            .collect();

        Self {
            next_id: 1,
            scopes: vec![builtins],
        }
    }

    fn fresh_id(&mut self) -> BindingId {
        let id = BindingId::Local(self.next_id);
        self.next_id += 1;
        id
    }

    fn enter_scope(&mut self) {
        self.scopes.push(HashMap::new());
    }

    fn exit_scope(&mut self) {
        self.scopes.pop();
    }

    fn declare(&mut self, name: &str) -> BindingId {
        let id = self.fresh_id();

        self.scopes
            .last_mut()
            .expect("No active scope")
            .insert(name.to_string(), id);

        id
    }

    fn lookup(&self, name: &str) -> Result<BindingId, ResolveError> {
        self.scopes
            .iter()
            .rev()
            .find_map(|scope| scope.get(name))
            .copied()
            .ok_or_else(|| ResolveError::UnboundVariable {
                name: name.to_string(),
            })
        /*
        for scope in self.scopes.iter().rev() {
            if let Some(id) = scope.get(name) {
                return Ok(*id);
            }
        }
        Err(ResolveError::UnboundVariable {
            name: name.to_string(),
        })
        */
    }

    pub fn resolve(&mut self, expr: &Expr) -> Result<ResolvedBindingExpr, ResolveError> {
        use crate::ast::ExprKind::*;
        let kind: ExprKind<ResolvedBindingExpr, ResolvedName> = match &expr.kind {
            Let {
                name,
                mutability,
                init,
                body,
            } => {
                let resolved_init = self.resolve(&init);
                self.enter_scope();
                let id = self.declare(&name);

                let resolved_body = self.resolve(&body);
                self.exit_scope();
                Let {
                    name: ResolvedName {
                        name: Rc::from(name.as_str()),
                        bind: id,
                    },
                    mutability: *mutability,
                    init: Box::new(resolved_init?),
                    body: Box::new(resolved_body?),
                }
            }
            LetRec {
                name,
                mutability,
                declared_type,
                init,
                body,
            } => {
                self.enter_scope();
                let id = self.declare(&name);
                let resolved_init = self.resolve(&init);

                let resolved_body = self.resolve(&body);

                self.exit_scope();

                LetRec {
                    name: ResolvedName {
                        name: Rc::from(name.as_str()),
                        bind: id,
                    },
                    mutability: *mutability,
                    declared_type: declared_type.clone(),
                    init: Box::new(resolved_init?),
                    body: Box::new(resolved_body?),
                }
            }

            Assign { target, value } => Assign {
                target: ResolvedName {
                    name: Rc::from(target.as_str()),
                    bind: self.lookup(target)?,
                },
                value: self.resolve_boxed(value)?,
            },

            Lambda {
                param,
                param_type,
                body,
            } => {
                self.enter_scope();
                let id = self.declare(&param);
                let resolved_body = self.resolve(&body);
                self.exit_scope();

                Lambda {
                    param: ResolvedName {
                        name: Rc::from(param.as_str()),
                        bind: id,
                    },
                    param_type: param_type.clone(),
                    body: Box::new(resolved_body?),
                }
            }

            Unit => Unit,

            Seq(first, second) => Seq(self.resolve_boxed(first)?, self.resolve_boxed(second)?),

            Apply(func, arg) => Apply(self.resolve_boxed(func)?, self.resolve_boxed(arg)?),

            TypeLiteral(t) => TypeLiteral(t.clone()),

            TypeOf(e) => TypeOf(self.resolve_boxed(e)?),

            Int(i) => Int(*i),
            Boolean(b) => Boolean(*b),

            // Add(a, b) => Add(self.resolve_boxed(a)?, self.resolve_boxed(b)?),
            // Equals(a, b) => Equals(self.resolve_boxed(a)?, self.resolve_boxed(b)?),
            Binary { op, lhs, rhs } => Binary {
                op: *op,
                lhs: self.resolve_boxed(lhs)?,
                rhs: self.resolve_boxed(rhs)?,
            },

            Cond(pred, then, orelse) => Cond(
                self.resolve_boxed(pred)?,
                self.resolve_boxed(then)?,
                self.resolve_boxed(orelse)?,
            ),
            While { pred, body } => While {
                pred: self.resolve_boxed(pred)?,
                body: self.resolve_boxed(body)?,
            },

            Pair(a, b) => Pair(self.resolve_boxed(a)?, self.resolve_boxed(b)?),
            EmptyList(t) => EmptyList(t.clone()),
            List(elements) => List(
                elements
                    .iter()
                    .map(|e| self.resolve(e))
                    .collect::<Result<_, _>>()?,
            ),

            Length(l) => Length(self.resolve_boxed(l)?),
            IsEmpty(l) => IsEmpty(self.resolve_boxed(l)?),
            First(e) => First(self.resolve_boxed(e)?),
            Last(e) => Last(self.resolve_boxed(e)?),
            Tail(e) => Tail(self.resolve_boxed(e)?),
            Cons(head, tail) => Cons(self.resolve_boxed(head)?, self.resolve_boxed(tail)?),

            Var(name) => Var(ResolvedName {
                name: Rc::from(name.as_str()),
                bind: self.lookup(name)?,
            }),
        };
        Ok(Self::kind_2_expr(kind))
    }

    fn resolve_boxed(&mut self, expr: &Expr) -> Result<Box<ResolvedBindingExpr>, ResolveError> {
        self.resolve(expr).map(Box::new)
    }

    fn kind_2_expr(kind: ExprKind<ResolvedBindingExpr, ResolvedName>) -> ResolvedBindingExpr {
        ResolvedBindingExpr { kind }
    }

    fn resolved_let(
        name: ResolvedName,
        mutability: Mutability,
        init: ResolvedBindingExpr,
        body: ResolvedBindingExpr,
    ) -> ResolvedBindingExpr {
        ResolvedBindingExpr {
            kind: ExprKind::Let {
                name,
                mutability,
                init: Box::new(init),
                body: Box::new(body),
            },
        }
    }

    fn resolved_letrec(
        name: ResolvedName,
        mutability: Mutability,
        declared_type: Type,
        init: ResolvedBindingExpr,
        body: ResolvedBindingExpr,
    ) -> ResolvedBindingExpr {
        ResolvedBindingExpr {
            kind: ExprKind::LetRec {
                name,
                mutability,
                declared_type,
                init: Box::new(init),
                body: Box::new(body),
            },
        }
    }

    fn resolved_lambda(
        param: ResolvedName,
        param_type: Type,
        body: ResolvedBindingExpr,
    ) -> ResolvedBindingExpr {
        ResolvedBindingExpr {
            kind: ExprKind::Lambda {
                param,
                param_type,
                body: Box::new(body),
            },
        }
    }
}

impl BindingId {}
