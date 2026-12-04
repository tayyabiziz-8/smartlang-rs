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
                    // Items only start with a type or 'const'. Drop the rest
                    // of the broken one quietly instead of reporting it
                    // token by token.
                    while !self.at_var_decl() && !self.check(&TokenKind::Eof) {
                        self.skip_token();
                    }
                }
            }
        }
        self.tree.leaf(ParseNode::terminal("EOF"));
        Program { items }
    }

    // item -> function | var_decl
    fn parse_item(&mut self) -> PResult<Item> {
        if !self.at_var_decl() {
            return self.error_at_start("a declaration");
        }
        // Only a function has '(' after `type IDENT`.
        let is_function = self.peek().kind.is_type_keyword()
            && matches!(self.peek_ahead(1).kind, TokenKind::Ident(_))
            && self.peek_ahead(2).kind == TokenKind::LParen;

        let mark = self.tree.begin("item");
        let item = if is_function {
            Item::Function(self.parse_function()?)
        } else {
            Item::GlobalVar(self.parse_var_decl()?)
        };
        self.tree.end(mark);
        Ok(item)
    }

    // function -> type IDENT "(" params? ")" block
    fn parse_function(&mut self) -> PResult<FunctionDecl> {
        let mark = self.tree.begin("function");
        let return_type = self.parse_type()?;
        let (name, line) = self.parse_ident()?;
        let header = self.tree.mark();
        let params = match self.parse_param_list() {
            Ok(params) => params,
            Err(()) => {
                self.recover_to_block(header)?;
                Vec::new()
            }
        };
        let body = self.parse_block()?;
        self.tree.end(mark);
        Ok(FunctionDecl {
            return_type,
            name,
            params,
            body,
            line,
        })
    }

    // "(" params? ")"
    fn parse_param_list(&mut self) -> PResult<Vec<Param>> {
        self.expect(&TokenKind::LParen, "'('")?;
        let params = if self.check(&TokenKind::RParen) {
            Vec::new()
        } else {
            self.parse_params()?
        };
        self.expect(&TokenKind::RParen, "')'")?;
        Ok(params)
    }

    // params -> param ("," param)*
    fn parse_params(&mut self) -> PResult<Vec<Param>> {
        let mark = self.tree.begin("params");
        let mut params = vec![self.parse_param()?];
        while self.matches(&TokenKind::Comma) {
            params.push(self.parse_param()?);
        }
        self.tree.end(mark);
        Ok(params)
    }

    // param -> type IDENT
    fn parse_param(&mut self) -> PResult<Param> {
        let mark = self.tree.begin("param");
        let ty = self.parse_type()?;
        let (name, line) = self.parse_ident()?;
        self.tree.end(mark);
        Ok(Param { ty, name, line })
    }

    // type -> "int" | "float" | "char" | "bool"
    fn parse_type(&mut self) -> PResult<Type> {
        let mark = self.tree.begin("type");
        let ty = match self.peek().kind {
            TokenKind::Int => Type::Int,
            TokenKind::Float => Type::Float,
            TokenKind::Char => Type::Char,
            TokenKind::Bool => Type::Bool,
            _ => return self.error_here("a type"),
        };
        self.advance();
        self.tree.end(mark);
        Ok(ty)
    }

    // block -> "{" stmt* "}"
    fn parse_block(&mut self) -> PResult<Block> {
        let mark = self.tree.begin("block");
        let line = self.peek().line;
        self.expect(&TokenKind::LBrace, "'{'")?;
        let mut stmts = Vec::new();
        while !self.check(&TokenKind::RBrace) && !self.check(&TokenKind::Eof) {
            let start = self.pos;
            let inner = self.tree.mark();
            match self.parse_stmt() {
                Ok(stmt) => stmts.push(stmt),
                Err(()) => {
                    self.tree.end(inner);
                    self.synchronize();
                    if self.pos == start {
                        self.skip_token();
                    }
                }
            }
        }
        self.expect(&TokenKind::RBrace, "'}'")?;
        self.tree.end(mark);
        Ok(Block { stmts, line })
    }

    // stmt -> var_decl | assign ";" | call ";" | if_stmt | while_stmt
    //       | for_stmt | return_stmt | block
    fn parse_stmt(&mut self) -> PResult<Stmt> {
        let mark = self.tree.begin("stmt");
        let stmt = match self.peek().kind {
            _ if self.at_var_decl() => Stmt::VarDecl(self.parse_var_decl()?),
            TokenKind::Ident(_) => {
                let stmt = if self.peek_ahead(1).kind == TokenKind::LParen {
                    let expr = self.parse_call()?;
                    Stmt::ExprStmt {
                        line: expr.line,
                        expr,
                    }
                } else {
                    self.parse_assign()?
                };
                self.expect(&TokenKind::Semicolon, "';'")?;
                stmt
            }
            TokenKind::If => self.parse_if()?,
            TokenKind::While => self.parse_while()?,
            TokenKind::For => self.parse_for()?,
            TokenKind::Return => self.parse_return()?,
            TokenKind::LBrace => Stmt::Block(self.parse_block()?),
            _ => return self.error_at_start("a statement"),
        };
        self.tree.end(mark);
        Ok(stmt)
    }

    // var_decl -> "const"? type IDENT ("=" expr)? ";"
    fn parse_var_decl(&mut self) -> PResult<VarDecl> {
        let mark = self.tree.begin("var_decl");
        let is_const = self.matches(&TokenKind::Const);
        let ty = self.parse_type()?;
        let (name, line) = self.parse_ident()?;
        let init = if self.matches(&TokenKind::Assign) {
            Some(self.parse_expr()?)
        } else {
            None
        };
        self.expect(&TokenKind::Semicolon, "';'")?;
        self.tree.end(mark);
        Ok(VarDecl {
            is_const,
            ty,
            name,
            init,
            line,
        })
    }

    // assign -> IDENT "=" expr
    fn parse_assign(&mut self) -> PResult<Stmt> {
        let mark = self.tree.begin("assign");
        let (name, line) = self.parse_ident()?;
        self.expect(&TokenKind::Assign, "'='")?;
        let value = self.parse_expr()?;
        self.tree.end(mark);
        Ok(Stmt::Assign { name, value, line })
    }

    // if_stmt -> "if" "(" expr ")" block ("else" (if_stmt | block))?
    fn parse_if(&mut self) -> PResult<Stmt> {
        let mark = self.tree.begin("if_stmt");
        let line = self.advance().line; // 'if'
        let cond = self.parse_condition()?;
        let then_block = self.parse_block()?;
        let else_branch = if !self.matches(&TokenKind::Else) {
            None
        } else if self.check(&TokenKind::If) {
            Some(Box::new(self.parse_if()?))
        } else {
            Some(Box::new(Stmt::Block(self.parse_block()?)))
        };
        self.tree.end(mark);
        Ok(Stmt::If {
            cond,
            then_block,
            else_branch,
            line,
        })
    }

    // while_stmt -> "while" "(" expr ")" block
    fn parse_while(&mut self) -> PResult<Stmt> {
        let mark = self.tree.begin("while_stmt");
        let line = self.advance().line; // 'while'
        let cond = self.parse_condition()?;
        let body = self.parse_block()?;
        self.tree.end(mark);
        Ok(Stmt::While { cond, body, line })
    }

    // "(" expr ")" of an if or while
    fn parse_condition(&mut self) -> PResult<Expr> {
        let header = self.tree.mark();
        match self.parse_paren_expr() {
            Ok(cond) => Ok(cond),
            Err(()) => {
                let line = self.peek().line;
                self.recover_to_block(header)?;
                Ok(placeholder(line))
            }
        }
    }

    fn parse_paren_expr(&mut self) -> PResult<Expr> {
        self.expect(&TokenKind::LParen, "'('")?;
        let expr = self.parse_expr()?;
        self.expect(&TokenKind::RParen, "')'")?;
        Ok(expr)
    }

    // for_stmt -> "for" "(" for_init ";" expr ";" assign ")" block
    fn parse_for(&mut self) -> PResult<Stmt> {
        let mark = self.tree.begin("for_stmt");
        let line = self.advance().line; // 'for'
        let header = self.tree.mark();
        let (init, cond, update) = match self.parse_for_header() {
            Ok(parts) => parts,
            Err(()) => {
                self.recover_to_block(header)?;
                let empty = || {
                    Stmt::Block(Block {
                        stmts: vec![],
                        line,
                    })
                };
                (empty(), placeholder(line), empty())
            }
        };
        let body = self.parse_block()?;
        self.tree.end(mark);
        Ok(Stmt::For {
            init: Box::new(init),
            cond,
            update: Box::new(update),
            body,
            line,
        })
    }

    // "(" for_init ";" expr ";" assign ")"
    fn parse_for_header(&mut self) -> PResult<(Stmt, Expr, Stmt)> {
        self.expect(&TokenKind::LParen, "'('")?;
        let init = self.parse_for_init()?;
        self.expect(&TokenKind::Semicolon, "';'")?;
        let cond = self.parse_expr()?;
        self.expect(&TokenKind::Semicolon, "';'")?;
        let update = self.parse_assign()?;
        self.expect(&TokenKind::RParen, "')'")?;
        Ok((init, cond, update))
    }

    // for_init -> type IDENT "=" expr | assign
    fn parse_for_init(&mut self) -> PResult<Stmt> {
        let mark = self.tree.begin("for_init");
        let init = if self.peek().kind.is_type_keyword() {
            let ty = self.parse_type()?;
            let (name, line) = self.parse_ident()?;
            self.expect(&TokenKind::Assign, "'='")?;
            Stmt::VarDecl(VarDecl {
                is_const: false,
                ty,
                name,
                init: Some(self.parse_expr()?),
                line,
            })
        } else {
            self.parse_assign()?
        };
        self.tree.end(mark);
        Ok(init)
    }

    // return_stmt -> "return" expr ";"
    fn parse_return(&mut self) -> PResult<Stmt> {
        let mark = self.tree.begin("return_stmt");
        let line = self.advance().line; // 'return'
        let value = self.parse_expr()?;
        self.expect(&TokenKind::Semicolon, "';'")?;
        self.tree.end(mark);
        Ok(Stmt::Return { value, line })
    }

    // expr -> or_expr
    fn parse_expr(&mut self) -> PResult<Expr> {
        let mark = self.tree.begin("expr");
        let expr = self.parse_or()?;
        self.tree.end(mark);
        Ok(expr)
    }

    // or_expr -> and_expr ("||" and_expr)*
    fn parse_or(&mut self) -> PResult<Expr> {
        self.parse_binary("or_expr", or_op, Self::parse_and)
    }

    // and_expr -> eq_expr ("&&" eq_expr)*
    fn parse_and(&mut self) -> PResult<Expr> {
        self.parse_binary("and_expr", and_op, Self::parse_equality)
    }

    // eq_expr -> rel_expr (("==" | "!=") rel_expr)*
    fn parse_equality(&mut self) -> PResult<Expr> {
        self.parse_binary("eq_expr", eq_op, Self::parse_relational)
    }

    // rel_expr -> add_expr (("<" | ">" | "<=" | ">=") add_expr)*
    fn parse_relational(&mut self) -> PResult<Expr> {
        self.parse_binary("rel_expr", rel_op, Self::parse_additive)
    }

    // add_expr -> mul_expr (("+" | "-") mul_expr)*
    fn parse_additive(&mut self) -> PResult<Expr> {
        self.parse_binary("add_expr", add_op, Self::parse_multiplicative)
    }

    // mul_expr -> unary (("*" | "/" | "%") unary)*
    fn parse_multiplicative(&mut self) -> PResult<Expr> {
        self.parse_binary("mul_expr", mul_op, Self::parse_unary)
    }

    /// One binary precedence level: `next (op next)*`. Folding into `left`
    /// as we go is what makes every operator left-associative.
    fn parse_binary(
        &mut self,
        rule: &str,
        op_of: fn(&TokenKind) -> Option<BinaryOp>,
        next: fn(&mut Self) -> PResult<Expr>,
    ) -> PResult<Expr> {
        let mark = self.tree.begin(rule);
        let mut left = next(self)?;
        while let Some(op) = op_of(&self.peek().kind) {
            let line = self.advance().line;
            let right = next(self)?;
            left = Expr {
                kind: ExprKind::Binary {
                    op,
                    left: Box::new(left),
                    right: Box::new(right),
                },
                line,
            };
        }
        self.tree.end(mark);
        Ok(left)
    }

    // unary -> ("!" | "-") unary | "(" type ")" unary | primary
    fn parse_unary(&mut self) -> PResult<Expr> {
        let mark = self.tree.begin("unary");
        let line = self.peek().line;
        let op = match self.peek().kind {
            TokenKind::Not => Some(UnaryOp::Not),
            TokenKind::Minus => Some(UnaryOp::Neg),
            _ => None,
        };
        let is_cast = self.check(&TokenKind::LParen) && self.peek_ahead(1).kind.is_type_keyword();

        let expr = if let Some(op) = op {
            self.advance();
            let operand = Box::new(self.parse_unary()?);
            Expr {
                kind: ExprKind::Unary { op, operand },
                line,
            }
        } else if is_cast {
            self.advance(); // '('
            let target = self.parse_type()?;
            self.expect(&TokenKind::RParen, "')'")?;
            let expr = Box::new(self.parse_unary()?);
            Expr {
                kind: ExprKind::Cast { target, expr },
                line,
            }
        } else {
            self.parse_primary()?
        };
        self.tree.end(mark);
        Ok(expr)
    }

    // primary -> INT_LIT | FLOAT_LIT | CHAR_LIT | "true" | "false"
    //          | call | IDENT | "(" expr ")"
    fn parse_primary(&mut self) -> PResult<Expr> {
        let mark = self.tree.begin("primary");
        let t = self.peek().clone();
        let kind = match t.kind {
            TokenKind::IntLit(v) => ExprKind::IntLit(v),
            TokenKind::FloatLit(v) => ExprKind::FloatLit(v),
            TokenKind::CharLit(v) => ExprKind::CharLit(v),
            TokenKind::True => ExprKind::BoolLit(true),
            TokenKind::False => ExprKind::BoolLit(false),
            TokenKind::Ident(_) if self.peek_ahead(1).kind == TokenKind::LParen => {
                let call = self.parse_call()?;
                self.tree.end(mark);
                return Ok(call);
            }
            TokenKind::Ident(name) => ExprKind::Var(name),
            TokenKind::LParen => {
                let inner = self.parse_paren_expr()?;
                self.tree.end(mark);
                return Ok(inner);
            }
            _ => return self.error_here("an expression"),
        };
        self.advance();
        self.tree.end(mark);
        Ok(Expr { kind, line: t.line })
    }

    // call -> IDENT "(" args? ")"
    fn parse_call(&mut self) -> PResult<Expr> {
        let mark = self.tree.begin("call");
        let (name, line) = self.parse_ident()?;
        self.expect(&TokenKind::LParen, "'('")?;
        let args = if self.check(&TokenKind::RParen) {
            Vec::new()
        } else {
            self.parse_args()?
        };
        self.expect(&TokenKind::RParen, "')'")?;
        self.tree.end(mark);
        Ok(Expr {
            kind: ExprKind::Call { name, args },
            line,
        })
    }

    // args -> expr ("," expr)*
    fn parse_args(&mut self) -> PResult<Vec<Expr>> {
        let mark = self.tree.begin("args");
        let mut args = vec![self.parse_expr()?];
        while self.matches(&TokenKind::Comma) {
            args.push(self.parse_expr()?);
        }
        self.tree.end(mark);
        Ok(args)
    }

    fn parse_ident(&mut self) -> PResult<(String, usize)> {
        let t = self.expect(&TokenKind::Ident(String::new()), "an identifier")?;
        Ok((t.lexeme, t.line))
    }

    /// Does a declaration start here? (`const` or a type keyword)
    fn at_var_decl(&self) -> bool {
        self.peek().kind == TokenKind::Const || self.peek().kind.is_type_keyword()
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
        self.error_here(what)
    }

    /// Record "expected X, found Y" in the middle of a rule.
    fn error_here<T>(&mut self, what: &str) -> PResult<T> {
        // A missing ';' at the end of line 3 is "found" on line 4.
        // Blame the line of the statement we were in, not the next one.
        let found_line = self.peek().line;
        let line = match self.pos.checked_sub(1).map(|i| self.tokens[i].line) {
            Some(prev) if prev < found_line => prev,
            _ => found_line,
        };
        self.error_on(line, what)
    }

    /// Record "expected X, found Y" where a new item or statement should
    /// start. Nothing before it is unfinished, so blame this token's line.
    fn error_at_start<T>(&mut self, what: &str) -> PResult<T> {
        self.error_on(self.peek().line, what)
    }

    fn error_on<T>(&mut self, line: usize, what: &str) -> PResult<T> {
        let found = match self.peek().kind {
            TokenKind::Eof => "end of file".to_string(),
            _ => format!("'{}'", self.peek().lexeme),
        };
        self.errors.push(Diagnostic::syntax(
            line,
            format!("expected {what}, found {found}"),
        ));
        self.tree.leaf(ParseNode::error(format!("expected {what}")));
        Err(())
    }

    /// Recover from a broken `( ... )` header: skip to the `{` of its block so
    /// the body (and any `else`) is still parsed. Err if there is no block.
    fn recover_to_block(&mut self, mark: usize) -> PResult<()> {
        self.tree.end(mark);
        loop {
            match self.peek().kind {
                TokenKind::LBrace => return Ok(()),
                TokenKind::RBrace
                | TokenKind::If
                | TokenKind::While
                | TokenKind::For
                | TokenKind::Return
                | TokenKind::Const
                | TokenKind::Eof => return Err(()),
                _ => self.skip_token(),
            }
        }
    }

    /// Panic-mode recovery: skip tokens until a likely statement boundary.
    fn synchronize(&mut self) {
        while !self.check(&TokenKind::Eof) {
            if self.matches(&TokenKind::Semicolon) {
                return;
            }
            match self.peek().kind {
                TokenKind::RBrace
                | TokenKind::LBrace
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

/// Stands in for a condition that failed to parse. Never analyzed: the
/// pipeline stops before the semantic phase when there are syntax errors.
fn placeholder(line: usize) -> Expr {
    Expr {
        kind: ExprKind::BoolLit(true),
        line,
    }
}

fn or_op(t: &TokenKind) -> Option<BinaryOp> {
    (*t == TokenKind::OrOr).then_some(BinaryOp::Or)
}

fn and_op(t: &TokenKind) -> Option<BinaryOp> {
    (*t == TokenKind::AndAnd).then_some(BinaryOp::And)
}

fn eq_op(t: &TokenKind) -> Option<BinaryOp> {
    Some(match t {
        TokenKind::Eq => BinaryOp::Eq,
        TokenKind::NotEq => BinaryOp::NotEq,
        _ => return None,
    })
}

fn rel_op(t: &TokenKind) -> Option<BinaryOp> {
    Some(match t {
        TokenKind::Lt => BinaryOp::Lt,
        TokenKind::Gt => BinaryOp::Gt,
        TokenKind::LtEq => BinaryOp::LtEq,
        TokenKind::GtEq => BinaryOp::GtEq,
        _ => return None,
    })
}

fn add_op(t: &TokenKind) -> Option<BinaryOp> {
    Some(match t {
        TokenKind::Plus => BinaryOp::Add,
        TokenKind::Minus => BinaryOp::Sub,
        _ => return None,
    })
}

fn mul_op(t: &TokenKind) -> Option<BinaryOp> {
    Some(match t {
        TokenKind::Star => BinaryOp::Mul,
        TokenKind::Slash => BinaryOp::Div,
        TokenKind::Percent => BinaryOp::Mod,
        _ => return None,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn parse_source(src: &str) -> ParseOutput {
        let (tokens, errors) = crate::lexer::tokenize(src);
        assert!(errors.is_empty(), "{errors:?}");
        parse(tokens)
    }

    /// Lines of the syntax errors in `src`.
    fn error_lines(src: &str) -> Vec<usize> {
        parse_source(src).errors.iter().map(|e| e.line).collect()
    }

    /// Fully parenthesised form of an expression, to see its shape.
    fn shape(expr: &str) -> String {
        fn show(e: &Expr) -> String {
            match &e.kind {
                ExprKind::IntLit(v) => v.to_string(),
                ExprKind::Var(name) => name.clone(),
                ExprKind::Unary { op, operand } => format!("({}{})", op.symbol(), show(operand)),
                ExprKind::Binary { op, left, right } => {
                    format!("({} {} {})", show(left), op.symbol(), show(right))
                }
                ExprKind::Cast { target, expr } => format!("(({target}) {})", show(expr)),
                ExprKind::Call { name, args } => {
                    let args: Vec<_> = args.iter().map(show).collect();
                    format!("{name}({})", args.join(", "))
                }
                other => format!("{other:?}"),
            }
        }
        let out = parse_source(&format!("int x = {expr};"));
        assert!(out.errors.is_empty(), "{:?}", out.errors);
        match &out.program.items[0] {
            Item::GlobalVar(v) => show(v.init.as_ref().unwrap()),
            _ => panic!("not a variable"),
        }
    }

    #[test]
    fn precedence_and_associativity() {
        assert_eq!(shape("1 + 2 * 3"), "(1 + (2 * 3))");
        assert_eq!(shape("1 - 2 - 3"), "((1 - 2) - 3)");
        assert_eq!(shape("(1 + 2) * 3"), "((1 + 2) * 3)");
        assert_eq!(
            shape("a || b && c == d < e"),
            "(a || (b && (c == (d < e))))"
        );
        assert_eq!(shape("!a && -b > 0"), "((!a) && ((-b) > 0))");
    }

    #[test]
    fn cast_binds_tighter_than_division() {
        assert_eq!(shape("(float) a / b"), "(((float) a) / b)");
        assert_eq!(shape("(a) / b"), "(a / b)");
    }

    #[test]
    fn calls_with_and_without_arguments() {
        assert_eq!(shape("f() + g(1, h(2))"), "(f() + g(1, h(2)))");
    }

    #[test]
    fn functions_and_globals_are_told_apart() {
        let out = parse_source("int x; int f(int a) { return a; } const int C = 1;");
        assert!(out.errors.is_empty());
        assert!(matches!(
            out.program.items[..],
            [Item::GlobalVar(_), Item::Function(_), Item::GlobalVar(_)]
        ));
    }

    #[test]
    fn else_if_chain() {
        let out = parse_source(
            "int f() { if (a) { x = 1; } else if (b) { x = 2; } else { x = 3; } return 0; }",
        );
        assert!(out.errors.is_empty(), "{:?}", out.errors);
    }

    #[test]
    fn every_token_becomes_a_leaf() {
        let src = "int f(int a) { for (int i = 0; i < a; i = i + 1) { g(i); } return -a; }";
        fn leaves(n: &ParseNode) -> usize {
            match n.is_terminal {
                true => 1,
                false => n.children.iter().map(leaves).sum(),
            }
        }
        let tokens = crate::lexer::tokenize(src).0.len(); // includes EOF
        assert_eq!(leaves(&parse_source(src).tree), tokens);
    }

    #[test]
    fn missing_semicolon_blames_its_own_line() {
        assert_eq!(error_lines("int main() {\n int a = 5\n return a;\n}"), [2]);
    }

    #[test]
    fn stray_token_blames_its_own_line() {
        assert_eq!(error_lines("int main() {\n return 0;\n}\n}"), [4]);
        assert_eq!(
            error_lines("int main() {\n int a;\n 5;\n return 0;\n}"),
            [3]
        );
    }

    #[test]
    fn broken_headers_still_parse_their_bodies() {
        // One error for the header, one for the mistake inside the body.
        for header in [
            "if (a > )",
            "if a > b)",
            "while (a",
            "for (int i = 0 i < 3; i = i + 1)",
            "for (;;)",
        ] {
            let src = format!("int main() {{\n {header} {{\n x = ;\n }}\n return 0;\n}}");
            assert_eq!(error_lines(&src), [2, 3], "{header}");
        }
        assert_eq!(
            error_lines("int f(int a int b) {\n x = ;\n return 0;\n}"),
            [1, 2]
        );
    }

    #[test]
    fn broken_if_does_not_orphan_its_else() {
        assert_eq!(
            error_lines("int f() {\n if (a >) { x = 1; } else { x = 2; }\n return 0;\n}"),
            [2]
        );
    }

    #[test]
    fn missing_closing_brace_is_one_error() {
        assert_eq!(error_lines("int main() {\n return 0;\n"), [2]);
    }

    #[test]
    fn recovery_always_terminates() {
        for src in [
            "",
            ")",
            "}}}",
            "int",
            "int f(",
            "int f() {",
            "{{{",
            "else else",
            "= ; = ;",
        ] {
            parse_source(src);
        }
    }
}
