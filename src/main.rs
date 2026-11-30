//! Command-line driver: runs the phases in order and prints each output.
//!
//! Usage:
//!   smartlangc <file.sl>                print everything (compact parse tree)
//!   smartlangc <file.sl> --tokens       only the sections you name
//!
//! Flags:
//!   --tokens     token table
//!   --tree       parse tree, compact (single-child rule chains squashed)
//!   --tree-full  parse tree, every grammar rule shown
//!   --dot        also write out/parse_tree.dot  (dot -Tpng out/parse_tree.dot -o tree.png)
//!   --symbols    symbol tables
//!   --tac        three-address code

use smartlang::diagnostics::Diagnostic;
use smartlang::{lexer, parser, semantic, tac};
use std::process::ExitCode;

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let Some(path) = args.iter().find(|a| !a.starts_with("--")) else {
        eprintln!("usage: smartlangc <file.sl> [--tokens] [--tree] [--tree-full] [--dot] [--symbols] [--tac]");
        return ExitCode::from(2);
    };
    let flags: Vec<&str> = args
        .iter()
        .filter(|a| a.starts_with("--"))
        .map(|s| s.as_str())
        .collect();
    let section_flags = ["--tokens", "--tree", "--tree-full", "--symbols", "--tac"];
    let none_chosen = !flags.iter().any(|f| section_flags.contains(f));
    let show = |f: &str| flags.contains(&f) || (none_chosen && f != "--tree-full");

    let source = match std::fs::read_to_string(path) {
        Ok(s) => s,
        Err(e) => {
            eprintln!("cannot read {path}: {e}");
            return ExitCode::from(2);
        }
    };

    // 1. Lexical analysis
    let (tokens, lex_errors) = lexer::tokenize(&source);
    if show("--tokens") {
        section("TOKENS");
        println!("LINE   CATEGORY     LEXEME");
        for t in &tokens {
            println!(
                "{:<6} {:<12} {}",
                t.line,
                format!("{:?}", t.kind.category()),
                t.lexeme
            );
        }
    }
    // Stop here on lexical errors: parsing a token stream with holes in it
    // just produces a flood of confusing syntax errors.
    if !lex_errors.is_empty() {
        return report(&lex_errors);
    }

    // 2. Syntax analysis
    let parsed = parser::parse(tokens);
    if show("--tree") {
        section("PARSE TREE (compact)");
        print!("{}", parsed.tree.compact().to_ascii());
    }
    if show("--tree-full") {
        section("PARSE TREE (full)");
        print!("{}", parsed.tree.to_ascii());
    }
    if flags.contains(&"--dot") {
        let dot = parsed.tree.compact().to_dot();
        match std::fs::create_dir_all("out").and_then(|_| std::fs::write("out/parse_tree.dot", dot))
        {
            Ok(()) => println!("\n(wrote out/parse_tree.dot)"),
            Err(e) => eprintln!("could not write out/parse_tree.dot: {e}"),
        }
    }
    if !parsed.errors.is_empty() {
        // A broken tree gives junk semantic errors, so stop here.
        return report(&parsed.errors);
    }

    // 3. Semantic analysis
    let sem = semantic::analyze(&parsed.program);
    if show("--symbols") {
        section("SYMBOL TABLES");
        print!("{}", sem.symbol_table);
    }
    if !sem.errors.is_empty() {
        return report(&sem.errors);
    }

    // 4. Intermediate code (only for a fully correct program)
    if show("--tac") {
        section("THREE ADDRESS CODE");
        for line in tac::generate(&parsed.program) {
            println!("{line}");
        }
    }
    report(&[])
}

fn report(errors: &[Diagnostic]) -> ExitCode {
    section("ERROR REPORT");
    if errors.is_empty() {
        println!("No errors. Compilation successful.");
        ExitCode::SUCCESS
    } else {
        for e in errors {
            println!("{e}");
        }
        println!("\n{} error(s) found.", errors.len());
        ExitCode::FAILURE
    }
}

fn section(title: &str) {
    println!("\n==================== {title} ====================");
}
