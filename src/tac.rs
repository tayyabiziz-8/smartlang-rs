//! OWNER: Partner
//!
//! Tree -> three-address code. Only runs when there are zero errors.
//! Format examples are in LANGUAGE.md section 6.

use crate::ast::*;
use std::collections::HashSet;

pub fn generate(program: &Program) -> Vec<String> {
    let mut g = TacGen::default();
    g.scopes.push(HashSet::new()); // global scope
    for item in &program.items {
        match item {
            Item::Function(f) => g.reserve_function(f),
            Item::GlobalVar(v) => {
                g.used_names.insert(v.name.clone());
                g.declare(&v.name);
            }
        }
    }

    // Globals are initialized before any function runs.
    for item in &program.items {
        if let Item::GlobalVar(VarDecl {
            name,
            init: Some(init),
            ..
        }) = item
        {
            let value = g.gen_expr(init);
            g.emit(format!("{name} = {value}"));
        }
    }
    for item in &program.items {
        if let Item::Function(f) = item {
            g.gen_function(f);
        }
    }
    g.code
}

#[derive(Default)]
struct TacGen {
    code: Vec<String>,
    temp_count: usize,
    label_count: usize,
    /// Every name the program declares, so temps and labels avoid them.
    used_names: HashSet<String>,
    /// Names declared in each open scope, innermost last.
    scopes: Vec<HashSet<String>>,
}

impl TacGen {
    /// t1, t2, t3, ...
    fn new_temp(&mut self) -> String {
        loop {
            self.temp_count += 1;
            let name = format!("t{}", self.temp_count);
            if !self.used_names.contains(&name) {
                return name;
            }
        }
    }

    /// L1, L2, L3, ...
    fn new_label(&mut self) -> String {
        loop {
            self.label_count += 1;
            let name = format!("L{}", self.label_count);
            if !self.used_names.contains(&name) {
                return name;
            }
        }
    }

    fn emit(&mut self, instr: impl Into<String>) {
        self.code.push(format!("    {}", instr.into()));
    }

    fn emit_label(&mut self, label: &str) {
        self.code.push(format!("{label}:"));
    }

    // ---------------- names ----------------

    fn reserve_function(&mut self, f: &FunctionDecl) {
        self.used_names.insert(f.name.clone());
        for p in &f.params {
            self.used_names.insert(p.name.clone());
        }
        self.reserve_block(&f.body);
    }

    fn reserve_block(&mut self, b: &Block) {
        for s in &b.stmts {
            self.reserve_stmt(s);
        }
    }

    fn reserve_stmt(&mut self, s: &Stmt) {
        match s {
            Stmt::VarDecl(v) => {
                self.used_names.insert(v.name.clone());
            }
            Stmt::If {
                then_block,
                else_branch,
                ..
            } => {
                self.reserve_block(then_block);
                if let Some(branch) = else_branch {
                    self.reserve_stmt(branch);
                }
            }
            Stmt::While { body, .. } => self.reserve_block(body),
            Stmt::For { init, body, .. } => {
                self.reserve_stmt(init);
                self.reserve_block(body);
            }
            Stmt::Block(b) => self.reserve_block(b),
            Stmt::Assign { .. } | Stmt::Return { .. } | Stmt::ExprStmt { .. } => {}
        }
    }

    fn declare(&mut self, name: &str) {
        if let Some(scope) = self.scopes.last_mut() {
            scope.insert(name.to_string());
        }
    }

    /// The TAC name of a visible variable. TAC has no scopes, so a variable
    /// that shadows n outer ones is called `name.n` ('.' can't appear in a
    /// SmartLang identifier, so this never clashes).
    fn resolve(&self, name: &str) -> String {
        let declared = self.scopes.iter().filter(|s| s.contains(name)).count();
        match declared {
            0 | 1 => name.to_string(),
            n => format!("{name}.{}", n - 1),
        }
    }

    // ---------------- statements ----------------

