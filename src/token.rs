//! SHARED CONTRACT: what the lexer produces and the parser consumes.

#[derive(Debug, Clone, PartialEq)]
pub enum TokenKind {
    // ---- keywords ----
    Int,
    Float,
    Char,
    Bool,
    Const,
    If,
    Else,
    For,
    While,
    Return,
    True,
    False,

    // ---- identifiers & literals ----
    Ident(String),
    IntLit(i64),
    FloatLit(f64),
    CharLit(char),

    // ---- operators ----
    Plus,    // +
    Minus,   // -
    Star,    // *
    Slash,   // /
    Percent, // %
    Assign,  // =
    Eq,      // ==
    NotEq,   // !=
    Lt,      // <
    Gt,      // >
    LtEq,    // <=
    GtEq,    // >=
    AndAnd,  // &&
    OrOr,    // ||
    Not,     // !

    // ---- delimiters ----
    LParen,    // (
    RParen,    // )
    LBrace,    // {
    RBrace,    // }
    Comma,     // ,
    Semicolon, // ;

    Eof,
}

/// The five categories the project brief asks the lexer to report.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TokenCategory {
    Keyword,
    Identifier,
    Operator,
    Literal,
    Delimiter,
    Eof,
}

impl TokenKind {
    pub fn category(&self) -> TokenCategory {
        use TokenKind::*;
        match self {
            Int | Float | Char | Bool | Const | If | Else | For | While | Return | True | False => {
                TokenCategory::Keyword
            }
            Ident(_) => TokenCategory::Identifier,
            IntLit(_) | FloatLit(_) | CharLit(_) => TokenCategory::Literal,
            Plus | Minus | Star | Slash | Percent | Assign | Eq | NotEq | Lt | Gt | LtEq | GtEq
            | AndAnd | OrOr | Not => TokenCategory::Operator,
            LParen | RParen | LBrace | RBrace | Comma | Semicolon => TokenCategory::Delimiter,
            Eof => TokenCategory::Eof,
        }
    }

    /// True for `int`, `float`, `char`, `bool`.
    pub fn is_type_keyword(&self) -> bool {
        matches!(
            self,
            TokenKind::Int | TokenKind::Float | TokenKind::Char | TokenKind::Bool
        )
    }
}

/// Turns a word into a keyword token, or None if it's a normal identifier.
pub fn keyword(word: &str) -> Option<TokenKind> {
    use TokenKind::*;
    Some(match word {
        "int" => Int,
        "float" => Float,
        "char" => Char,
        "bool" => Bool,
        "const" => Const,
        "if" => If,
        "else" => Else,
        "for" => For,
        "while" => While,
        "return" => Return,
        "true" => True,
        "false" => False,
        _ => return None,
    })
}

#[derive(Debug, Clone, PartialEq)]
pub struct Token {
    pub kind: TokenKind,
    /// The exact text from the source, e.g. "3.14" or "while".
    pub lexeme: String,
    pub line: usize,
}

impl Token {
    pub fn new(kind: TokenKind, lexeme: impl Into<String>, line: usize) -> Self {
        Self {
            kind,
            lexeme: lexeme.into(),
            line,
        }
    }
}
