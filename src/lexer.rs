//! OWNER: Partner
//!
//! Source text -> tokens. Rules are in LANGUAGE.md section 2.
//!
//! On a bad lexeme: push a Diagnostic::lexical(line, ...), skip the bad
//! text, and KEEP GOING so all lexical errors are reported in one run.

use crate::diagnostics::Diagnostic;
use crate::token::{Token, TokenKind};

pub fn tokenize(source: &str) -> (Vec<Token>, Vec<Diagnostic>) {
    let mut lx = Lexer::new(source);
    lx.run();
    (lx.tokens, lx.errors)
}

struct Lexer {
    chars: Vec<char>,
    pos: usize,
    line: usize,
    tokens: Vec<Token>,
    errors: Vec<Diagnostic>,
}

impl Lexer {
    fn new(source: &str) -> Self {
        Self {
            chars: source.chars().collect(),
            pos: 0,
            line: 1,
            tokens: Vec::new(),
            errors: Vec::new(),
        }
    }

    fn run(&mut self) {
        // TODO(Partner): main loop
        //   while !self.at_end() {
        //       skip whitespace (count '\n' -> self.line += 1)
        //       skip // and /* */ comments (unterminated /* is a lexical error)
        //       letter or '_'   -> identifier or keyword (use token::keyword)
        //       digit           -> int or float literal ("12abc", "1.2.3" are errors)
        //       '\''            -> char literal
        //       operators       -> remember two-char ones first: == != <= >= && ||
        //       delimiters      -> ( ) { } , ;
        //       anything else   -> lexical error "invalid token '@'"
        //   }
        self.tokens.push(Token::new(TokenKind::Eof, "", self.line));
    }

    // ---- small helpers, ready to use ----

    fn at_end(&self) -> bool {
        self.pos >= self.chars.len()
    }

    fn peek(&self) -> char {
        *self.chars.get(self.pos).unwrap_or(&'\0')
    }

    fn peek_next(&self) -> char {
        *self.chars.get(self.pos + 1).unwrap_or(&'\0')
    }

    fn advance(&mut self) -> char {
        let c = self.peek();
        self.pos += 1;
        if c == '\n' {
            self.line += 1;
        }
        c
    }

    fn push(&mut self, kind: TokenKind, lexeme: impl Into<String>, line: usize) {
        self.tokens.push(Token::new(kind, lexeme, line));
    }

    fn error(&mut self, line: usize, msg: impl Into<String>) {
        self.errors.push(Diagnostic::lexical(line, msg));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn kinds(src: &str) -> Vec<TokenKind> {
        tokenize(src).0.into_iter().map(|t| t.kind).collect()
    }

    #[test]
    #[ignore = "remove once the lexer is implemented"]
    fn simple_declaration() {
        assert_eq!(
            kinds("int x = 5;"),
            vec![
                TokenKind::Int,
                TokenKind::Ident("x".into()),
                TokenKind::Assign,
                TokenKind::IntLit(5),
                TokenKind::Semicolon,
                TokenKind::Eof
            ]
        );
    }

    #[test]
    #[ignore = "remove once the lexer is implemented"]
    fn invalid_token_reports_line() {
        let (_, errs) = tokenize("int x;\nint y @ 3;");
        assert_eq!(errs.len(), 1);
        assert_eq!(errs[0].line, 2);
    }
}
