# SmartLang — Language Rules

This is the single source of truth for both of us. If the code and this file
disagree, fix one of them the same day. It also becomes the "constraints"
and "System Design" part of the report later.

Decisions marked **(our choice)** are things the brief doesn't say. We picked
the simplest option. Change them together, not alone.

---

## 1. Program shape

- One source file = one program.
- A program is a list of **function declarations** and **global variable
  declarations**, in any order.
- Every program must have an `int main()` with no parameters (the entry
  point, like C). **(our choice)**
- No `void` (it isn't in the keyword list, and the brief says function bodies
  end on `return`). Every function returns a value. **(our choice)**
- Functions can't be nested (the grammar doesn't allow it).
- Global variables may only be initialized with literals, other globals
  declared above them, and operators — no function calls (nothing has run
  yet at that point). **(our choice)**
- No arrays, strings, printing, or `++` / `+=` (not in the brief).
  `for` loops step with `i = i + 1`. **(our choice)**

## 2. Tokens (lexer rules)

| Category   | Members |
|------------|---------|
| Keyword    | `int float char bool const if else for while return true false` |
| Identifier | letter or `_`, then letters / digits / `_` → `count`, `_tmp1` |
| Literal    | int `42` · float `3.14` (digits on both sides of `.`) · char `'a'`, `'\n'` (escapes: `\n \t \r \0 \ \'`) · bool `true` / `false` |
| Operator   | `+ - * / %` · `= == != < > <= >=` · `&& \|\| !` |
| Delimiter  | `( ) { } , ;` |

- Comments: `// to end of line` and `/* block */` are skipped. **(our choice)**
- Whitespace and newlines are skipped; newlines bump the line counter.

**Invalid tokens** (report the line, skip, keep going):

| Input        | Why |
|--------------|-----|
| `@`, `#`, `$` | unknown character |
| `12abc`      | number glued to letters |
| `1.2.3`, `5.` | malformed float |
| `'ab'`, `''`, `'\q'`, `'a` | bad / unterminated char literal |
| `&`, `\|`     | single `&` / `\|` is not an operator |
| `/* ...` EOF | unterminated comment |
| `99999999999999999999` | integer literal too large for 64 bits |

## 3. Grammar (for the recursive-descent parser)

One parser function per rule. `X*` = zero or more, `X?` = optional.

```
program      → item* EOF
item         → function | var_decl
function     → type IDENT "(" params? ")" block
params       → param ("," param)*
param        → type IDENT
type         → "int" | "float" | "char" | "bool"

block        → "{" stmt* "}"
stmt         → var_decl
             | assign ";"
             | call ";"
             | if_stmt
             | while_stmt
             | for_stmt
             | return_stmt
             | block

var_decl     → "const"? type IDENT ("=" expr)? ";"
assign       → IDENT "=" expr
if_stmt      → "if" "(" expr ")" block ("else" (if_stmt | block))?
while_stmt   → "while" "(" expr ")" block
for_stmt     → "for" "(" for_init ";" expr ";" assign ")" block
for_init     → type IDENT "=" expr | assign
return_stmt  → "return" expr ";"

expr         → or_expr
or_expr      → and_expr ("||" and_expr)*
and_expr     → eq_expr ("&&" eq_expr)*
eq_expr      → rel_expr (("==" | "!=") rel_expr)*
rel_expr     → add_expr (("<" | ">" | "<=" | ">=") add_expr)*
add_expr     → mul_expr (("+" | "-") mul_expr)*
mul_expr     → unary (("*" | "/" | "%") unary)*
unary        → ("!" | "-") unary
             | "(" type ")" unary          ← cast, e.g. (int) x
             | primary
primary      → INT_LIT | FLOAT_LIT | CHAR_LIT | "true" | "false"
             | call
             | IDENT
             | "(" expr ")"
call         → IDENT "(" args? ")"
args         → expr ("," expr)*
```

**Where one token of lookahead is not enough** (use `peek_ahead(1)`):

- `item`: after `type IDENT`, a `(` means function, anything else means variable.
- `stmt`: `IDENT =` is an assignment, `IDENT (` is a call.
- `unary`: `(` followed by a type keyword is a cast, otherwise a grouped expression.

**Precedence** (low → high): `||` → `&&` → `== !=` → `< > <= >=` → `+ -` →
`* / %` → unary `! -` and casts. All binary operators are left-associative.

**Syntax error recovery:** panic mode. On error, record
`expected X, found Y`, skip to the next `;`, `{`, `}` or statement keyword, and
continue. Two refinements keep one mistake from producing many errors:

- Broken `( ... )` header of an `if`, `while`, `for` or function: skip to its
  `{`, so the body and any `else` are still parsed.
- Broken item at the top level: skip to the next type keyword or `const`,
  because nothing else can start an item.

## 4. Semantic rules

### Scopes
- Scopes: global → function (params live here) → each `{ }` block → each
  `for` loop (its init variable lives here).
