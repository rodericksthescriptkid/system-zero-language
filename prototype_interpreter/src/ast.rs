use crate::ast::Mutability::Immutable;
use crate::builtin::Builtin;
use crate::error::{InterpreterError, ResolveError, TypeError};
use crate::eval::{Evaluator, Value};
use crate::resolve::{ResolvedName, Resolver};
use crate::typing::Type;

#[derive(Debug, Clone)]
pub struct Expr {
    pub kind: ExprKind<Expr, String>,
}

pub struct ResolvedBindingExpr {
    pub kind: ExprKind<ResolvedBindingExpr, ResolvedName>,
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct TypeCheckedExpr {
    pub kind: ExprKind<TypeCheckedExpr, ResolvedName>,
    pub t: Type,
}
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum ExprKind<E, N = String> {
    Seq(Box<E>, Box<E>),
    Unit,

    Int(i64),
    Boolean(bool),

    List(Vec<E>),
    EmptyList(Type),
    Pair(Box<E>, Box<E>),

    Binary {
        op: BinaryOp,
        lhs: Box<E>,
        rhs: Box<E>,
    },
    /*
    Add(Box<E>, Box<E>),
    Subtract(Box<E>, Box<E>),
    Equals(Box<E>, Box<E>),
    */
    Cond(Box<E>, Box<E>, Box<E>),
    While {
        pred: Box<E>,
        body: Box<E>,
    },

    First(Box<E>),
    Last(Box<E>),
    Length(Box<E>),
    Cons(Box<E>, Box<E>),
    Tail(Box<E>),
    IsEmpty(Box<E>),

    TypeOf(Box<E>),
    TypeLiteral(Type),

    Var(N),
    Let {
        name: N,
        mutability: Mutability,
        init: Box<E>,
        body: Box<E>,
    },
    LetRec {
        name: N,
        mutability: Mutability,
        declared_type: Type,
        init: Box<E>,
        body: Box<E>,
    },
    Assign {
        target: N,
        value: Box<E>,
    },

    Lambda {
        param: N,
        param_type: Type,
        body: Box<E>,
    },
    Apply(Box<E>, Box<E>),
    /* FoldRight {
        function: Box<E>,
        initial: Box<E>,
        list: Box<E>,
    }, */
}

#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash)]
pub enum BinaryOp {
    // Arithmetic
    Add,
    Subtract,
    /*
    Multiply,
    Divide,
    Modulo,
    Exponent,
    */
    // Logic
    // Or: Add
    // And,
    // Comparison
    Equal,
    /*
    NotEqual,
    Less,
    LessEqual,
    Greater,
    GreaterEqual,
    */
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Mutability {
    Immutable,
    Mutable,
}

impl Expr {
    pub fn new(kind: ExprKind<Self>) -> Self {
        Self { kind }
    }

    pub fn seq(first: Self, second: Self) -> Self {
        Self {
            kind: ExprKind::Seq(Box::new(first), Box::new(second)),
        }
    }

    pub fn int(i: i64) -> Self {
        Self {
            kind: ExprKind::Int(i),
        }
    }

    pub fn boolean(b: bool) -> Self {
        Self {
            kind: ExprKind::Boolean(b),
        }
    }

    pub fn list(elements: Vec<Self>) -> Self {
        Self {
            kind: ExprKind::List(elements),
        }
    }

    pub fn empty_list(t: Type) -> Self {
        Self {
            kind: ExprKind::EmptyList(t),
        }
    }

    pub fn pair(element_0: Self, element_1: Self) -> Self {
        Self {
            kind: ExprKind::Pair(Box::new(element_0), Box::new(element_1)),
        }
    }

    pub fn add(lhs: Self, rhs: Self) -> Self {
        Self {
            kind: ExprKind::Binary {
                op: BinaryOp::Add,
                lhs: Box::new(lhs),
                rhs: Box::new(rhs),
            },
        }
    }

    pub fn subtract(lhs: Self, rhs: Self) -> Self {
        Self::binary_ops(BinaryOp::Subtract, lhs, rhs)
    }

