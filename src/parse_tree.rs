//! SHARED (done): the concrete PARSE TREE.
//!
//! One inner node per grammar rule the parser enters (`if_stmt`, `add_expr`,
//! ...), one leaf per token it consumes. The parser builds it automatically:
//!
//!   let mark = self.tree.begin("while_stmt");   // open a rule node
//!   ... self.advance() / self.expect() ...      // tokens become leaves by themselves
//!   self.tree.end(mark);                        // close it
//!
//! If a rule returns early with `?`, its node is simply left open; the next
//! `end()` further up closes it and attaches it in the right place. The only
//! place you must call `end(mark)` by hand is where you CATCH an error to
//! recover (see parse_program in parser.rs).
//!
//! Output:
//!   to_ascii()      tree drawing for the terminal
//!   compact()       same tree with single-child rule chains squashed
//!                   (expr -> or_expr -> ... -> primary  becomes  primary)
//!   to_dot()        Graphviz, for report diagrams:
//!                   dot -Tpng out/parse_tree.dot -o parse_tree.png

use crate::token::{Token, TokenKind};

#[derive(Debug, Clone, PartialEq)]
pub struct ParseNode {
    pub label: String,
    pub is_terminal: bool,
    pub children: Vec<ParseNode>,
}

impl ParseNode {
    pub fn rule(label: impl Into<String>) -> Self {
        Self {
            label: label.into(),
            is_terminal: false,
            children: Vec::new(),
        }
    }

    pub fn terminal(label: impl Into<String>) -> Self {
        Self {
            label: label.into(),
            is_terminal: true,
            children: Vec::new(),
        }
    }

    /// Leaf for a consumed token: `'while'`, `IDENT 'count'`, `INT_LIT '42'`.
    pub fn from_token(t: &Token) -> Self {
        let label = match t.kind {
            TokenKind::Ident(_) => format!("IDENT '{}'", t.lexeme),
            TokenKind::IntLit(_) => format!("INT_LIT '{}'", t.lexeme),
            TokenKind::FloatLit(_) => format!("FLOAT_LIT '{}'", t.lexeme),
            TokenKind::CharLit(_) => format!("CHAR_LIT {}", t.lexeme),
            _ => format!("'{}'", t.lexeme),
        };
        Self::terminal(label)
    }

    /// Marks where a syntax error happened (shows recovery in the tree).
    pub fn error(msg: impl AsRef<str>) -> Self {
        Self::terminal(format!("<error: {}>", msg.as_ref()))
    }

    /// Squash chains: a rule node whose ONLY child is another rule node is
    /// replaced by that child. Tokens and real branching are never removed.
    pub fn compact(&self) -> ParseNode {
        let mut node = self;
        while !node.is_terminal && node.children.len() == 1 && !node.children[0].is_terminal {
            node = &node.children[0];
        }
        ParseNode {
            label: node.label.clone(),
            is_terminal: node.is_terminal,
            children: node.children.iter().map(|c| c.compact()).collect(),
        }
    }

    pub fn to_ascii(&self) -> String {
        let mut out = format!("{}\n", self.label);
        let n = self.children.len();
        for (i, c) in self.children.iter().enumerate() {
            c.ascii_into(&mut out, "", i + 1 == n);
        }
        out
    }

    fn ascii_into(&self, out: &mut String, prefix: &str, is_last: bool) {
        out.push_str(prefix);
        out.push_str(if is_last { "└── " } else { "├── " });
        out.push_str(&self.label);
        out.push('\n');
        let child_prefix = format!("{prefix}{}", if is_last { "    " } else { "│   " });
        let n = self.children.len();
        for (i, c) in self.children.iter().enumerate() {
            c.ascii_into(out, &child_prefix, i + 1 == n);
        }
    }

