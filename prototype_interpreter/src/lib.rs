mod lexer;

mod parser;

mod error;
// use error::{EvalError, InterpreterError, TypeError};

mod ast;
// use ast::{Expr, ExprKind, TypeCheckedExpr};

mod resolve;

mod typing;
// use typing::Type;

mod eval;
// use eval::Value;
//
mod store;

mod builtin;

mod static_analysis;

pub use ast::{Expr, ExprKind, Mutability, TypeCheckedExpr};
pub use builtin::Builtin;
pub use error::{EvalError, TypeError};
pub use eval::Value;
pub use lexer::Scanner;
pub use parser::Parser;
pub use typing::Type;

use crate::error::InterpreterError;
// pub use parser::parse;
//
//
pub fn interpret_source(source: &str) -> Result<Value, InterpreterError> {
    let mut scanner = Scanner::new(source);
    let tokens = scanner.scan_tokens()?;
    let mut parser = Parser::new(&tokens);
    Ok(parser.parse()?.run()?)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ast::Mutability;
    use crate::error::{InterpreterError, ParseError};
    use crate::lexer::TokenKind;

    #[test]
    fn lambda_free_variables_excludes_param() {
        let closed = Expr::lambda("x", Type::Int, Expr::var("x"));
        let checked_closed = closed.resolve().unwrap().to_checked().unwrap();
        assert!(checked_closed.free_variables().is_empty());

        let with_free_y = Expr::let_var(
            "y",
            Mutability::Immutable,
            Expr::int(10),
            Expr::lambda("x", Type::Int, Expr::add(Expr::var("x"), Expr::var("y"))),
        );
        let checked_outer = with_free_y.resolve().unwrap().to_checked().unwrap();
        let ExprKind::Let {
            name: y_name, body, ..
        } = &checked_outer.kind
        else {
            panic!("expected let expression");
        };
        let fv = body.free_variables();
        assert_eq!(fv.len(), 1);
        assert!(fv.contains(&y_name));
    }

    #[test]
    fn tail_of_empty_list_returns_index_error() {
        let result = Expr::tail(Expr::empty_list(Type::Int)).run();
        assert!(matches!(
            result,
            Err(InterpreterError::Eval(EvalError::IndexError))
        ));
    }

    #[test]
    fn tail_of_non_empty_list_returns_rest() {
        let rest = Expr::tail(Expr::list(vec![Expr::int(1), Expr::int(2), Expr::int(3)]))
            .run()
            .unwrap();
        assert_eq!(rest, Value::List(vec![Value::Int(2), Value::Int(3)]));

        let empty = Expr::tail(Expr::list(vec![Expr::int(1)])).run().unwrap();
        assert_eq!(empty, Value::List(vec![]));
    }

    #[test]
    fn length_of_pair_returns_two() {
        let result = Expr::len(Expr::pair(Expr::int(1), Expr::boolean(true)))
            .run()
            .unwrap();
        assert_eq!(result, Value::Int(2));
    }

    #[test]
    #[ignore = "unimplemented"]
    fn equals_supports_lists_pairs_and_types() {
        assert_eq!(
            Expr::equals(
                Expr::list(vec![Expr::int(1), Expr::int(2)]),
                Expr::list(vec![Expr::int(1), Expr::int(2)]),
            )
            .run()
            .unwrap(),
            Value::Boolean(true)
        );
        assert_eq!(
            Expr::equals(
                Expr::pair(Expr::int(1), Expr::boolean(true)),
                Expr::pair(Expr::int(1), Expr::boolean(false)),
            )
            .run()
            .unwrap(),
            Value::Boolean(false)
        );
        assert_eq!(
            Expr::equals(Expr::type_of(Expr::int(1)), Expr::type_of(Expr::int(2)),)
                .run()
                .unwrap(),
            Value::Boolean(true)
        );

        let fn_eq = Expr::equals(
            Expr::lambda("x", Type::Int, Expr::var("x")),
            Expr::lambda("x", Type::Int, Expr::var("x")),
        )
        .run();
        assert!(matches!(
            fn_eq,
            Err(InterpreterError::Eval(EvalError::InvalidOperandTypes))
        ));
    }

    #[test]
    fn lexer_rejects_standalone_minus() {
        assert!(matches!(
            Scanner::new("1 - 2").scan_tokens(),
            Err(ParseError::LexerError)
        ));

        let tokens = Scanner::new("->").scan_tokens().unwrap();
        assert_eq!(tokens[0].kind, TokenKind::Arrow);
    }

    #[test]
    fn parser_rejects_let_rec_mut() {
        let result = interpret_source("let rec mut f: Fn<Int -> Int> = lambda(x: Int) { x }; f(1)");
        assert!(matches!(
            result,
            Err(InterpreterError::Parse(ParseError::UnexpectedToken))
        ));
    }

    #[test]
    fn apply_type_mismatch_reports_mismatch_not_not_a_function() {
        let id = Expr::lambda("x", Type::Int, Expr::var("x"));
        let err = Expr::apply(id, Expr::boolean(true)).run().unwrap_err();
        assert!(matches!(
            err,
            InterpreterError::Type(TypeError::TypeMismatch {
                expected: Type::Int,
                found: Type::Boolean,
            })
        ));
    }

    #[test]
    fn cons_type_mismatch_reports_element_type() {
        let err = Expr::cons(Expr::boolean(true), Expr::empty_list(Type::Int))
            .run()
            .unwrap_err();
        assert!(matches!(
            err,
            InterpreterError::Type(TypeError::TypeMismatch {
                expected: Type::Int,
                found: Type::Boolean,
            })
        ));
    }

    #[test]
    fn equals_type_mismatch_reports_left_as_expected() {
        let err = Expr::equals(Expr::int(1), Expr::boolean(true))
            .run()
            .unwrap_err();
        assert!(matches!(
            err,
            InterpreterError::Type(TypeError::TypeMismatch {
                expected: Type::Int,
                found: Type::Boolean,
            })
        ));
    }

    #[test]
    fn let_rec_reports_init_type_mismatch_before_body() {
        let expr = Expr::let_rec(
            "f",
            Type::Fn(Box::new(Type::Int), Box::new(Type::Int)),
            Expr::lambda("x", Type::Int, Expr::boolean(true)),
            Expr::add(Expr::var("f"), Expr::int(1)),
        );
        let err = expr.run().unwrap_err();
        assert!(matches!(
            err,
            InterpreterError::Type(TypeError::TypeMismatch { .. })
        ));
    }

    #[test]
    fn mutable_functions_counter_shares_state() {
        let source = include_str!("../mutable_functions.sz");
        assert_eq!(interpret_source(source).unwrap(), Value::Int(3));
    }

    #[test]
    fn let_rec_countdown_evaluates_with_backpatched_store() {
        let source =
            "let rec f: Fn<Int -> Int> = lambda(n: Int) { if n == 0 { 0 } else { f(n) } }; f(0)";
        assert_eq!(interpret_source(source).unwrap(), Value::Int(0));
    }
}
