//! OWNER: Danish
//!
//! Two passes over the tree:
//!   Pass 1: put every function signature (and global var) in the global
//!           scope, so functions can be called before they are defined.
//!   Pass 2: walk each function body and check the rules in LANGUAGE.md
//!           section 4.
//!
//! The actual type rules (what does int + float give?) live in types.rs
//! (Partner). This file decides WHEN to ask them and reports the errors.
//!
//! Checklist:
//!   [x] redeclaration in the same scope
//!   [x] undeclared identifier / undeclared function
//!   [x] assignment to const, const without initializer
//!   [x] arithmetic type rules (int+float -> float, % ints only, no bool/char math)
//!   [x] logical ops need bool, relational need numbers
//!   [x] assignment: float -> int needs a cast
//!   [x] if / while / for condition must be bool
//!   [x] return type matches function, function body ends with return
//!   [x] program has `int main()` with no parameters
//!   [x] global initializers contain no function calls
//!   [x] call: right number of args, each arg type matches

use crate::ast::*;
use crate::diagnostics::Diagnostic;
use crate::symbols::{Symbol, SymbolKind, SymbolTable};
use crate::types;

pub struct SemanticResult {
    pub errors: Vec<Diagnostic>,
    pub symbol_table: String,
}

pub fn analyze(program: &Program) -> SemanticResult {
    let mut a = Analyzer {
        table: SymbolTable::new(),
        errors: Vec::new(),
        current_return: None,
        in_global_init: false,
    };
    a.run(program);
    a.errors.sort_by_key(|e| e.line); // the two passes interleave lines
    SemanticResult {
        errors: a.errors,
        symbol_table: a.table.dump(),
    }
}

struct Analyzer {
    table: SymbolTable,
    errors: Vec<Diagnostic>,
    /// Return type of the function we're inside (for checking `return`).
    current_return: Option<Type>,
    /// Inside a global initializer, where calls are not allowed.
    in_global_init: bool,
}

impl Analyzer {
    fn run(&mut self, program: &Program) {
        // Pass 1: signatures and globals, so order of functions is free.
        for item in &program.items {
            match item {
                Item::Function(f) => self.declare_function(f),
                Item::GlobalVar(v) => {
                    self.in_global_init = true;
                    self.check_var_decl(v);
                    self.in_global_init = false;
                }
            }
        }
        self.check_main(program);

        // Pass 2: function bodies.
        for item in &program.items {
            if let Item::Function(f) = item {
                self.check_function(f);
            }
        }
    }

    // ---------------- declarations ----------------

    fn declare(&mut self, name: &str, kind: SymbolKind, line: usize) {
        let symbol = Symbol {
            name: name.to_string(),
            kind,
            line,
        };
        if let Err(previous) = self.table.declare(symbol) {
            self.error(
                line,
                format!("'{name}' is already declared in this scope (line {previous})"),
            );
        }
    }

    fn declare_function(&mut self, f: &FunctionDecl) {
        let kind = SymbolKind::Function {
            return_type: f.return_type,
            params: f.params.iter().map(|p| p.ty).collect(),
        };
        self.declare(&f.name, kind, f.line);
    }

    fn check_main(&mut self, program: &Program) {
        let main = program.items.iter().find_map(|item| match item {
            Item::Function(f) if f.name == "main" => Some(f),
            _ => None,
        });
        match main {
            None => self.error(1, "program has no 'int main()' function"),
            Some(f) if f.return_type != Type::Int || !f.params.is_empty() => {
                self.error(f.line, "'main' must return 'int' and take no parameters");
            }
            Some(_) => {}
        }
    }

