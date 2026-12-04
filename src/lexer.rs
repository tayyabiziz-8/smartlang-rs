//! OWNER: Partner
//!
//! Source text -> tokens. Rules are in LANGUAGE.md section 2.
//!
//! On a bad lexeme: push a Diagnostic::lexical(line, ...), skip the bad
//! text, and KEEP GOING so all lexical errors are reported in one run.

use crate::diagnostics::Diagnostic;
use crate::token::{keyword, Token, TokenKind};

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
        while !self.at_end() {
            let c = self.peek();
            if c.is_whitespace() {
                self.advance();
            } else if c == '/' && self.peek_next() == '/' {
                self.line_comment();
            } else if c == '/' && self.peek_next() == '*' {
                self.block_comment();
            } else if is_word_start(c) {
                self.word();
            } else if c.is_ascii_digit() {
                self.number();
            } else if c == '\'' {
                self.char_literal();
            } else {
                self.symbol();
            }
        }
        self.tokens.push(Token::new(TokenKind::Eof, "", self.line));
    }

    fn line_comment(&mut self) {
        while !self.at_end() && self.peek() != '\n' {
            self.advance();
        }
    }

    fn block_comment(&mut self) {
        let line = self.line; // blame the line where the comment opened
        self.advance();
        self.advance();
        while !self.at_end() {
            if self.peek() == '*' && self.peek_next() == '/' {
                self.advance();
                self.advance();
                return;
            }
            self.advance();
        }
        self.error(line, "unterminated block comment");
    }

    fn word(&mut self) {
        let line = self.line;
        let text = self.take_while(is_word_part);
        let kind = keyword(&text).unwrap_or_else(|| TokenKind::Ident(text.clone()));
        self.push(kind, text, line);
    }

    /// Takes the whole run of digits, letters and dots before judging it, so
    /// `12abc` and `1.2.3` are each ONE bad token instead of several.
    fn number(&mut self) {
        let line = self.line;
        let text = self.take_while(|c| is_word_part(c) || c == '.');

        if text.contains(is_word_start) {
            self.error(
                line,
                format!("invalid token '{text}': a number cannot contain letters"),
            );
        } else if !text.contains('.') {
            match text.parse::<i64>() {
                Ok(v) => self.push(TokenKind::IntLit(v), text, line),
                Err(_) => self.error(line, format!("integer literal '{text}' is too large")),
            }
        } else if text.ends_with('.') || text.matches('.').count() > 1 {
            self.error(line, format!("malformed float literal '{text}'"));
        } else {
            match text.parse::<f64>() {
                Ok(v) if v.is_finite() => self.push(TokenKind::FloatLit(v), text, line),
                _ => self.error(line, format!("float literal '{text}' is too large")),
            }
        }
    }

    fn char_literal(&mut self) {
        let line = self.line;
        let mut text = String::from(self.advance()); // opening quote

        // Read up to the closing quote, which must be on the same line.
        let start = self.pos;
        while !self.at_end() && self.peek() != '\'' && self.peek() != '\n' {
            if self.peek() == '\\' && self.peek_next() != '\n' {
                text.push(self.advance()); // so \' does not end the literal
            }
            if !self.at_end() {
                text.push(self.advance());
            }
        }

        if self.peek() != '\'' {
            // No closing quote: skip only the quote and the word glued to it,
            // so the rest of the line is still scanned for other mistakes.
            self.pos = start;
            let word = self.take_while(is_word_part);
            self.error(line, format!("unterminated char literal '{word}"));
            return;
        }
        text.push(self.advance()); // closing quote

        let inner: Vec<char> = text[1..text.len() - 1].chars().collect();
        let value = match inner[..] {
            ['\\', escaped] => unescape(escaped),
            ['\\'] => None,
            [c] => Some(c),
            _ => None,
        };
        match value {
            Some(c) => self.push(TokenKind::CharLit(c), text, line),
            None => self.error(line, format!("invalid char literal {text}")),
        }
    }

    /// Operators and delimiters. Two-character operators are tried first.
    fn symbol(&mut self) {
        use TokenKind::*;
        let line = self.line;
        let c = self.advance();

        let two = match (c, self.peek()) {
            ('=', '=') => Some(Eq),
            ('!', '=') => Some(NotEq),
            ('<', '=') => Some(LtEq),
            ('>', '=') => Some(GtEq),
            ('&', '&') => Some(AndAnd),
            ('|', '|') => Some(OrOr),
            _ => None,
        };
        if let Some(kind) = two {
            let second = self.advance();
            self.push(kind, format!("{c}{second}"), line);
            return;
        }

        let one = match c {
            '+' => Plus,
            '-' => Minus,
            '*' => Star,
            '/' => Slash,
            '%' => Percent,
            '=' => Assign,
            '<' => Lt,
            '>' => Gt,
            '!' => Not,
            '(' => LParen,
            ')' => RParen,
            '{' => LBrace,
            '}' => RBrace,
            ',' => Comma,
            ';' => Semicolon,
            '&' | '|' => {
                self.error(line, format!("invalid token '{c}', did you mean '{c}{c}'?"));
                return;
            }
            _ => {
                self.error(line, format!("invalid token '{c}'"));
                return;
            }
        };
        self.push(one, c, line);
    }

    fn take_while(&mut self, keep: impl Fn(char) -> bool) -> String {
        let mut text = String::new();
        while !self.at_end() && keep(self.peek()) {
            text.push(self.advance());
        }
        text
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

fn is_word_start(c: char) -> bool {
    c.is_ascii_alphabetic() || c == '_'
}

fn is_word_part(c: char) -> bool {
    is_word_start(c) || c.is_ascii_digit()
}

fn unescape(c: char) -> Option<char> {
    Some(match c {
        'n' => '\n',
        't' => '\t',
        'r' => '\r',
        '0' => '\0',
        '\\' => '\\',
        '\'' => '\'',
        _ => return None,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn kinds(src: &str) -> Vec<TokenKind> {
        tokenize(src).0.into_iter().map(|t| t.kind).collect()
    }

    #[test]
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
    fn invalid_token_reports_line() {
        let (_, errs) = tokenize("int x;\nint y @ 3;");
        assert_eq!(errs.len(), 1);
        assert_eq!(errs[0].line, 2);
    }

    /// The line of every lexical error.
    fn errors(src: &str) -> Vec<usize> {
        tokenize(src).1.iter().map(|e| e.line).collect()
    }

    #[test]
    fn two_char_operators_win_over_one_char() {
        use TokenKind::*;
        assert_eq!(
            kinds("= == ! != < <= > >= && ||"),
            vec![Assign, Eq, Not, NotEq, Lt, LtEq, Gt, GtEq, AndAnd, OrOr, Eof]
        );
    }

    #[test]
    fn literals_and_escapes() {
        use TokenKind::*;
        assert_eq!(
            kinds(r"42 2.5 'a' '\n' '\'' true"),
            vec![
                IntLit(42),
                FloatLit(2.5),
                CharLit('a'),
                CharLit('\n'),
                CharLit('\''),
                True,
                Eof
            ]
        );
    }

    #[test]
    fn keywords_need_a_whole_word() {
        assert_eq!(
            kinds("int integer"),
            vec![
                TokenKind::Int,
                TokenKind::Ident("integer".into()),
                TokenKind::Eof
            ]
        );
    }

    #[test]
    fn comments_are_skipped_but_lines_still_count() {
        let (tokens, errs) = tokenize("// one\n/* two\nthree */ x");
        assert!(errs.is_empty());
        assert_eq!(tokens[0].lexeme, "x");
        assert_eq!(tokens[0].line, 3);
    }

    #[test]
    fn every_invalid_token_is_one_error() {
        for bad in [
            "@",
            "#",
            "$",
            "&",
            "|",
            "12abc",
            "1.2.3",
            "5.",
            "''",
            "'ab'",
            "'a",
            r"'\q'",
            "/* never closed",
            "99999999999999999999",
        ] {
            assert_eq!(errors(bad), vec![1], "{bad}");
        }
    }

    #[test]
    fn scanning_continues_after_an_error() {
        assert_eq!(errors("int a = @;\nint b = 'x;\nint c = #;"), vec![1, 2, 3]);
        // The ';' after the unterminated literal must survive.
        assert!(kinds("'x;").contains(&TokenKind::Semicolon));
    }

    #[test]
    fn unterminated_comment_blames_the_opening_line() {
        assert_eq!(errors("int x;\n/* a\nb\nc"), vec![2]);
    }
}
