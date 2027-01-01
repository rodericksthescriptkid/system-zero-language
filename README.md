# NOTICE
The language is still in early state as the author's own project to learn and research Programming Language Theories (PLT) and Compilers. Many features have not been stabilized yet. The project will not recieve contributions at this early stage, however, forks are always welcome.

# System Zero Language

A prototype statically typed, lexically scoped language with a tree-walk interpreter written in Rust (`prototype_interpreter/`).

## Features

- **Types**: `Unit`, `Int`, `Boolean`, `List<T>`, `Pair<A, B>`, `Fn<T -> U>`, `MetaType`
- **Bindings & State**: immutable `let`, mutable `let mut`, assignment `=`, and recursive functions `let rec f: Fn<T -> U> = lambda(...) { ... };`
- **Functions & Closures**: first-class `lambda` / `λ` with lexical scoping, free-variable capture pruning, and store-backed mutable closures (`Store` + `Location`)
- **Control Flow & Builtins**: `if`/`else` expressions, `while` loops, sequences (`;`), and builtins `not` and `is_zero`
- **Pipeline**: `Scanner` (`lexer.rs`) → `Parser` (`parser.rs`) → `Resolver` (`resolve.rs`) → `TypeCheckedExpr` (`typing.rs`) → `Evaluator` (`eval.rs`)

## Usage

```bash
cd prototype_interpreter

# Run inline source
cargo run -- "let x = 1; x + 2"

# Run a source file
cargo run -- -f mutable_functions.sz

# Read from stdin
echo "let x = 1; x + 2" | cargo run

# Run unit tests
cargo test
```

## Example (`mutable_functions.sz`)

```text
let make_counter = lambda(initial: Int) {
    let mut count = initial;

    lambda(step: Int) {
        count = count + step;
        count
    }
};
let counter = make_counter(0);
let alias = counter;

counter(1);
alias(1);
counter(1)
```

## Current Status & Known Incomplete Areas

- `src/static_analysis.rs` is experimental and contains unimplemented (`todo!()`) branches for several AST nodes.
- Error types implement `Display` and `std::error::Error`, though `Span` (line/column) is not yet attached to parse/type/eval errors.
- `Store` uses an append-only `Vec<Value>` without garbage collection (suitable for a prototype interpreter).
- Legacy leftover files such as `prototype_interpreter/src/lib.rs.before_exprkind_refactor.bk` and `prototype_interpreter/cargo` can be removed once confirmed unneeded.
