//! OWNER: Partner
//!
//! Runs every file in tests/samples/.
//!   valid/   -> must produce zero errors
//!   errors/  -> first line `// EXPECT: Phase line N, ...` lists exactly the
//!               errors we expect (phase + line). Order doesn't matter.

use smartlang::diagnostics::{Diagnostic, Phase};
use smartlang::{lexer, parser, semantic};
use std::fs;
use std::path::Path;

/// Same pipeline as main.rs, but returns the errors instead of printing.
fn compile(source: &str) -> Vec<Diagnostic> {
    let (tokens, lex) = lexer::tokenize(source);
    if !lex.is_empty() {
        return lex;
    }
    let parsed = parser::parse(tokens);
    if !parsed.errors.is_empty() {
        return parsed.errors;
    }
    semantic::analyze(&parsed.program).errors
}

fn files_in(dir: &str) -> Vec<std::path::PathBuf> {
    let mut v: Vec<_> = fs::read_dir(Path::new(env!("CARGO_MANIFEST_DIR")).join(dir))
        .unwrap()
        .map(|e| e.unwrap().path())
        .filter(|p| p.extension().is_some_and(|x| x == "sl"))
        .collect();
    v.sort();
    v
}

fn parse_expect(source: &str) -> Vec<(Phase, usize)> {
    let first = source.lines().next().unwrap_or("");
    let list = first.trim_start_matches("// EXPECT:").trim();
    list.split(',')
        .map(|s| {
            let parts: Vec<&str> = s.split_whitespace().collect(); // ["Semantic", "line", "5"]
            let phase = match parts[0] {
                "Lexical" => Phase::Lexical,
                "Syntax" => Phase::Syntax,
                "Semantic" => Phase::Semantic,
                other => panic!("unknown phase {other}"),
            };
            (phase, parts[2].parse().unwrap())
        })
        .collect()
}

#[test]
#[ignore = "enable once lexer + parser + semantic are in"]
fn valid_programs_have_no_errors() {
    for path in files_in("tests/samples/valid") {
        let errs = compile(&fs::read_to_string(&path).unwrap());
        assert!(
            errs.is_empty(),
            "{}: unexpected errors:\n{errs:#?}",
            path.display()
        );
    }
}

#[test]
#[ignore = "enable once lexer + parser + semantic are in"]
fn error_programs_report_expected_errors() {
    for path in files_in("tests/samples/errors") {
        let src = fs::read_to_string(&path).unwrap();
        let mut expected = parse_expect(&src);
        let mut got: Vec<(Phase, usize)> =
            compile(&src).iter().map(|d| (d.phase, d.line)).collect();
        expected.sort_by_key(|(p, l)| (*l, *p as u8));
        got.sort_by_key(|(p, l)| (*l, *p as u8));
        assert_eq!(got, expected, "{}", path.display());
    }
}