    fn check_function(&mut self, f: &FunctionDecl) {
        self.table.enter_scope(format!("function {}", f.name));
        self.current_return = Some(f.return_type);
        for p in &f.params {
            self.declare(&p.name, SymbolKind::Parameter { ty: p.ty }, p.line);
        }
        // The body shares the parameters' scope, so a local can't reuse a
        // parameter's name.
        for stmt in &f.body.stmts {
            self.check_stmt(stmt);
        }
        if !matches!(f.body.stmts.last(), Some(Stmt::Return { .. })) {
            self.error(
                f.line,
                format!("function '{}' must end with a return statement", f.name),
            );
        }
        self.current_return = None;
        self.table.exit_scope();
    }

    fn check_var_decl(&mut self, v: &VarDecl) {
        // Check the initializer first: in `int x = x;` the right-hand x is
        // not the one being declared.
        match &v.init {
            Some(init) => {
                if let Some(value) = self.type_of(init) {
                    self.check_assignable(v.ty, value, &v.name, v.line);
                }
            }
            None if v.is_const => {
                self.error(v.line, format!("constant '{}' must be initialized", v.name));
            }
            None => {}
        }
        let kind = SymbolKind::Variable {
            ty: v.ty,
            is_const: v.is_const,
        };
        self.declare(&v.name, kind, v.line);
    }

    // ---------------- statements ----------------

    fn check_block(&mut self, b: &Block) {
        self.table.enter_scope(format!("block@{}", b.line));
        for stmt in &b.stmts {
            self.check_stmt(stmt);
        }
        self.table.exit_scope();
    }

    fn check_stmt(&mut self, stmt: &Stmt) {
        match stmt {
            Stmt::VarDecl(v) => self.check_var_decl(v),
            Stmt::Assign { name, value, line } => self.check_assign(name, value, *line),
            Stmt::If {
                cond,
                then_block,
                else_branch,
                ..
            } => {
                self.check_condition(cond, "if");
                self.check_block(then_block);
                if let Some(branch) = else_branch {
                    self.check_stmt(branch);
                }
            }
            Stmt::While { cond, body, .. } => {
                self.check_condition(cond, "while");
                self.check_block(body);
            }
            Stmt::For {
                init,
                cond,
                update,
                body,
                line,
            } => {
                self.table.enter_scope(format!("for@{line}"));
                self.check_stmt(init);
                self.check_condition(cond, "for");
                self.check_stmt(update);
                self.check_block(body);
                self.table.exit_scope();
            }
            Stmt::Return { value, line } => self.check_return(value, *line),
            Stmt::Block(b) => self.check_block(b),
            Stmt::ExprStmt { expr, .. } => {
                self.type_of(expr);
            }
        }
    }

    fn check_assign(&mut self, name: &str, value: &Expr, line: usize) {
        let value = self.type_of(value);
        match self.table.lookup(name).map(|s| s.kind) {
            None => self.error(line, format!("'{name}' is not declared")),
            Some(SymbolKind::Function { .. }) => {
                self.error(line, format!("cannot assign to function '{name}'"));
            }
            Some(SymbolKind::Variable { is_const: true, .. }) => {
                self.error(line, format!("cannot assign to constant '{name}'"));
            }
            Some(SymbolKind::Variable { ty, .. } | SymbolKind::Parameter { ty }) => {
                if let Some(value) = value {
                    self.check_assignable(ty, value, name, line);
                }
            }
        }
    }

    fn check_assignable(&mut self, target: Type, value: Type, name: &str, line: usize) {
        if !types::can_assign(target, value) {
            self.error(
                line,
                format!(
                    "cannot assign '{value}' to '{target}' variable '{name}'{}",
                    cast_hint(value, target)
                ),
            );
        }
    }

    fn check_condition(&mut self, cond: &Expr, statement: &str) {
        if let Some(ty) = self.type_of(cond) {
            if ty != Type::Bool {
                self.error(
                    cond.line,
                    format!("'{statement}' condition must be 'bool', found '{ty}'"),
                );
            }
        }
    }

