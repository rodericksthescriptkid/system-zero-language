use crate::ast::Mutability::*;
use crate::ast::{Expr, ExprKind};
use crate::error::ParseError::{self};
use crate::lexer::{Token, TokenKind};
use crate::typing::Type;

#[derive(Debug)]
pub struct Parser<'a> {
    tokens: &'a [Token],
    current: usize,
}

/**
program =
    sequence, EOF ;

sequence =
      let_expr
    | expr, [ ";", sequence ]
    | ε ;

let_expr =
      "let", IDENTIFIER, "=", expr, ";", sequence
    | "let", "rec", IDENTIFIER, ":", type,
      "=", expr, ";", sequence ;

block =
    "{", sequence, "}" ;

expr =
      lambda_expr
    | if_expr
    | addition ;

addition =
    call, { "+", call } ;

call =
    primary, { "(", expr, ")" } ;

primary =
      NUMBER
    | IDENTIFIER
    | "true"
    | "false"
    | "(", expr, ")"
    | block ;
 **/

impl<'a> Parser<'a> {
    pub fn new(tokens: &'a [Token]) -> Self {
        Self { tokens, current: 0 }
    }

    pub fn parse(&mut self) -> Result<Expr, ParseError> {
        let expr = self.parse_sequence()?;

        self.consume(TokenKind::Eof)?;

        Ok(expr)
    }

    fn peek(&self) -> Option<&Token> {
        self.tokens.get(self.current)
    }