    fn gen_function(&mut self, f: &FunctionDecl) {
        self.emit_label(&f.name);
        self.scopes.push(HashSet::new());
        for p in &f.params {
            self.declare(&p.name);
        }
        for s in &f.body.stmts {
            self.gen_stmt(s);
        }
        self.scopes.pop();
    }

    fn gen_block(&mut self, b: &Block) {
        self.scopes.push(HashSet::new());
        for s in &b.stmts {
            self.gen_stmt(s);
        }
        self.scopes.pop();
    }

    fn gen_stmt(&mut self, s: &Stmt) {
        match s {
            Stmt::VarDecl(v) => {
                // Value first: in `int x = x;` the right-hand x is the outer one.
                let value = v.init.as_ref().map(|e| self.gen_expr(e));
                self.declare(&v.name);
                if let Some(value) = value {
                    let target = self.resolve(&v.name);
                    self.emit(format!("{target} = {value}"));
                }
            }
            Stmt::Assign { name, value, .. } => {
                let value = self.gen_expr(value);
                let target = self.resolve(name);
                self.emit(format!("{target} = {value}"));
            }
            Stmt::If {
                cond,
                then_block,
                else_branch,
                ..
            } => self.gen_if(cond, then_block, else_branch.as_deref()),
            Stmt::While { cond, body, .. } => {
                let (start, end) = (self.new_label(), self.new_label());
                self.emit_label(&start);
                let cond = self.gen_expr(cond);
                self.emit(format!("ifFalse {cond} goto {end}"));
                self.gen_block(body);
                self.emit(format!("goto {start}"));
                self.emit_label(&end);
            }
            Stmt::For {
                init,
                cond,
                update,
                body,
                ..
            } => {
                let (start, end) = (self.new_label(), self.new_label());
                self.scopes.push(HashSet::new());
                self.gen_stmt(init);
                self.emit_label(&start);
                let cond = self.gen_expr(cond);
                self.emit(format!("ifFalse {cond} goto {end}"));
                self.gen_block(body);
                self.gen_stmt(update);
                self.emit(format!("goto {start}"));
                self.emit_label(&end);
                self.scopes.pop();
            }
            Stmt::Return { value, .. } => {
                let value = self.gen_expr(value);
                self.emit(format!("return {value}"));
            }
            Stmt::Block(b) => self.gen_block(b),
            Stmt::ExprStmt { expr, .. } => {
                self.gen_expr(expr);
            }
        }
    }

    fn gen_if(&mut self, cond: &Expr, then_block: &Block, else_branch: Option<&Stmt>) {
        let cond = self.gen_expr(cond);
        let after_then = self.new_label();
        self.emit(format!("ifFalse {cond} goto {after_then}"));
        self.gen_block(then_block);
        match else_branch {
            None => self.emit_label(&after_then),
            Some(branch) => {
                let end = self.new_label();
                self.emit(format!("goto {end}"));
                self.emit_label(&after_then);
                self.gen_stmt(branch);
                self.emit_label(&end);
            }
        }
    }

    // ---------------- expressions ----------------

    /// Emits code for `e`; returns the temp, variable or literal holding it.
    fn gen_expr(&mut self, e: &Expr) -> String {
        match &e.kind {
            ExprKind::IntLit(v) => v.to_string(),
            // {:?} keeps the ".0" that marks a float and the quotes of a char.
            ExprKind::FloatLit(v) => format!("{v:?}"),
            ExprKind::CharLit(c) => format!("{c:?}"),
            ExprKind::BoolLit(b) => b.to_string(),
            ExprKind::Var(name) => self.resolve(name),
            ExprKind::Unary { op, operand } => {
                let operand = self.gen_expr(operand);
                self.emit_temp(format!("{}{operand}", op.symbol()))
            }
            ExprKind::Binary { op, left, right } => {
                let left = self.gen_expr(left);
                let right = self.gen_expr(right);
                self.emit_temp(format!("{left} {} {right}", op.symbol()))
            }
            ExprKind::Cast { target, expr } => {
                let value = self.gen_expr(expr);
                self.emit_temp(format!("({target}) {value}"))
            }
            ExprKind::Call { name, args } => {
                // All arguments first, so a nested call's params don't mix in.
                let values: Vec<String> = args.iter().map(|a| self.gen_expr(a)).collect();
                for v in &values {
                    self.emit(format!("param {v}"));
                }
                self.emit_temp(format!("call {name}, {}", values.len()))
            }
        }
    }

