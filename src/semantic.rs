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
//! Checklist (tick as you go):
//!   [ ] redeclaration in the same scope
//!   [ ] undeclared identifier / undeclared function
//!   [ ] assignment to const, const without initializer
//!   [ ] arithmetic type rules (int+float -> float, % ints only, no bool/char math)
//!   [ ] logical ops need bool, relational need numbers
//!   [ ] assignment: float -> int needs a cast
//!   [ ] if / while / for condition must be bool
//!   [ ] return type matches function, function body ends with return
//!   [ ] program has `int main()` with no parameters
//!   [ ] global initializers contain no function calls
//!   [ ] call: right number of args, each arg type matches

use crate::ast::*;
use crate::diagnostics::Diagnostic;
use crate::symbols::SymbolTable;

pub struct SemanticResult {
    pub errors: Vec<Diagnostic>,
    pub symbol_table: String,
}

pub fn analyze(program: &Program) -> SemanticResult {
    let mut a = Analyzer {
        table: SymbolTable::new(),
        errors: Vec::new(),
        current_return: None,
    };
    a.run(program);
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
}

impl Analyzer {
    fn run(&mut self, _program: &Program) {
        // TODO(Danish): pass 1, then pass 2
    }

    /// Returns the type of an expression, or None if it already had an error
    /// (None stops one mistake from causing ten follow-up errors).
    fn type_of(&mut self, _expr: &Expr) -> Option<Type> {
        // TODO(Danish): match on expr.kind
        None
    }

    fn error(&mut self, line: usize, msg: impl Into<String>) {
        self.errors.push(Diagnostic::semantic(line, msg));
    }
}
