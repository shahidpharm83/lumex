# Appendix C: Level 1 - Core & Memory Foundations (26-Lesson v2 Alignment and Expanded Examples)

> **Legacy v2.0 alignment exercises.** This appendix preserves v2.0-era one-line examples, `${...}` interpolation, `Decimal`, and the `lumex create`/`lumex analyze` commands. It is not the canonical syntax reference. For new code use indentation-only 4-space blocks, `import`, `class`, `let`/`const`/`var`, `print`, `+`/`str()` concatenation, and the `lumex init`/`lumex check` commands. Canonical examples are in Sections 1 and 10 and Appendix E. See [DECISIONS.md](DECISIONS.md).

This appendix compares the requested Level 1 curriculum against the Lumex Complete Language Reference v2.0 concepts already consolidated in this guide. It adds a practical example for every lesson while preserving the normative .lumex extension, module-based source structure, explicit mutability, typed functions, Result-based error handling, store-driven state, ownership, and borrowing rules.

## C.1 Comparison Summary

| Curriculum group | v2 reference coverage | Update applied |
| --- | --- | --- |
| Orientation and toolchain (1-5) | Language profile, .lumex source, Rust-built SDK, IDE/LSP, project scaffolding, formatter, and help concepts are present. | Added beginner-facing commands, navigation, help, and first-program examples. |
| Core syntax and execution (6-16) | Variables, types, conversion, control flow, collections, functions, tests, closures, store, UI, Result guards, compiler, and LSP are present. | Added compact runnable examples and expected behavior for each topic. |
| Chapter 1 foundations (17-26) | Hybrid architecture, lumexup, output/comments, final/const, operators, null safety, match/switch/loops, strings, scope, ownership, and borrowing align with the v2 profile. | Added focused examples that separate value semantics, mutable state, ownership transfer, and borrowed access. |

## C.2 Expanded Lesson Examples

### 1. 00_language - Meet Lumex: language, uses and advantages

**Example:** A single typed function can be shared by CLI, backend, and adaptive UI targets.

```
module academy.welcome; fn greeting(name: String) -> String { "Hello, ${name} from Lumex" }; print(greeting("Asha"));
```

### 2. 00_sdk - The Rust SDK & Toolchain

**Example workflow:** Install, verify, create, format, analyze, test, and run a .lumex project.

```bash
lumexup install stable; lumex --version; lumex create hello_lumex; lumex fmt; lumex analyze; lumex test; lumex run
```

### 3. 00_ide - IDE UI & Navigation

**Example:** Open lib/main.lumex, use Go to Definition on calculate_total, inspect the Problems panel, and run the current target.

```
fn calculate_total(price: Decimal, qty: Int) -> Decimal { price * qty.to_decimal() }
```

### 4. 00_help - Help & Shortcuts

**Example:** Combine terminal help with contextual IDE help.

```
lumex help; lumex help build; lumex doc String; Ctrl+Shift+P -> Lumex: Show Keyword Help
```

### 5. 00_introduction - Welcome to Lumex

**Example:** Minimal source file with module declaration, function, binding, and output.

```
module lessons.intro; fn main() { let message = "Welcome to Lumex"; print(message) }
```

### 6. 01_syntax_basics - Variables & Bindings (let / state)

**Example:** Use let for a local binding and state for observable application state.

```
let product = "ORS"; state packed_sachets: Int = 0; packed_sachets = packed_sachets + 1; print("${product}: ${packed_sachets}")
```

### 7. 02_data_types - Data Types & Conversions

**Example:** Convert text safely before calculation.

```
let input: String = "25"; let qty: Int = input.parse_int()?; let total: Decimal = qty.to_decimal() * 0.54; print(total)
```

### 8. 02_control_flow - Conditions & Loops

**Example:** Classify values while iterating through a range.

```
for n in 1..=5 { if n % 2 == 0 { print("${n} even") } else { print("${n} odd") } }
```

### 9. 03_collections_strings - Strings, Lists & Maps

**Example:** Build a label from a list and retrieve a keyed value.

```
let lines = ["OMAG", "Volpak"]; let speeds = {"OMAG": 4500, "Volpak": 4200}; print("${lines.join(", ")} | OMAG=${speeds["OMAG"]}")
```

### 10. 04_functions_basics - Your First Functions

**Example:** Typed parameters and an explicit return type.

```
fn saved_minutes(old_minutes: Int, new_minutes: Int) -> Int { old_minutes - new_minutes }; print(saved_minutes(25, 5))
```

### 11. 05_tests_debug - Tests & Debugging

**Example:** Assert expected behavior and inspect the calculated value.

```
test "warm-up saving" { let saving = saved_minutes(25, 5); debug(saving); expect(saving).to_equal(20) }
```

### 12. 06_closures_higher_order - Closures & Higher-Order Functions

**Example:** Filter and transform a list with closures.