    fn advance(&mut self) -> Option<&'a Token> {
        let token = self.tokens.get(self.current)?;
        self.current += 1;
        Some(token)
    }

    #[warn(unused)]
    fn check(&self, kind: TokenKind) -> bool {
        self.peek().is_some_and(|t| t.kind == kind)
    }

    fn match_token(&mut self, kind: TokenKind) -> bool {
        if self.peek().is_some_and(|t| t.kind == kind) {
            self.advance();
            return true;
        } else {
            return false;
        }
    }

    fn consume(&mut self, kind: TokenKind) -> Result<(), ParseError> {
        if self.match_token(kind) {
            Ok(())
        } else {
            Err(ParseError::ParserError)
        }
    }

    fn consume_identifier(&mut self) -> Result<&'a String, ParseError> {
        let token = self.advance().ok_or(ParseError::UnexpectedEof)?;

        match token.kind {
            TokenKind::Identifier(ref name) => Ok(name),
            TokenKind::Eof => Err(ParseError::UnexpectedEof),
            _ => Err(ParseError::UnexpectedToken),
        }
    }

    pub fn parse_primary(&mut self) -> Result<Expr, ParseError> {
        if self.check(TokenKind::LeftBrace) {
            return self.parse_block();
        }
        let token = self.advance().ok_or(ParseError::UnexpectedEof)?;
        match token.kind {
            TokenKind::Number(n) => Ok(Expr::int(n)),
            TokenKind::True => Ok(Expr::boolean(true)),
            TokenKind::False => Ok(Expr::boolean(false)),
            TokenKind::Identifier(ref s) => Ok(Expr::var(s)),

            TokenKind::LeftParen => {
                let expr = self.parse_expr()?;
                self.consume(TokenKind::RightParen)?;
                Ok(expr)
            }

            _ => Err(ParseError::UnexpectedToken),
        }
    }

    pub fn parse_let(&mut self) -> Result<Expr, ParseError> {
        self.consume(TokenKind::Let)?;
        let recursive = self.match_token(TokenKind::Rec);

        let mutable = self.match_token(TokenKind::Mut);
        if recursive && mutable {
            return Err(ParseError::UnexpectedToken);
        }

        let name = self.consume_identifier()?;
        let declared_type = if recursive {
            self.consume(TokenKind::Colon)?;
            Some(self.parse_type()?)
        } else {
            None
        };

        self.consume(TokenKind::Equal)?;
        let init = self.parse_expr()?;
        self.consume(TokenKind::Semicolon)?;
        let body = self.parse_sequence()?;

        match declared_type {
            Some(t) => Ok(Expr::let_rec(name, t, init, body)),
            None => Ok(Expr::let_var(
                name,
                if mutable { Mutable } else { Immutable },
                init,
                body,
            )),
        }

        /* if self.match_token(TokenKind::Let) {
            if let Ok(Token {
                kind: TokenKind::Identifier(name),
                span: _,
            }) = self.advance().ok_or(ParseError::UnexpectedEof)
            {
                if self.match_token(TokenKind::Equal) {
                    let init = self.parse_expr()?;
                    if self.match_token(TokenKind::Semicolon) {
                        let body = self.parse_expr()?;
                        let expr = Expr::let_var(name, init, body);
                        Ok(expr)
                    } else {
                        Err(ParseError::UnexpectedToken)?
                    }
                } else {
                    Err(ParseError::UnexpectedToken)?
                }
            } else {
                Err(ParseError::UnexpectedEof)
            }
        } else {
            Err(ParseError::UnexpectedToken)
        } */
    }

    /* pub fn parse_letrec(&mut self) -> Result<Expr, ParseError> {
        self.consume(TokenKind::LetRec)?;
        let name = self.consume_identifier()?;
        self.consume(TokenKind::Colon)?;
        let declared_type = self.parse_type()?;
        self.consume(TokenKind::Equal)?;
        let init = self.parse_expr()?;
        self.consume(TokenKind::Semicolon)?;
        let body = self.parse_expr()?;
        Ok(Expr::let_rec(name, declared_type, init, body))
    } */

    pub fn parse_addition(&mut self) -> Result<Expr, ParseError> {
        let mut left = self.parse_call()?;
        while self.match_token(TokenKind::Plus) {
            let right = self.parse_call()?;
            left = Expr::add(left, right);
        }
        Ok(left)
    }

    pub fn parse_equal(&mut self) -> Result<Expr, ParseError> {
        let mut left = self.parse_addition()?;
        while self.match_token(TokenKind::EqualCmp) {
            let right = self.parse_addition()?;
            left = Expr::equals(left, right);
        }
        Ok(left)
    }

    pub fn parse_if(&mut self) -> Result<Expr, ParseError> {
        self.consume(TokenKind::If)?;
        let pred = self.parse_expr()?;
        let then = self.parse_block()?;
        self.consume(TokenKind::Else)?;
        let orelse = self.parse_block()?;
        Ok(Expr::cond(pred, then, orelse))
    }

    pub fn parse_while(&mut self) -> Result<Expr, ParseError> {
        self.consume(TokenKind::While)?;
        let pred = self.parse_expr()?;
        let body = self.parse_block()?;
        Ok(Expr::while_expr(pred, body))
    }

    pub fn parse_lambda(&mut self) -> Result<Expr, ParseError> {
        use self::TokenKind::*;
        self.consume(Lambda)?;

        self.consume(LeftParen)?;

        let param = self.consume_identifier()?;

        self.consume(Colon)?;
        let param_type = self.parse_type()?;

        self.consume(RightParen)?;

        /*
        if self.peek().ok_or(ParseError::UnexpectedEof)?.kind == Arrow {
            let return_type = self.parse_type()?;
            todo!();
        } else {
            todo!()
        } */

        let body = self.parse_block()?;

        Ok(Expr {
            kind: ExprKind::Lambda {
                param: param.to_string(),
                param_type: param_type,
                body: Box::new(body),
            },
        })
    }

    pub fn parse_assignment(&mut self) -> Result<Expr, ParseError> {
        use self::TokenKind::*;
        // x + y -> parse_addition
        // x = 1 -> continue
        // x + 1 = 1 -> continue
        // y = x = 1 -> continue
        let lhs = self.parse_equal()?;
        if !self.match_token(TokenKind::Equal) {
            return Ok(lhs);
        }

        // x + 1 = 1 -> lhs.kind != Var, Err
        // y = x = 1 -> lhs = (y) , value = parse_expr->parse_assignment(x = 1) -> TypeError
        let ExprKind::Var(name) = lhs.kind else {
            return Err(ParseError::UnexpectedToken);
        };
        let value = self.parse_expr()?;

        Ok(Expr::assign(&name.to_string(), value))
    }

    pub fn parse_type(&mut self) -> Result<Type, ParseError> {
        use crate::error::ParseError::*;
        use crate::typing::Type::*;
        match self.peek().ok_or(ParseError::UnexpectedEof)?.kind {
            TokenKind::Identifier(_) => {
                let type_string = self.consume_identifier()?;
                match type_string.as_str() {
                    "Int" => Ok(Int),
                    "Boolean" => Ok(Boolean),
                    "MetaType" => Ok(MetaType),
                    "List" => {
                        self.consume(TokenKind::LeftAngle)?;
                        let elem_type = self.parse_type()?;
                        self.consume(TokenKind::RightAngle)?;
                        Ok(List(Box::new(elem_type)))
                    }
                    "Pair" => {
                        self.consume(TokenKind::LeftAngle)?;
                        let a_type = self.parse_type()?;
                        self.consume(TokenKind::Comma)?;
                        let b_type = self.parse_type()?;
                        self.consume(TokenKind::RightAngle)?;
                        Ok(Pair(Box::new(a_type), Box::new(b_type)))
                    }
                    "Fn" => {
                        self.consume(TokenKind::LeftAngle)?;
                        let param_type = self.parse_type()?;
                        self.consume(TokenKind::Arrow)?;
                        let return_type = self.parse_type()?;
                        self.consume(TokenKind::RightAngle)?;
                        Ok(Type::Fn(Box::new(param_type), Box::new(return_type)))
                    }
                    _ => Err(ParseError::UnexpectedToken),
                }
            }
            _ => Err(UnexpectedToken),
        }
    }

    pub fn parse_call(&mut self) -> Result<Expr, ParseError> {
        use self::TokenKind::*;

        let mut function = self.parse_primary()?;

        while self.match_token(LeftParen) {
            let argument = self.parse_expr()?;
            self.consume(RightParen)?;

            function = Expr::apply(function, argument);
        }
        Ok(function)
    }

    pub fn parse_sequence(&mut self) -> Result<Expr, ParseError> {
        use TokenKind::*;
        match self.peek().map(|t| &t.kind) {
            Some(RightBrace | Eof) => {
                // self.consume(TokenKind::RightBrace)?;
                return Ok(Expr {
                    kind: ExprKind::Unit,
                });
            }
            Some(Let) => {
                return Ok(self.parse_let()?);
            }
            _ => {}
        }
        let first = self.parse_expr()?;
        if !self.match_token(Semicolon) {
            return Ok(first);
        } else {
            let rest = self.parse_sequence()?;
            return Ok(Expr::seq(first, rest));
        }
    }

    pub fn parse_block(&mut self) -> Result<Expr, ParseError> {
        use self::TokenKind::*;
        /*if self.match_token(LeftBrace) {
            sequence = self.parse_sequence()?;
            self.consume(RightBrace)?;
        } else {
            sequence = self.parse_sequence()?;
        } */
        self.consume(LeftBrace)?;
        let sequence = self.parse_sequence()?;
        self.consume(RightBrace)?;

        Ok(sequence)
    }

    #[warn(clippy::todo)]
    pub fn parse_expr(&mut self) -> Result<Expr, ParseError> {
        use TokenKind::*;
        match self.peek().map(|t| &t.kind) {
            // Some(TokenKind::Let) => self.parse_let(), -> parse_sequence
            Some(TokenKind::Lambda) => self.parse_lambda(),
            Some(TokenKind::If) => self.parse_if(),
            Some(TokenKind::While) => self.parse_while(),
            /* Some(TokenKind::Identifier(x)) => match &self
                .tokens
                .get(self.current + 1)
                .ok_or(ParseError::UnexpectedEof)?
                .kind
            {
                TokenKind::Plus => Ok(self.parse_addition()?),
                TokenKind::Equal => Ok(self.parse_assignment()?),
                _ => todo!(),
            }, */
            _ => Ok(self.parse_assignment()?),
        }
    }
}
