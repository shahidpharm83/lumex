# Edition 2.0 Core Language Profile

**Reserved core vocabulary.** The compiler-core vocabulary is: module, import, class, struct (alias), extends, super, self, public, pub, private, restricted, fn, let, const, var, state (alias), if, else, while, for, in, break, continue, return, match, true, false, null, as, is, store, screen, ui, adaptive, and the built-in type and constructor names Int, Float, Bool, String, Array, List, Map, Result, Ok, Err. The advanced Edition 2.0 design words action, reduce, view, tx, insert, model, train, and infer are specification extensions, not compiler-core keywords, until a runtime build exposes them.

**Blocks and formatting.** Blocks are indentation-only with 4-space steps. The lexer emits INDENT/DEDENT tokens. Braces are not used to delimit declarations, functions, control flow, stores, or UI. Braces remain valid only inside collection/map literals when a literal form is required.

**Functions and errors.** Functions use typed parameters and return types. Result<T, E> represents explicit success or failure; Ok(value), Err(error), match, and the ? operator provide controlled propagation.

**Object model.** Classes support typed fields and methods, self, single inheritance with extends, parent calls through super, and public/private/restricted visibility. Restricted members are available inside the declaring class, subclasses, and the same module. `struct` is accepted by the compiler as an alias of `class`, but new documentation uses `class`.

**Collections and math.** Array<T, N> is fixed-size; List<T> is dynamic; Map<K, V> is associative. Arithmetic includes +, -, *, /, %, **, and compound assignments. The math namespace includes sqrt, sin, cos, log, exp, pow, abs, and clamp.

**State and persistence.** A store contains plain typed fields declared with `var` and methods declared with `fn`. Mutations happen through those methods; UI reads store fields directly. Reactive `@field`, computed `$name`, and `action`/`reduce` blocks are legacy or design forms, not canonical. Database or storage writes belong to the specified `tx`/`insert` extension.

**AI/ML.** Tensor<Float>, model, train, and infer are Edition 2.0 design concepts. Lightweight inference and micro-step training may run on-device; heavier tasks should use hardware-aware routing based on RAM and GPU/NPU capability. They are marked as extensions because the current core compiler does not implement them.

**Strings and output.** Canonical code uses `print(...)`, `+` concatenation, and `str(value)` conversion. `println` is legacy. `{expr}` and `${expr}` interpolation are legacy; new examples use `"Total: " + str(total)`.

**File conventions.** Use .lumex for source files and .lumexb for compiled bytecode bundles. .lumex is the only normative source-file extension in this guide.

## What is Consolidated in v11 (Complete Unified Master Specification)

1. Clean indentation-only Lumex syntax with an 80-character AST formatter (`lumex fmt`): code blocks use 4-space INDENT/DEDENT steps and no braces; long key/value lines wrap onto indented continuation lines while AST equivalence is guaranteed.
2. Flutter-style project scaffolding (`lib/shared`, `lib/frontend`, `lib/backend` plus 8 default platform folders): default folders are created for android, ios, windows, linux, macos, harmonyos, embedded, and web, each wiring into `lib/main.lumex`.
3. Dual IDE modes (Electron desktop plus web/localhost/cloud SaaS), platform-specific native rendering, and self-contained multi-platform builds/emulator: runs and builds across targets without requiring Android Studio, JDK, Android Platform Tools, or Xcode for daily development and simulation.
4. Step-by-step interactive curriculum, live playground, always-on LSP diagnostics, and right-click context-menu quick fixes.
5. Complete standard library reference: 001-600 in Section 5 and 601-1200 in Section 7. The Stage 1 and Appendix A catalogs are historical alternates and do not define a third numbering.