```
let values = [5, 12, 20, 3]; let doubled = values.filter(|x| x > 10).map(|x| x * 2); print(doubled)
```

### 13. 07_state_basics - State Basics with store

**Example:** Centralize mutable UI state in a store action.

```
store Counter { state value: Int = 0; action increment() { value = value + 1 } }; let counter = Counter(); counter.increment()
```

### 14. 08_ui_basics - Your First 240Hz Screen

**Example:** Declare an adaptive screen whose text observes store state.

```
view CounterScreen(counter: Counter) { LumexAdaptive { Column { Text("Count: ${counter.value}"); Button("Add", on_press: counter.increment) } } }
```

### 15. 09_files_errors - Files & Error Guards

**Example:** Propagate file errors with Result and the ? guard.

```
fn load_config(path: String) -> Result<String, IoError> { let text = File.read_text(path)?; Ok(text.trim()) }
```

### 16. 10_compiler_lsp - Compiler & LSP Internals

**Example:** Trace a source file through formatter, analyzer, AST, and compiler diagnostics.

```
lumex fmt lib/main.lumex; lumex analyze --emit-diagnostics=json; lumexc --emit-ast lib/main.lumex; lumexc build lib/main.lumex
```

### 17. c1_01 - Lumex HOME & Intro: hybrid architecture

**Example:** Keep domain logic platform-neutral and call it from an adaptive UI.

```
fn dose_label(name: String, grams: Decimal) -> String { "${name}: ${grams} g" }; view Home { Text(dose_label("Dextrose", 13.5)) }
```

### 18. c1_02 - Get Started: lumexup toolchain

**Example:** Pin and verify the project toolchain for reproducible builds.

```
lumexup install 2.0; lumexup default 2.0; lumexup show; lumex doctor; lumex build --release
```

### 19. c1_03 - Syntax, Output & Comments

**Example:** Use a module declaration, line comment, block comment, and interpolated output.

```
module lessons.syntax; // visible note; /* implementation note */ let batch = "B24001"; print("Released batch: ${batch}")
```

### 20. c1_04 - Variables, final, const & Constants

**Example:** Separate inferred local data, single-assignment runtime data, and compile-time constants.

```
let operator: String = "Asha"; let started_at = Clock.now(); const MAX_RETRY: Int = 3; print("${operator} | ${started_at} | ${MAX_RETRY}");
```

### 21. c1_05 - Data Types, Numbers & Type Conversion

**Example:** Avoid implicit narrowing by converting deliberately.

```
let sachets: Int = 4500; let minutes: Float64 = 15.0; let projected: Float64 = sachets.to_float64() * minutes; print(projected)
```

### 22. c1_06 - Operators: arithmetic to cascade

**Example:** Use arithmetic, comparison, null fallback, and cascade-style configuration.

```
let net = gross - reject; let status = net >= target ? "pass" : "review"; let label = optional_name ?? "Unknown"; let panel = Panel()..padding(16)..title(label)
```

### 23. c1_07 - Booleans, Null Safety & late

**Example:** Guard nullable data and initialize a required value before first use.

```
let nickname: String? = user.nickname; let display = nickname?.trim().is_not_empty() == true ? nickname! : "Guest"; late session: Session; session = Session.open()
```

### 24. c1_08 - Control Flow: if, match, and loops

**Example:** Select a risk label with match and stop a loop when a limit is reached.

```
let risk = match score { 0..=3 => "low", 4..=7 => "medium", _ => "high" }; for item in queue { if item.is_blocked { continue }; process(item); if processed >= 100 { break } }
```

### 25. c1_09 - Strings, Interpolation & Methods

**Example:** Normalize text, split it, and interpolate the cleaned value.

```
let raw = "  Lumex,SDK,IDE  "; let parts = raw.trim().split(",").map(|x| x.to_lowercase()); print("Topics: ${parts.join(" | ")}")
```

### 26. c1_10 - Scope, Ownership & Borrowing

**Example:** Borrow for read-only inspection, borrow mutably for a controlled update, and move ownership when transferring a value.

```
fn length_of(text: &String) -> Int { text.length }; fn append_ok(text: &mut String) { text.push(" OK") }; let report = String.from("Batch"); print(length_of(&report)); append_ok(&mut report); let archived = move report; print(archived)
```

## C.3 Level 1 Completion Criteria

A learner completes Level 1 when they can create and run a .lumex project, explain let/var/const and store state, use typed values and conversions, write control flow and collections, define and test fn functions, use closures and stores, build a basic adaptive view, handle Result-based file errors, interpret compiler/LSP diagnostics, and distinguish scope, ownership transfer, immutable borrowing, and mutable borrowing.

**Technical note:** The examples are instructional profiles aligned to the terminology and constructs consolidated in this guide. Any keyword that is not yet implemented by the current SDK must be marked by the IDE/LSP as unavailable rather than silently accepted.
