//! OWNER: Danish
//!
//! Scoped symbol table = a stack of scopes. Each scope is a HashMap.
//!   enter_scope() when you enter a function body, block, or for-loop
//!   exit_scope()  when you leave it (save a copy so we can print it later)

use crate::ast::Type;
use std::collections::HashMap;

#[derive(Debug, Clone)]
pub enum SymbolKind {
    Variable {
        ty: Type,
        is_const: bool,
    },
    Parameter {
        ty: Type,
    },
    Function {
        return_type: Type,
        params: Vec<Type>,
    },
}

#[derive(Debug, Clone)]
pub struct Symbol {
    pub name: String,
    pub kind: SymbolKind,
    pub line: usize,
}

#[derive(Debug, Clone)]
pub struct Scope {
    /// e.g. "global", "function add", "block@12", "for@20"
    pub name: String,
    pub level: usize,
    pub symbols: HashMap<String, Symbol>,
    /// Keeps declaration order for nicer printing.
    pub order: Vec<String>,
}

#[derive(Debug, Default)]
pub struct SymbolTable {
    stack: Vec<Scope>,
    /// Every scope that was closed, kept for the symbol-table output.
    pub closed: Vec<Scope>,
}

impl SymbolTable {
    pub fn new() -> Self {
        let mut t = Self::default();
        t.enter_scope("global");
        t
    }

    pub fn enter_scope(&mut self, name: impl Into<String>) {
        let level = self.stack.len();
        self.stack.push(Scope {
            name: name.into(),
            level,
            symbols: HashMap::new(),
            order: Vec::new(),
        });
    }

    pub fn exit_scope(&mut self) {
        // TODO(Danish): pop the top scope and push it onto self.closed
        todo!("Danish: exit_scope")
    }

    /// Declare in the CURRENT scope.
    /// Err(previous_line) if the name already exists in this same scope.
    pub fn declare(&mut self, _sym: Symbol) -> Result<(), usize> {
        // TODO(Danish)
        todo!("Danish: declare")
    }

    /// Search from innermost scope outwards.
    ///
    /// Returns a CLONE on purpose: with a `&Symbol` you couldn't call
    /// `self.error(...)` (needs `&mut self`) while still holding it.
    /// Symbols are tiny, cloning costs nothing here.
    pub fn lookup(&self, _name: &str) -> Option<Symbol> {
        // TODO(Danish)
        todo!("Danish: lookup")
    }

    /// Text table for the "Symbol Tables" output section.
    pub fn dump(&self) -> String {
        // TODO(Danish): print every scope in self.closed (plus global):
        //   Scope: function add (level 1)
        //   Name   Kind       Type   Line
        //   a      parameter  int    1
        String::new()
    }
}