    fn check_return(&mut self, value: &Expr, line: usize) {
        if let (Some(found), Some(expected)) = (self.type_of(value), self.current_return) {
            if !types::can_assign(expected, found) {
                self.error(
                    line,
                    format!(
                        "cannot return '{found}' from a function returning '{expected}'{}",
                        cast_hint(found, expected)
                    ),
                );
            }
        }
    }

    // ---------------- expressions ----------------

    /// Returns the type of an expression, or None if it already had an error
    /// (None stops one mistake from causing ten follow-up errors).
    fn type_of(&mut self, expr: &Expr) -> Option<Type> {
        let result = match &expr.kind {
            ExprKind::IntLit(_) => Ok(Type::Int),
            ExprKind::FloatLit(_) => Ok(Type::Float),
            ExprKind::CharLit(_) => Ok(Type::Char),
            ExprKind::BoolLit(_) => Ok(Type::Bool),
            ExprKind::Var(name) => match self.table.lookup(name).map(|s| s.kind) {
                Some(SymbolKind::Variable { ty, .. } | SymbolKind::Parameter { ty }) => Ok(ty),
                Some(SymbolKind::Function { .. }) => {
                    Err(format!("function '{name}' cannot be used as a variable"))
                }
                None => Err(format!("'{name}' is not declared")),
            },
            ExprKind::Unary { op, operand } => types::unary_result(*op, self.type_of(operand)?),
            ExprKind::Binary { op, left, right } => {
                // Both sides are visited before `?`, so errors in each show up.
                let (left, right) = (self.type_of(left), self.type_of(right));
                types::binary_result(*op, left?, right?)
            }
            ExprKind::Cast { target, expr } => {
                let from = self.type_of(expr)?;
                if types::can_cast(from, *target) {
                    Ok(*target)
                } else {
                    Err(format!("cannot cast '{from}' to '{target}'"))
                }
            }
            ExprKind::Call { name, args } => return self.type_of_call(name, args, expr.line),
        };
        result.map_err(|msg| self.error(expr.line, msg)).ok()
    }

    fn type_of_call(&mut self, name: &str, args: &[Expr], line: usize) -> Option<Type> {
        if self.in_global_init {
            self.error(
                line,
                format!("global initializer cannot call function '{name}'"),
            );
            return None;
        }
        let arg_types: Vec<Option<Type>> = args.iter().map(|a| self.type_of(a)).collect();
        let (return_type, params) = match self.table.lookup(name).map(|s| s.kind) {
            Some(SymbolKind::Function {
                return_type,
                params,
            }) => (return_type, params),
            Some(_) => {
                self.error(line, format!("'{name}' is not a function"));
                return None;
            }
            None => {
                self.error(line, format!("function '{name}' is not declared"));
                return None;
            }
        };
        if args.len() != params.len() {
            self.error(
                line,
                format!(
                    "function '{name}' expects {} argument(s), found {}",
                    params.len(),
                    args.len()
                ),
            );
            return None;
        }
        let mut ok = true;
        for (i, (found, expected)) in arg_types.iter().zip(params).enumerate() {
            match *found {
                Some(found) if types::can_assign(expected, found) => {}
                Some(found) => {
                    ok = false;
                    self.error(
                        args[i].line,
                        format!(
                            "argument {} of '{name}' must be '{expected}', found '{found}'{}",
                            i + 1,
                            cast_hint(found, expected)
                        ),
                    );
                }
                None => ok = false,
            }
        }
        ok.then_some(return_type)
    }

    fn error(&mut self, line: usize, msg: impl Into<String>) {
        self.errors.push(Diagnostic::semantic(line, msg));
    }
}

