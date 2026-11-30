//! OWNER: Partner
//!
//! Tree -> three-address code. Only runs when there are zero errors.
//! Format examples are in LANGUAGE.md section 6.

use crate::ast::*;

pub fn generate(program: &Program) -> Vec<String> {
    let mut g = TacGen::default();
    for item in &program.items {
        if let Item::Function(f) = item {
            g.emit_label(&f.name);
            // TODO(Partner): g.gen_block(&f.body)
        }
        // TODO(Partner): global variables with initializers
    }
    g.code
}

#[derive(Default)]
struct TacGen {
    code: Vec<String>,
    temp_count: usize,
    label_count: usize,
}

impl TacGen {
    /// t1, t2, t3, ...
    fn new_temp(&mut self) -> String {
        self.temp_count += 1;
        format!("t{}", self.temp_count)
    }

    /// L1, L2, L3, ...
    fn new_label(&mut self) -> String {
        self.label_count += 1;
        format!("L{}", self.label_count)
    }

    fn emit(&mut self, instr: impl Into<String>) {
        self.code.push(format!("    {}", instr.into()));
    }

    fn emit_label(&mut self, label: &str) {
        self.code.push(format!("{label}:"));
    }

    // TODO(Partner):
    //   fn gen_expr(&mut self, e: &Expr) -> String   // returns the temp/var/literal holding the value
    //   fn gen_stmt(&mut self, s: &Stmt)
    //   fn gen_block(&mut self, b: &Block)
}
