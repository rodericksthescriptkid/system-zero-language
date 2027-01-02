use std::collections::HashSet;

use crate::TypeCheckedExpr;
use crate::ast::{Expr, ExprKind};
use crate::error::InterpreterError;
use crate::eval::Value;
use crate::resolve::{BindingId, ResolvedName};

#[warn(dead_code)]
#[derive(Debug)]
pub enum StaticDiagnostics<'a> {
    Overflow(&'a Expr),
}

#[warn(unused)]
pub enum AbstractValue {
    Constant(Value),
    Unknown,
    Invalid,
}

#[derive(Debug, Clone)]
pub struct CaptureInfo<'a> {
    pub lambda: &'a TypeCheckedExpr,
    pub captures: HashSet<ResolvedName>,
}

#[warn(incomplete_features)]
impl Expr {
    #[warn(incomplete_features)]
    pub fn static_analysis<'a>(&'a self) -> Result<Vec<StaticDiagnostics<'a>>, InterpreterError> {
        self.as_type()?;
        let mut diagnostics: Vec<StaticDiagnostics> = Vec::new();
        let expr_root = &self;
        fn analyzer<'a>(
            expr_root: &'a Expr,
            diagnostics: &mut Vec<StaticDiagnostics<'a>>,
        ) -> Option<Value> {
            match &expr_root.kind {
                ExprKind::Int(i) => Some(Value::Int(*i)),
                ExprKind::Boolean(b) => Some(Value::Boolean(*b)),
                ExprKind::List(_) => todo!(),
                ExprKind::EmptyList(_) => todo!(),
                ExprKind::Pair(_, _) => todo!(),
                //               ExprKind::Pair(_, _) => todo!(),
                ExprKind::Binary { op, lhs, rhs } => {
                    let lv = analyzer(lhs, diagnostics);
                    let rv = analyzer(rhs, diagnostics);
                    match (lv?, rv?) {
                        //在此处进行`?`,保证lhs和rhs均被静态分析
                        (Value::Int(li), Value::Int(ri)) if let None = li.checked_add(ri) => {
                            diagnostics.push(StaticDiagnostics::Overflow(expr_root));
                            None
                        }
                        (Value::Int(li), Value::Int(ri)) => Some(Value::Int(li + ri)),

                        (Value::Boolean(lb), Value::Boolean(rb)) => Some(Value::Boolean(lb || rb)),
                        (Value::Int(_), Value::Boolean(_)) | (Value::Boolean(_), Value::Int(_)) => {
                            None
                        }
                        (Value::Type(_), _) | (_, Value::Type(_)) => unimplemented!(),
                        (Value::Closure(_), _) | (_, Value::Closure(_)) => unimplemented!(),
                        (Value::List(_), _) | (_, Value::List(_)) => todo!(),
                        (Value::Pair(_, _), _) | (_, Value::Pair(_, _)) => unimplemented!(),
                        (_, _) => unimplemented!(),
                    }
                }
                ExprKind::Cond(pred, then, orelse) => {
                    let p = analyzer(pred, diagnostics);
                    let t = analyzer(then, diagnostics);
                    let e = analyzer(orelse, diagnostics);
                    match p {
                        Some(Value::Boolean(true)) => t,
                        Some(Value::Boolean(false)) => e,
                        None => None,
                        _ => None,
                    }
                }
                ExprKind::Length(_) | ExprKind::First(_) | ExprKind::Last(_) => todo!(),
                ExprKind::Cons(_, _) => todo!(),
                ExprKind::Tail(_) => todo!(),
                ExprKind::IsEmpty(_) => todo!(),
                ExprKind::TypeOf(e) => Some(Value::Type(e.to_checked().ok()?.ty())),
                ExprKind::Var(_)
                | ExprKind::Let {
                    name: _,
                    mutability: _,
                    init: _,
                    body: _,
                } => unimplemented!(),
                ExprKind::Apply(_, _)
                | ExprKind::Lambda {
                    param: _,
                    param_type: _,
                    body: _,
                } => unimplemented!(),
                ExprKind::TypeLiteral(_) => unimplemented!(),
                _ => todo!(),
            }
        }
        analyzer(expr_root, &mut diagnostics);
        Ok(diagnostics)
    }
}

impl TypeCheckedExpr {
    fn collect_captures<'a>(&'a self, res: &mut Vec<CaptureInfo<'a>>) {
        use crate::ast::ExprKind::*;
        match &self.kind {
            Lambda {
                param: _,
                param_type: _,
                body,
            } => {
                res.push(CaptureInfo {
                    lambda: self,
                    captures: self.free_variables(),
                });
                body.collect_captures(res);
            }
            Let {
                name: _,
                mutability: _,
                init,
                body,
            }
            | LetRec {
                name: _,
                mutability: _,
                declared_type: _,
                init,
                body,
            } => {
                init.collect_captures(res);
                body.collect_captures(res);
            }
            Apply(func, arg) => {
                func.collect_captures(res);
                arg.collect_captures(res);
            }
            Assign { target: _, value } => {
                value.collect_captures(res);
            }

            Unit => (),
            Int(_) | Boolean(_) | TypeLiteral(_) | EmptyList(_) => (),
            Var(_) => (),
            List(v) => {
                for e in v {
                    e.collect_captures(res);
                }
            }

            Seq(first, second) => {
                first.collect_captures(res);
                second.collect_captures(res);
            }

            TypeOf(e) => {
                e.collect_captures(res);
            }
            Binary { op: _, lhs, rhs } | Pair(lhs, rhs) => {
                lhs.collect_captures(res);
                rhs.collect_captures(res);
            }
            First(l) | Last(l) | Tail(l) | Length(l) | IsEmpty(l) => {
                l.collect_captures(res);
            }
            Cons(head, tail) => {
                head.collect_captures(res);
                tail.collect_captures(res);
            }

            Cond(pred, then, orelse) => {
                for e in [pred, then, orelse] {
                    e.collect_captures(res);
                }
            }
            While { pred, body } => {
                pred.collect_captures(res);
                body.collect_captures(res);
            }
        }
    }

    pub fn analyze_captures(&self) -> Vec<CaptureInfo<'_>> {
        let mut res = Vec::<CaptureInfo<'_>>::new();

        self.collect_captures(&mut res);

        res
    }
}