/// " (use a cast: (int) ...)" when a cast would fix the mismatch.
fn cast_hint(from: Type, to: Type) -> String {
    if types::can_cast(from, to) {
        format!(" (use a cast: ({to}) ...)")
    } else {
        String::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn analyze_source(src: &str) -> SemanticResult {
        let (tokens, lex) = crate::lexer::tokenize(src);
        let parsed = crate::parser::parse(tokens);
        assert!(lex.is_empty() && parsed.errors.is_empty(), "{src}");
        analyze(&parsed.program)
    }

    /// Messages for `body` placed inside main, after `int f(int n)` and
    /// the global `float g`.
    fn errors_in_main(body: &str) -> Vec<String> {
        errors(&format!(
            "float g; int f(int n) {{ return n; }} int main() {{ {body} return 0; }}"
        ))
    }

    fn errors(src: &str) -> Vec<String> {
        analyze_source(src)
            .errors
            .into_iter()
            .map(|e| e.message)
            .collect()
    }

    #[track_caller]
    fn one_error(body: &str, expected: &str) {
        let found = errors_in_main(body);
        assert_eq!(found.len(), 1, "{found:?}");
        assert!(found[0].contains(expected), "{found:?}");
    }

    #[test]
    fn accepted_programs() {
        for body in [
            "int x = 1; { int x = 2; }",
            "float y = 1; y = f(2);",
            "int x = (int) 2.5; char c = (char) x;",
            "for (int i = 0; i < 3; i = i + 1) { int i = 5; }",
            "f(1);",
            "g = 1;",
            "bool b = !(1 < 2.5) || 'a' == 'b';",
        ] {
            assert!(errors_in_main(body).is_empty(), "{body}");
        }
    }

    #[test]
    fn declarations_and_scope() {
        one_error("int x; float x;", "already declared");
        one_error("int x = x;", "'x' is not declared");
        one_error("{ int x; } x = 1;", "'x' is not declared");
        one_error("const int C;", "must be initialized");
        one_error("const int C = 1; C = 2;", "constant 'C'");
    }

    #[test]
    fn functions_and_variables_are_not_interchangeable() {
        one_error("int x = f;", "cannot be used as a variable");
        one_error("f = 1;", "cannot assign to function");
        one_error("int x = 1; x(2);", "'x' is not a function");
    }

    #[test]
    fn calls() {
        one_error("f();", "expects 1 argument(s), found 0");
        one_error("f(2.5);", "argument 1 of 'f' must be 'int', found 'float'");
        one_error("h(1);", "function 'h' is not declared");
    }

    #[test]
    fn conditions_must_be_bool() {
        one_error("if (1) { }", "'if' condition");
        one_error("while (2.5) { }", "'while' condition");
        one_error("for (int i = 0; i; i = i + 1) { }", "'for' condition");
    }

    #[test]
    fn narrowing_needs_a_cast() {
        one_error("int x = 2.5;", "use a cast: (int)");
        one_error("return 2.5;", "cannot return 'float'");
        one_error("bool b = 1;", "cannot assign 'int' to 'bool' variable 'b'");
        one_error("int x = (int) true;", "cannot cast");
    }

    #[test]
    fn one_mistake_is_one_message() {
        one_error("int x = f((nope + 1) * 2) - 3;", "'nope' is not declared");
    }

    #[test]
    fn program_rules() {
        assert_eq!(errors("int x;").len(), 1); // no main
        assert_eq!(errors("float main() { return 0; }").len(), 1);
        assert_eq!(errors("int main(int a) { return a; }").len(), 1);
        assert_eq!(errors("int main() { int x = 1; }").len(), 1); // no return
        assert_eq!(
            errors("int main() { return 0; } int main() { return 1; }").len(),
            1
        );
        assert_eq!(
            errors("int f(int a) { int a = 1; return a; } int main() { return 0; }").len(),
            1
        );
    }

    #[test]
    fn calls_before_definition_are_fine_but_not_in_globals() {
        assert!(errors("int main() { return f(); } int f() { return 1; }").is_empty());
        assert_eq!(
            errors("int f() { return 1; } int g = f(); int main() { return g; }").len(),
            1
        );
        assert_eq!(
            errors("int a = b; int b = 1; int main() { return a; }").len(),
            1
        );
    }
}
