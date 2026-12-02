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
    /// When the scope was opened, so the dump reads in source order
    /// (scopes CLOSE inside-out).
    opened: usize,
}

#[derive(Debug, Default)]
pub struct SymbolTable {
    stack: Vec<Scope>,
    /// Every scope that was closed, kept for the symbol-table output.
    pub closed: Vec<Scope>,
    /// Scopes opened so far.
    opened: usize,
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
            opened: self.opened,
        });
        self.opened += 1;
    }

    pub fn exit_scope(&mut self) {
        if let Some(scope) = self.stack.pop() {
            self.closed.push(scope);
        }
    }

    /// Declare in the CURRENT scope.
    /// Err(previous_line) if the name already exists in this same scope.
    pub fn declare(&mut self, sym: Symbol) -> Result<(), usize> {
        let scope = self.stack.last_mut().expect("global scope is always open");
        if let Some(previous) = scope.symbols.get(&sym.name) {
            return Err(previous.line);
        }
        scope.order.push(sym.name.clone());
        scope.symbols.insert(sym.name.clone(), sym);
        Ok(())
    }

    /// Search from innermost scope outwards.
    ///
    /// Returns a CLONE on purpose: with a `&Symbol` you couldn't call
    /// `self.error(...)` (needs `&mut self`) while still holding it.
    /// Symbols are tiny, cloning costs nothing here.
    pub fn lookup(&self, name: &str) -> Option<Symbol> {
        self.stack
            .iter()
            .rev()
            .find_map(|scope| scope.symbols.get(name))
            .cloned()
    }

    /// Text table for the "Symbol Tables" output section.
    pub fn dump(&self) -> String {
        let mut scopes: Vec<&Scope> = self.stack.iter().chain(&self.closed).collect();
        scopes.sort_by_key(|s| s.opened);
        let tables: Vec<String> = scopes.iter().map(|s| s.to_table()).collect();
        tables.join(
            "
",
        )
    }
}

impl Scope {
    fn to_table(&self) -> String {
        let mut out = format!(
            "Scope: {} (level {})
",
            self.name, self.level
        );
        if self.order.is_empty() {
            out.push_str(
                "  (empty)
",
            );
            return out;
        }
        let mut rows = vec![["Name", "Kind", "Type", "Line"].map(String::from)];
        for name in &self.order {
            let sym = &self.symbols[name];
            let (kind, ty) = sym.kind.describe();
            rows.push([name.clone(), kind.into(), ty, sym.line.to_string()]);
        }
        let width = |col: usize| rows.iter().map(|r| r[col].len()).max().unwrap_or(0);
        let (w0, w1, w2) = (width(0), width(1), width(2));
        for [name, kind, ty, line] in &rows {
            out.push_str(&format!(
                "  {name:w0$}  {kind:w1$}  {ty:w2$}  {line}
"
            ));
        }
        out
    }
}

impl SymbolKind {
    /// The "Kind" and "Type" columns.
    fn describe(&self) -> (&'static str, String) {
        match self {
            SymbolKind::Variable { ty, is_const: true } => ("constant", ty.to_string()),
            SymbolKind::Variable { ty, .. } => ("variable", ty.to_string()),
            SymbolKind::Parameter { ty } => ("parameter", ty.to_string()),
            SymbolKind::Function {
                return_type,
                params,
            } => {
                let params: Vec<String> = params.iter().map(Type::to_string).collect();
                ("function", format!("{return_type}({})", params.join(", ")))
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn var(name: &str, ty: Type, line: usize) -> Symbol {
        Symbol {
            name: name.into(),
            kind: SymbolKind::Variable {
                ty,
                is_const: false,
            },
            line,
        }
    }

    #[test]
    fn redeclaring_in_the_same_scope_returns_the_first_line() {
        let mut t = SymbolTable::new();
        assert_eq!(t.declare(var("x", Type::Int, 3)), Ok(()));
        assert_eq!(t.declare(var("x", Type::Float, 7)), Err(3));
    }

    #[test]
    fn inner_scope_shadows_then_restores() {
        let mut t = SymbolTable::new();
        t.declare(var("x", Type::Int, 1)).unwrap();
        t.enter_scope("block@2");
        assert_eq!(t.lookup("x").unwrap().line, 1); // seen from outside
        t.declare(var("x", Type::Float, 3)).unwrap();
        assert_eq!(t.lookup("x").unwrap().line, 3);
        t.exit_scope();
        assert_eq!(t.lookup("x").unwrap().line, 1);
    }

    #[test]
    fn names_vanish_when_their_scope_closes() {
        let mut t = SymbolTable::new();
        t.enter_scope("block@1");
        t.declare(var("x", Type::Int, 1)).unwrap();
        t.exit_scope();
        assert!(t.lookup("x").is_none());
    }

    #[test]
    fn dump_lists_scopes_in_source_order() {
        let mut t = SymbolTable::new();
        t.enter_scope("function f");
        t.enter_scope("block@2");
        t.exit_scope();
        t.exit_scope();
        let dump = t.dump();
        let at = |s: &str| dump.find(s).unwrap();
        assert!(at("global") < at("function f") && at("function f") < at("block@2"));
    }
}
