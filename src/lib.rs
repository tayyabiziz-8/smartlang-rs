//! SmartLang compiler front-end.
//!
//! Pipeline:  source text -> lexer -> parser -> semantic -> tac
//!
//! Shared contracts (agree on these together, change only with a heads-up):
//!   token.rs        what the lexer hands to the parser
//!   ast.rs          the parse tree every later phase walks
//!   diagnostics.rs  one error type for all phases
//!   parse_tree.rs   the concrete parse tree + its printers (finished)
//!
//! Ownership:
//!   Danish:  parser.rs, symbols.rs, semantic.rs
//!   Partner: lexer.rs, types.rs, tac.rs, tests/samples/
//!   Done:    token.rs, ast.rs, diagnostics.rs, parse_tree.rs, main.rs

pub mod ast;
pub mod diagnostics;
pub mod lexer;
pub mod parse_tree;
pub mod parser;
pub mod semantic;
pub mod symbols;
pub mod tac;
pub mod token;
pub mod types;
