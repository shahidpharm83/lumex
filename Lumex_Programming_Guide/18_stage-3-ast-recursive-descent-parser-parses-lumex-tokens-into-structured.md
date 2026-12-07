# Stage 3: AST and Recursive-Descent Parser

Parses `.lumex` tokens into structured `LxFileAst` nodes, validates structural ordering (module/import top, public visibility), and emits IDE/LSP diagnostics. The parser accepts indentation-only blocks with 4-space INDENT/DEDENT steps and does not require braces for declarations, functions, control flow, stores, or UI roots.

## Stage 4: Semantic, Type and GC-Free Ownership/Lifetime Checker

Enforces `let`/`const`/`var` mutability rules, the public module graph and cycle checks, and deterministic lifetime/borrow safety without garbage collection. The checker also validates that `class` fields have types, that `struct` is treated as an alias, and that legacy forms (`@`, `$`, `use`, `pullx`, `mutv`, brace-delimited blocks) produce a migration diagnostic rather than being silently accepted.
