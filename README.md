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

## Who owns what

| File | Owner | Status |
|---|---|---|
| `token.rs`, `ast.rs`, `diagnostics.rs` | shared contract | done, change only after telling the other person |
| `parse_tree.rs`, `main.rs` | shared | done |
| `lexer.rs` | Member 2 | TODO |
| `types.rs` | Member 2 | TODO (pure type-rule functions) |
| `tac.rs` | Member 2 | TODO |
| `tests/samples/` | Member 2 | add more as you go |
| `parser.rs` | T | TODO |
| `symbols.rs` | T | TODO |
| `semantic.rs` | T | TODO |

Read **`LANGUAGE.md`** first: grammar, token rules, type rules, TAC format,
parse tree format.

## Team workflow

- `main` always builds. Never push broken code to `main`.
- One branch per piece of work: `lexer`, `parser-stmts`, `types`, ...
- Open a pull request; **the other person reviews it** before merging.
  (This is viva prep: you'll be asked about code you didn't write.)
- Before every push: `cargo fmt && cargo clippy && cargo test`.
- When a module is done, delete its `#[ignore]` lines so its tests run.
