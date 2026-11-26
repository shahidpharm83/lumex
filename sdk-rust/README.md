# Lumex Rust SDK core profile

The Rust service implements an executable core language profile with interpreter
execution and a partial LLVM native object-file backend.

## Run locally

Start the Rust API and the IDE web server in separate terminals:

```powershell
npm run dev:rust
npm start
```

The Rust API listens on `127.0.0.1:8081` by default so it can run alongside the
IDE server on port `8080`. Set `LUMEX_PORT` to change the Rust API port. The
Node server proxies `/api/compile` to `LUMEX_RUST_COMPILE_URL` when set, or to
the default Rust endpoint. If the Rust service is unavailable, the proxy
returns an explicit failure instead of fabricated compile success.

## Supported core syntax

- Legacy core: `pubx fnx`, `fixv`/`mutv`, `giv`, `lx_model`/`lx_contract`/`lx_enum`, lists/maps, loops, matches, and built-ins.
- v11 compatibility subset (from `Lumex_sdk_version_2.docx`): `module`, namespace `import lumex.*`, `struct`, `fn`/`pub fn`/`quantum fn`, `let`/`state`, `return`, `store`/`screen`/`ui`/`adaptive` declaration overlays, and v11 type aliases (`Int`, `Float`, `Bool`, `String`, `Void`, `List<T>`, `Map<String,T>`).
- Signed/unsigned 32- and 64-bit integer types, 32- and 64-bit floats,
  booleans, strings, and `void`; checked `lx_cast_i32/i64/u32/u64/f32/f64`
  conversions between numeric types
- Arithmetic, comparisons, boolean operators, string concatenation, function
  calls, `if`/`else`, `while`, exclusive integer ranges
  (`for i in start..end`), list/map iteration (`for item in collection`),
  `break`, `continue`, and `giv` returns. Map iteration visits sorted string keys.
- Homogeneous lists of primitive, record, or enum values (`lx_list<T>`), literals,
  indexed reads and writes, `lx_list_len`, and functional `lx_list_append` /
  `lx_list_concat` operations that return new lists
- String-keyed homogeneous maps (`lx_map<lx_str, T>`), map literals, indexed
  reads and writes through `mutv` bindings, `lx_map_len`, and `lx_map_contains`
- `lx_print`, `print`, `lx_log_info`, `lx_log_warn`, `lx_log_error`, `lx_str`,
  `lx_str_len` (Unicode scalar count), trim/case/contains/prefix/suffix/replace/
  substring helpers (substring positions count Unicode scalar values), and
  `lx_platform_name`
- Relative source imports using `import "path/to/module.lumex"`; the compile
  request supplies imported files in its optional `modules` path-to-source map.

The `/api/compile` endpoint lexes and parses the entry source and provided
modules, checks types and mutability, then runs `main()` when present. For
example, a request may include `"modules": {"lib/math.lumex": "..."}` alongside
`"code"` and `"target"`. Imports resolve relative to the importing file and
must remain inside the project root. Missing modules, invalid paths, and import
cycles are reported as compile errors. The service does not read imported files
from disk. Its response includes diagnostics, interpreter output, a debug AST,
and a Base64-encoded target-specific relocatable object when native code
generation supports the whole program. The native subset currently supports
exported functions with integer/boolean/float parameters and returns,
integer/boolean/float constants, checked integer arithmetic, floating-point
arithmetic and comparisons, unary numeric negation, simple local
bindings/assignments, checked numeric casts, direct calls between Lumex
functions, and
straight-line returns and `if`/`else` branches with local-value merging or
returning paths, plus `while` and exclusive integer-range loops with `break`
and `continue`. Integer overflow, non-finite float results, invalid or
out-of-range numeric casts, and division errors trap in generated code.
Short-circuit boolean operators are lowered with branch semantics. Other
built-in calls and collection loops are not yet lowered.
Unsupported native constructs are reported in `native_diagnostics` and do not
invalidate successful interpreter compilation. `success` continues to
describe the interpreter/compiler result, while `native_codegen_status` is `emitted`,
`unsupported`, or `not_attempted`. Combined source is limited to
1 MiB, projects to 128 modules, and parsing to 128 levels of nesting. Lists and
maps are each limited to 4,096 items and 16 MiB of estimated value data.
Strings are limited to 1 MiB. Programs are bounded to 100,000 execution steps,
128 nested function calls, and 64 KiB of output.

Named native targets map Android to `aarch64-linux-android`, iOS to
`aarch64-apple-ios`, Web to `wasm32-unknown-unknown`, Embedded/IoT to
`thumbv7em-none-eabihf`, and HarmonyOS to `aarch64-unknown-linux-ohos`.
The native object generator uses LLVM (`llc`) to emit target object files for
supported targets. Install LLVM or ensure `llc` is on `PATH`; Rustup
`llvm-tools` is also detected automatically. Emitted outputs are relocatable
object files, not linked or installable apps; the IDE emulator renders the
selected Lumex UI source as a device preview.

In-place list growth, nested collections, non-string map keys, UI declarations,
async/concurrency, ownership checking, the broader `lx_001..lx_600` library,
and most native code generation remain outside this core profile.

Run the Rust unit tests with:

```powershell
cargo test --manifest-path sdk-rust/Cargo.toml
```