    pub fn equals(lhs: Self, rhs: Self) -> Self {
        Self {
            kind: ExprKind::Binary {
                op: BinaryOp::Equal,
                lhs: Box::new(lhs),
                rhs: Box::new(rhs),
            },
        }
    }

    pub fn binary_ops(op: BinaryOp, lhs: Self, rhs: Self) -> Self {
        Self {
            kind: ExprKind::Binary {
                op,
                lhs: Box::new(lhs),
                rhs: Box::new(rhs),
            },
        }
    }

    pub fn cond(pred: Self, then: Self, orelse: Self) -> Self {
        Self {
            kind: ExprKind::Cond(Box::new(pred), Box::new(then), Box::new(orelse)),
        }
    }

    pub fn while_expr(pred: Self, body: Self) -> Self {
        Self {
            kind: ExprKind::While {
                pred: Box::new(pred),
                body: Box::new(body),
            },
        }
    }

    pub fn first(x: Self) -> Self {
        Self {
            kind: ExprKind::First(Box::new(x)),
        }
    }
    pub fn last(x: Self) -> Self {
        Self {
            kind: ExprKind::Last(Box::new(x)),
        }
    }

    pub fn len(list: Self) -> Self {
        Self {
            kind: ExprKind::Length(Box::new(list)),
        }
    }

    pub fn cons(head: Self, tail: Self) -> Self {
        Self {
            kind: ExprKind::Cons(Box::new(head), Box::new(tail)),
        }
    }

    pub fn tail(list: Self) -> Self {
        Self {
            kind: ExprKind::Tail(Box::new(list)),
        }
    }

    pub fn is_empty(list: Self) -> Self {
        Self {
            kind: ExprKind::IsEmpty(Box::new(list)),
        }
    }

    pub fn type_of(e: Self) -> Self {
        Self {
            kind: ExprKind::TypeOf(Box::new(e)),
        }
    }

    pub fn var(name: &str) -> Self {
        Self {
            kind: ExprKind::Var(name.to_string()),
        }
    }

    pub fn let_var(name: &str, mutability: Mutability, init: Self, body: Self) -> Self {
        Self {
            kind: ExprKind::Let {
                name: name.to_string(),
                mutability,
                init: Box::new(init),
                body: Box::new(body),
            },
        }
    }

    pub fn let_rec(name: &str, declared_type: Type, init: Self, body: Self) -> Self {
        Self {
            kind: ExprKind::LetRec {
                name: name.to_string(),
                mutability: Immutable,
                declared_type,
                init: Box::new(init),
                body: Box::new(body),
            },
        }
    }

    pub fn assign(target: &str, value: Self) -> Self {
        Self {
            kind: ExprKind::Assign {
                target: target.to_string(),
                value: Box::new(value),
            },
        }
    }

    pub fn lambda(param: &str, param_type: Type, body: Self) -> Self {
        Self {
            kind: ExprKind::Lambda {
                param: param.to_string(),
                param_type,
                body: Box::new(body),
            },
        }
    }

    pub fn apply(function: Self, argument: Self) -> Self {
        Self {
            kind: ExprKind::Apply(Box::new(function), Box::new(argument)),
        }
    }

    pub fn resolve(&self) -> Result<ResolvedBindingExpr, ResolveError> {
        Resolver::new().resolve(self)
    }

    pub fn as_type(&self) -> Result<Type, TypeError> {
        Ok(self.to_checked()?.t)
    }

    pub fn to_checked(&self) -> Result<TypeCheckedExpr, TypeError> {
        self.try_into()
    }

    pub fn run(&self) -> Result<Value, InterpreterError> {
        let checked = self.resolve()?.to_checked()?;
        let mut evaluator = Evaluator::new();
        Ok(evaluator.eval(&checked)?)
    }
}

impl ResolvedBindingExpr {
    pub fn to_checked(&self) -> Result<TypeCheckedExpr, TypeError> {
        self.try_into()
    }
}

impl TypeCheckedExpr {
    pub fn ty(&self) -> Type {
        self.t.clone()
    }

    pub fn kind(&self) -> &ExprKind<Self, ResolvedName> {
        &self.kind
    }
}
