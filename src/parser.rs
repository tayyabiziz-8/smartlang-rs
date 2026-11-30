//! OWNER: Danish
//!
//! Recursive-descent parser: one function per grammar rule in LANGUAGE.md
//! section 3. Tokens -> (AST for later phases) + (parse tree for output).
//!
//! The parse tree builds itself as long as every parse function follows
//! this pattern:
//!
//!   fn parse_while(&mut self) -> PResult<Stmt> {
//!       let mark = self.tree.begin("while_stmt");   // name = grammar rule
//!       let line = self.peek().line;
//!       self.expect(&TokenKind::While, "'while'")?;
//!       self.expect(&TokenKind::LParen, "'('")?;
//!       let cond = self.parse_expr()?;
//!       self.expect(&TokenKind::RParen, "')'")?;
//!       let body = self.parse_block()?;
//!       self.tree.end(mark);
//!       Ok(Stmt::While { cond, body, line })
//!   }
//!
//! Error recovery = panic mode. Wherever you CATCH an error (program loop,
//! block loop), copy what parse_program does: end(mark), synchronize(), and
//! force progress if nothing was consumed.

use crate::ast::*;
use crate::diagnostics::Diagnostic;
use crate::parse_tree::{ParseNode, TreeBuilder};
use crate::token::{Token, TokenKind};

pub struct ParseOutput {
    /// For the semantic analyzer and TAC generator.
    pub program: Program,
    /// For the "Parse Tree" output.
    pub tree: ParseNode,
    pub errors: Vec<Diagnostic>,
}

type PResult<T> = Result<T, ()>;

pub fn parse(tokens: Vec<Token>) -> ParseOutput {
    let mut p = Parser {
        tokens,
        pos: 0,
        errors: Vec::new(),
        tree: TreeBuilder::new("program"),
    };
    let program = p.parse_program();
    ParseOutput {
        program,
        tree: p.tree.finish(),
        errors: p.errors,
    }
}

struct Parser {
    tokens: Vec<Token>,
    pos: usize,
    errors: Vec<Diagnostic>,
    tree: TreeBuilder,
}

impl Parser {
    // program -> item* EOF
    fn parse_program(&mut self) -> Program {
        let mut items = Vec::new();
        while !self.check(&TokenKind::Eof) {
            let start = self.pos;
            let mark = self.tree.mark();
            match self.parse_item() {
                Ok(item) => items.push(item),
                Err(()) => {
                    self.tree.end(mark); // close whatever the failed rule left open
                    self.synchronize();
                    if self.pos == start {
                        self.skip_token(); // never loop forever on the same token
                    }
                }
            }
        }
        self.tree.leaf(ParseNode::terminal("EOF"));
        Program { items }
    }

    // item -> function | var_decl
    fn parse_item(&mut self) -> PResult<Item> {
        // TODO(Danish): peek for 'const' -> var_decl; otherwise type IDENT,
        // then peek_ahead: '(' -> function, else var_decl.
        //
        // Remaining rules: parse_function, parse_params, parse_type,
        // parse_block, parse_stmt, parse_var_decl, parse_assign, parse_if,
        // parse_while, parse_for, parse_return, parse_expr, parse_or,
        // parse_and, parse_equality, parse_relational, parse_additive,
        // parse_multiplicative, parse_unary, parse_primary, parse_args.
        let t = self.peek().clone();
        self.errors
            .push(Diagnostic::syntax(t.line, "parser not implemented yet"));
        Err(())
    }

    // ---------------- helpers, ready to use ----------------

    fn peek(&self) -> &Token {
        // The lexer always ends with Eof, so this never goes out of range.
        &self.tokens[self.pos.min(self.tokens.len() - 1)]
    }

    /// Look further ahead. Needed for: type IDENT '(' (function vs variable),
    /// IDENT '=' vs IDENT '(' (assign vs call), '(' type (cast vs grouping).
    fn peek_ahead(&self, n: usize) -> &Token {
        &self.tokens[(self.pos + n).min(self.tokens.len() - 1)]
    }

    /// Consume one token. It is added to the parse tree automatically.
    fn advance(&mut self) -> Token {
        let t = self.peek().clone();
        if t.kind != TokenKind::Eof {
            self.pos += 1;
            self.tree.leaf(ParseNode::from_token(&t));
        }
        t
    }

    /// Throw a token away during error recovery (shown as skipped in the tree).
    fn skip_token(&mut self) {
        let t = self.peek().clone();
        if t.kind != TokenKind::Eof {
            self.pos += 1;
            self.tree
                .leaf(ParseNode::error(format!("skipped '{}'", t.lexeme)));
        }
    }

    /// Compares token kinds ignoring the payload (any Ident matches any Ident).
    fn check(&self, kind: &TokenKind) -> bool {
        std::mem::discriminant(&self.peek().kind) == std::mem::discriminant(kind)
    }

    fn matches(&mut self, kind: &TokenKind) -> bool {
        if self.check(kind) {
            self.advance();
            true
        } else {
            false
        }
    }

    /// Consume `kind` or record "expected X, found Y".
    fn expect(&mut self, kind: &TokenKind, what: &str) -> PResult<Token> {
        if self.check(kind) {
            return Ok(self.advance());
        }
        let t = self.peek().clone();
        self.error_here(&t, what);
        Err(())
    }

    /// Record "expected X, found Y" at the current token.
    fn error_here(&mut self, t: &Token, what: &str) {
        let found = if t.kind == TokenKind::Eof {
            "end of file".to_string()
        } else {
            format!("'{}'", t.lexeme)
        };
        // A missing ';' at the end of line 3 is "found" on line 4.
        // Blame the line of the statement we were in, not the next one.
        let line = match self.pos.checked_sub(1).map(|i| self.tokens[i].line) {
            Some(prev) if prev < t.line => prev,
            _ => t.line,
        };
        self.errors.push(Diagnostic::syntax(
            line,
            format!("expected {what}, found {found}"),
        ));
        self.tree.leaf(ParseNode::error(format!("expected {what}")));
    }

    /// Panic-mode recovery: skip tokens until a likely statement boundary.
    fn synchronize(&mut self) {
        while !self.check(&TokenKind::Eof) {
            if self.matches(&TokenKind::Semicolon) {
                return;
            }
            match self.peek().kind {
                TokenKind::RBrace
                | TokenKind::If
                | TokenKind::While
                | TokenKind::For
                | TokenKind::Return
                | TokenKind::Int
                | TokenKind::Float
                | TokenKind::Char
                | TokenKind::Bool
                | TokenKind::Const => return,
                _ => self.skip_token(),
            }
        }
    }
}