- Same name twice **in the same scope** → error.
- Same name in an inner scope (shadowing) → allowed. **(our choice)**
- Use of a name not found in any enclosing scope → error.
- Functions are collected first (pass 1), so calling a function defined
  further down the file is fine. **(our choice)**
- No two functions with the same name (no overloading).

### Expression types

| Expression | Operands allowed | Result |
|---|---|---|
| `+ - * /` | int, float (mixed OK) | int if both int, else float |
| `%` | int, int only | int |
| unary `-` | int or float | same type |
| `< > <= >=` | int, float (mixed OK), or char with char | bool |
| `== !=` | both same type (int/float may mix) | bool |
| `&& \|\|` | bool, bool | bool |
| `!` | bool | bool |
| `(T) e` | any of int/float/char ↔ int/float/char; bool only to bool | T |

- `char` and `bool` can't be used in arithmetic; use a cast: `(int) c + 1`.
  **(our choice)**
- No "int as true/false": conditions must be `bool`. **(our choice)**

### Assignments and declarations
- Same type → OK.
- `int` → `float` → OK (automatic widening).
- `float` → `int` → **error** unless cast: `int x = (int) 3.7;`
- Any other mix → error.
- `const` variable must be initialized and can never be assigned again.

### Statements
- `if` / `while` / `for` condition must be `bool`.
- `return e;` — type of `e` must match the function's return type (int → float widening allowed).
- **The last statement of every function body must be a `return`.**
  (Brief: "statements ending on return".) **(our choice: we check the last
  statement only, we don't do full path analysis)** The error is reported
  on the function's declaration line.

### Function calls
- Function must exist.
- Number of arguments must equal number of parameters.
- Each argument type must match its parameter (int → float allowed).
- Calling a variable, or using a function name as a variable → error.

### Error messages
- One message per mistake. If a sub-expression already failed, don't report
  the bigger expression around it too (the analyzer's `type_of` returns
  `None` for "already reported").
- A missing `main` is reported on line 1.

## 5. What runs when

| Situation | Tokens | Parse tree | Symbols + semantic | TAC |
|---|---|---|---|---|
| Lexical errors | ✅ | ❌ | ❌ | ❌ |
|   (stop: a token stream with holes in it only gives junk syntax errors) | | | | |
| Syntax errors | ✅ | ✅ (partial) | ❌ | ❌ |
| Semantic errors | ✅ | ✅ | ✅ | ❌ |
| No errors | ✅ | ✅ | ✅ | ✅ |

All errors are printed together at the end in one **Error Report**.

## 6. Three-address code format

```
add:                      // function label
    t1 = a + b
    return t1

main:
    x = 0
L1:                       // while loop start
    t2 = x < 10
    ifFalse t2 goto L2
    t3 = x + 1
    x = t3
    goto L1
L2:
    param x               // call: push args in order...
    param 5
    t4 = call add, 2      // ...then call with arg count
    t5 = (float) t4       // cast
    return 0
```

if / else:

```
    t1 = a > b
    ifFalse t1 goto L1
    ...then part...
    goto L2
L1:
    ...else part...
L2:
```

`&&` and `||` are evaluated as normal operators (`t3 = t1 && t2`), no
short-circuit jumps. **(our choice — simpler)**

Global initializers come first, before any function label. Names:

- A variable that shadows an outer one is renamed `x.1` (`x.2` one level
  deeper), because TAC has no scopes.
- Temps and labels skip any name the program declares itself, such as a user
  variable called `t1`.
- Automatic int → float widening is not written out; only explicit casts are.

## 7. Parse tree

The parser builds a **concrete parse tree**: every grammar rule it enters
(section 3) becomes an inner node, every token it consumes becomes a leaf.
It is built automatically by `parse_tree::TreeBuilder` while parsing.

```
var_decl
├── type
│   └── 'int'
├── IDENT 'x'
├── '='
├── add_expr
│   ├── primary
│   │   └── IDENT 'a'
│   ├── '+'
│   └── primary
│       └── INT_LIT '1'
└── ';'
```

- `--tree-full` shows every rule. Expressions become deep, because `x` alone
  goes expr → or_expr → and_expr → eq_expr → rel_expr → add_expr →
  mul_expr → unary → primary.
- `--tree` (default) shows the **compact** tree: a rule whose only child
  is another rule is squashed into it. All tokens and all real branching
  stay, so it's still a parse tree, just readable.
- Syntax errors show up inside the tree as `<error: expected ';'>` and
  `<error: skipped '@'>`, so you can see the recovery happen.
- `--dot` writes `out/parse_tree.dot`; run
  `dot -Tpng out/parse_tree.dot -o parse_tree.png` for report diagrams.

The AST (`ast.rs`) is built at the same time and is what the semantic
analyzer and TAC generator use. Parse tree = for showing; AST = for working.