    /// Emits `tN = value` and returns `tN`.
    fn emit_temp(&mut self, value: String) -> String {
        let temp = self.new_temp();
        self.emit(format!("{temp} = {value}"));
        temp
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tac(src: &str) -> String {
        let (tokens, lex) = crate::lexer::tokenize(src);
        let parsed = crate::parser::parse(tokens);
        assert!(lex.is_empty() && parsed.errors.is_empty());
        let sem = crate::semantic::analyze(&parsed.program);
        assert!(sem.errors.is_empty(), "{:?}", sem.errors);
        let code: Vec<String> = generate(&parsed.program)
            .iter()
            .map(|l| l.trim().to_string())
            .collect();
        code.join("\n")
    }

    #[test]
    fn precedence_decides_temp_order() {
        assert_eq!(
            tac("int main() { int a = 1; int x = a + 2 * 3; return x; }"),
            "main:\na = 1\nt1 = 2 * 3\nt2 = a + t1\nx = t2\nreturn x"
        );
    }

    #[test]
    fn while_loop() {
        assert_eq!(
            tac("int main() { int x = 0; while (x < 10) { x = x + 1; } return 0; }"),
            "main:\nx = 0\nL1:\nt1 = x < 10\nifFalse t1 goto L2\n\
             t2 = x + 1\nx = t2\ngoto L1\nL2:\nreturn 0"
        );
    }

    #[test]
    fn for_loop_updates_after_the_body() {
        assert_eq!(
            tac("int main() { int s = 0; for (int i = 0; i < 3; i = i + 1) { s = i; } return s; }"),
            "main:\ns = 0\ni = 0\nL1:\nt1 = i < 3\nifFalse t1 goto L2\ns = i\n\
             t2 = i + 1\ni = t2\ngoto L1\nL2:\nreturn s"
        );
    }

    #[test]
    fn if_else() {
        assert_eq!(
            tac("int main() { int x = 0; if (x > 1) { x = 1; } else { x = 2; } return x; }"),
            "main:\nx = 0\nt1 = x > 1\nifFalse t1 goto L1\nx = 1\ngoto L2\n\
             L1:\nx = 2\nL2:\nreturn x"
        );
    }

    #[test]
    fn nested_calls_keep_their_params_together() {
        assert_eq!(
            tac("int f(int a, int b) { return a; } int main() { return f(1, f(2, 3)); }"),
            "f:\nreturn a\nmain:\nparam 2\nparam 3\nt1 = call f, 2\n\
             param 1\nparam t1\nt2 = call f, 2\nreturn t2"
        );
    }

    #[test]
    fn globals_come_first_and_literals_keep_their_type() {
        assert_eq!(
            tac("int main() { return (int) g; } float g = 2.0; char c = 'x';"),
            "g = 2.0\nc = 'x'\nmain:\nt1 = (int) g\nreturn t1"
        );
    }

    #[test]
    fn shadowed_variables_stay_separate() {
        assert_eq!(
            tac("int main() { int x = 1; { int x = x + 1; x = 5; } return x; }"),
            "main:\nx = 1\nt1 = x + 1\nx.1 = t1\nx.1 = 5\nreturn x"
        );
    }

    #[test]
    fn temps_and_labels_avoid_user_names() {
        assert_eq!(
            tac("int L1(int t1) { if (t1 > 0) { t1 = 0; } return t1; } int main() { return 0; }"),
            "L1:\nt2 = t1 > 0\nifFalse t2 goto L2\nt1 = 0\nL2:\nreturn t1\nmain:\nreturn 0"
        );
    }
}
