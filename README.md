# SmartLang Compiler Front-End (CS426 Term Project)

Lexer → recursive-descent parser (parse tree + AST) → semantic analyzer →
three-address code. Rust, no external crates.

## Run it

```bash
cargo build
cargo run -- tests/samples/valid/full_program.sl              # everything
cargo run -- tests/samples/valid/full_program.sl --tree-full  # one section
cargo test                                                    # all tests
```

| Flag | Shows |
|---|---|
| *(none)* | tokens, compact parse tree, symbol tables, TAC, error report |
| `--tokens` | token table |
| `--tree` | parse tree, compact |
| `--tree-full` | parse tree, every grammar rule |
| `--dot` | writes `out/parse_tree.dot` (`dot -Tpng out/parse_tree.dot -o tree.png`) |
| `--symbols` | symbol tables |
| `--tac` | three-address code |

## Status

All four phases are done and `main` passes CI (`cargo fmt --check`,
`cargo clippy -- -D warnings`, `cargo test`).

- **Tests:** 48 unit tests inside the modules, plus 2 tests in
  `tests/samples.rs` that run all 7 sample programs (1 valid, 6 with errors).
- **Report:** `docs/SmartLang_Report.docx`.

## Adding a sample program

- Put error-free programs in `tests/samples/valid/`. They must compile with no
  errors.
- Put programs with errors in `tests/samples/errors/`. Their first line lists
  every expected error, as phase and line, in any order:

  ```
  // EXPECT: Syntax line 3, Syntax line 4, Syntax line 5
  ```

  The test compares this list exactly, so a missing error fails the test, and
  so does an extra one.

## Team

- Tayyab Irfan Aziz (BSCS23028)
- Arham Asim (BSCS23055)
- Abdullah Mansoor (BSCS23103)

## Modules

| File | Responsibility |
|---|---|
| `token.rs`, `ast.rs`, `diagnostics.rs` | Types shared between phases |
| `lexer.rs` | Source text to tokens |
| `parser.rs`, `parse_tree.rs` | Tokens to parse tree and AST |
| `symbols.rs` | Stack of scopes |
| `types.rs` | Type rules as pure functions |
| `semantic.rs` | Scope, type and call checks |
| `tac.rs` | AST to three-address code |
| `main.rs` | Command line and output sections |

Read **`LANGUAGE.md`** first: grammar, token rules, type rules, TAC format,
parse tree format.

## Team workflow

- `main` always builds. Never push broken code to `main`.
- One branch per piece of work: `lexer`, `parser-stmts`, `types`, ...
- Open a pull request; **a teammate reviews it** before merging.
- Before every push: `cargo fmt && cargo clippy && cargo test`.
