//! SHARED CONTRACT: one error type used by every phase.

use std::fmt;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Phase {
    Lexical,
    Syntax,
    Semantic,
}

#[derive(Debug, Clone)]
pub struct Diagnostic {
    pub phase: Phase,
    pub line: usize,
    pub message: String,
}

impl Diagnostic {
    pub fn lexical(line: usize, message: impl Into<String>) -> Self {
        Self {
            phase: Phase::Lexical,
            line,
            message: message.into(),
        }
    }
    pub fn syntax(line: usize, message: impl Into<String>) -> Self {
        Self {
            phase: Phase::Syntax,
            line,
            message: message.into(),
        }
    }
    pub fn semantic(line: usize, message: impl Into<String>) -> Self {
        Self {
            phase: Phase::Semantic,
            line,
            message: message.into(),
        }
    }
}

impl fmt::Display for Diagnostic {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let phase = match self.phase {
            Phase::Lexical => "Lexical",
            Phase::Syntax => "Syntax",
            Phase::Semantic => "Semantic",
        };
        // Example: [Semantic Error] line 7: cannot assign 'float' to 'int' variable 'x'
        write!(f, "[{phase} Error] line {}: {}", self.line, self.message)
    }
}
