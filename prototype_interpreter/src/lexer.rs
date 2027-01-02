use crate::error::ParseError;

#[derive(Debug, Clone, PartialEq)]
pub enum TokenKind {
    LeftParen,
    RightParen,
    LeftBrace,
    RightBrace,
    LeftBracket,
    RightBracket,
    LeftAngle,
    RightAngle,
    Plus,
    Minus,
    Asterisk,
    Semicolon,
    Colon,
    Comma,
    Arrow,
    Equal,
    EqualCmp,
    Identifier(String),
    Number(i64),
    Let,
    Rec,
    Mut,
    True,
    False,
    If,
    Else,
    While,
    Lambda,
    Fn,
    Eof,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Token {
    pub kind: TokenKind,
    pub span: Span,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Span {
    pub start: usize,
    pub end: usize,
    pub line: usize,
}

pub struct Scanner<'a> {
    source: &'a str,
    tokens: Vec<Token>,
    start: usize,
    current: usize,
    line: usize,
}

impl<'a> Scanner<'a> {
    pub fn new(source: &'a str) -> Self {
        Self {
            source,
            tokens: Vec::new(),
            current: 0,
            start: 0,
            line: 1,
        }
    }

    pub fn is_at_end(&self) -> bool {
        self.current >= self.source.len()
    }

    pub fn scan_tokens(&mut self) -> Result<Vec<Token>, ParseError> {
        while !self.is_at_end() {
            self.start = self.current;
            self.scan_token()?;
        }

        self.start = self.current;
        self.tokens.push(Token {
            kind: TokenKind::Eof,
            span: self.current_span(),
        });

        Ok(std::mem::take(&mut self.tokens))
    }

    fn scan_token(&mut self) -> Result<(), ParseError> {
        use TokenKind::*;
        match self.scanner_advance().ok_or(ParseError::LexerError)? {
            /*"+" => self.tokens.push(Token {
                kind: TokenKind::Plus,
                span: self.current_span(),
            }), */
            '(' => self.tokens_add(LeftParen),
            ')' => self.tokens_add(RightParen),
            '{' => self.tokens_add(LeftBrace),
            '}' => self.tokens_add(RightBrace),
            '[' => self.tokens_add(LeftBracket),
            ']' => self.tokens_add(RightBracket),
            '<' => self.tokens_add(LeftAngle),
            '>' => self.tokens_add(RightAngle),
            '+' => self.tokens_add(Plus),
            '*' => self.tokens_add(Asterisk),
            ';' => self.tokens_add(Semicolon),
            ':' => self.tokens_add(Colon),
            ',' => self.tokens_add(Comma),
            '=' => {
                if self.peek().is_some_and(|c| -> bool { c == '=' }) {
                    self.scanner_advance();
                    self.tokens_add(EqualCmp);
                } else {
                    self.tokens_add(Equal);
                }
            }

            ' ' | '\t' | '\r' => {}

            '\n' => self.line += 1,

            '-' => {
                // TODO: HEY THERE! REMEMBER TO IMPLEMENT UNARY OPERATOR NEGATE!
                // ->
                if self.peek().is_some_and(|c| -> bool { c == '>' }) {
                    self.scanner_advance();
                    self.tokens_add(Arrow);
                } else {
                    return Ok(self.tokens_add(Minus));
                }
            }

            c if c.is_ascii_digit() => {
                while self.peek().is_some_and(|c| -> bool { c.is_ascii_digit() }) {
                    self.scanner_advance();
                }
                let lexeme = &self.source[self.start..self.current];
                self.tokens_add(TokenKind::Number(
                    lexeme.parse().map_err(|_| ParseError::LexerError)?,
                ))
            }

            c if Self::is_identifier_start(c) => {
                while self
                    .peek()
                    .is_some_and(|c| -> bool { Self::is_identifier_continue(c) })
                {
                    self.scanner_advance();
                }
                let lexeme = &self.source[self.start..self.current];

                match lexeme {
                    "let" => {
                        self.tokens_add(TokenKind::Let);
                    }
                    "rec" => self.tokens_add(TokenKind::Rec),
                    "mut" => self.tokens_add(TokenKind::Mut),
                    "true" => self.tokens_add(TokenKind::True),
                    "false" => self.tokens_add(TokenKind::False),
                    "lambda" | "λ" => self.tokens_add(TokenKind::Lambda),
                    "fn" => self.tokens_add(TokenKind::Fn),
                    "if" => self.tokens_add(TokenKind::If),
                    "else" => self.tokens_add(TokenKind::Else),
                    "while" => self.tokens_add(TokenKind::While),
                    _ => self.tokens_add(TokenKind::Identifier(lexeme.to_string())),
                }
            }

            _ => Err(ParseError::LexerError)?,
        }
        Ok(())
    }

    fn tokens_add(&mut self, kind: TokenKind) {
        self.tokens.push(Token {
            kind,
            span: self.current_span(),
        });
    }

    fn current_span(&self) -> Span {
        Span {
            line: self.line,
            start: self.start,
            end: self.current,
        }
    }

    fn peek(&self) -> Option<char> {
        self.source[self.current..].chars().next()
    }

    fn scanner_advance(&mut self) -> Option<char> {
        let c = self.peek()?;
        // self.start = self.current_span().end;
        self.current += c.len_utf8();
        Some(c)
    }

    fn is_identifier_start(c: char) -> bool {
        c == '_' || c.is_alphabetic()
    }

    fn is_identifier_continue(c: char) -> bool {
        c == '_' || c.is_alphanumeric()
    }
}