    pub fn to_dot(&self) -> String {
        let mut out = String::from(
            "digraph ParseTree {\n  node [fontname=\"Helvetica\"];\n  edge [arrowhead=none];\n",
        );
        let mut next_id = 0;
        self.dot_into(&mut out, &mut next_id);
        out.push_str("}\n");
        out
    }

    fn dot_into(&self, out: &mut String, next_id: &mut usize) -> usize {
        let id = *next_id;
        *next_id += 1;
        let label = self.label.replace('\\', "\\\\").replace('"', "\\\"");
        let style = if self.is_terminal {
            "shape=box, style=filled, fillcolor=\"#e8f0fe\""
        } else {
            "shape=ellipse"
        };
        out.push_str(&format!("  n{id} [label=\"{label}\", {style}];\n"));
        for c in &self.children {
            let cid = c.dot_into(out, next_id);
            out.push_str(&format!("  n{id} -> n{cid};\n"));
        }
        id
    }

    /// Number of nodes (handy for tests and the report's results section).
    pub fn size(&self) -> usize {
        1 + self.children.iter().map(|c| c.size()).sum::<usize>()
    }
}

/// Stack of currently-open rule nodes. stack[0] is always the root.
pub struct TreeBuilder {
    stack: Vec<ParseNode>,
}

impl TreeBuilder {
    pub fn new(root: &str) -> Self {
        Self {
            stack: vec![ParseNode::rule(root)],
        }
    }

    /// Where we are right now. Save this before something that may fail.
    pub fn mark(&self) -> usize {
        self.stack.len()
    }

    /// Open a rule node. Returns the mark to pass to `end`.
    pub fn begin(&mut self, label: &str) -> usize {
        let mark = self.stack.len();
        self.stack.push(ParseNode::rule(label));
        mark
    }

    /// Close every node opened since `mark` (including ones left open by
    /// an early `?` return), attaching each to its parent.
    pub fn end(&mut self, mark: usize) {
        while self.stack.len() > mark.max(1) {
            let node = self.stack.pop().unwrap();
            self.stack.last_mut().unwrap().children.push(node);
        }
    }

    pub fn leaf(&mut self, node: ParseNode) {
        self.stack.last_mut().unwrap().children.push(node);
    }

    pub fn finish(mut self) -> ParseNode {
        self.end(1);
        self.stack.pop().unwrap()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn builder_nests_and_closes_early_returns() {
        let mut b = TreeBuilder::new("program");
        let outer = b.begin("block");
        let _inner = b.begin("stmt"); // pretend this rule failed and never called end()
        b.leaf(ParseNode::terminal("'x'"));
        b.end(outer); // closes "stmt" and "block"
        b.leaf(ParseNode::terminal("EOF"));
        let root = b.finish();

        assert_eq!(root.label, "program");
        assert_eq!(root.children.len(), 2);
        assert_eq!(root.children[0].label, "block");
        assert_eq!(root.children[0].children[0].label, "stmt");
        assert_eq!(root.children[0].children[0].children[0].label, "'x'");
    }

    #[test]
    fn compact_squashes_single_child_chains_only() {
        // expr -> add_expr -> primary -> 'x'
        let mut primary = ParseNode::rule("primary");
        primary.children.push(ParseNode::terminal("IDENT 'x'"));
        let mut add = ParseNode::rule("add_expr");
        add.children.push(primary);
        let mut expr = ParseNode::rule("expr");
        expr.children.push(add);

        let c = expr.compact();
        assert_eq!(c.label, "primary"); // chain gone
        assert_eq!(c.children[0].label, "IDENT 'x'"); // token kept
    }

    #[test]
    fn ascii_drawing() {
        let mut root = ParseNode::rule("var_decl");
        root.children.push(ParseNode::terminal("'int'"));
        root.children.push(ParseNode::terminal("IDENT 'x'"));
        root.children.push(ParseNode::terminal("';'"));
        assert_eq!(
            root.to_ascii(),
            "var_decl\n├── 'int'\n├── IDENT 'x'\n└── ';'\n"
        );
    }
}
