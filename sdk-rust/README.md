# Lumex Rust SDK core profile

The Rust service implements an executable core language profile with interpreter
execution and a partial LLVM native object-file backend.

## Run locally

Start the Rust API and the IDE web server in separate terminals:

```powershell
npm run dev:rust
npm run dev:electron
```

The Rust API listens on `127.0.0.1:8081` by default so it can run alongside the
IDE server on port `8080`. Set `LUMEX_PORT` to change the Rust API port. The
Node server proxies `/api/compile` to `LUMEX_RUST_COMPILE_URL` when set, or to
the default Rust endpoint. If the Rust service is unavailable, the proxy
returns an explicit failure instead of fabricated compile success.

## CLI run and build targets

`lumex run` always runs in hot-reload mode. If no platform is specified, it
prompts for Android, Embedded/IoT, iOS, Harmony OS, Linux, macOS, Web, or Windows.
Lumex source files are recompiled and rerun when they change; press Ctrl+C to
stop. `lumex build` also prompts when no platform is specified and builds in
debug mode by default. Specify `--release` or `--debug` to choose the build mode.

```powershell
lumex run                         # prompt for platform; hot reload
lumex run --windows               # Windows; hot reload
lumex build                       # prompt for platform; debug build
lumex build --windows --release   # Windows release build
lumex build --web --debug         # Web debug build
```

Platform flags are `--android`, `--embedded`, `--ios`, `--harmony`, `--linux`,
`--macos`, `--web`, and `--windows`. Alternatively, pass `--platform <name>` (or
`--target <name>`). Any explicit platform skips the menu. `--all` runs or builds
all supported targets without prompting. An optional source file can follow the
command and flags; it defaults to `main.lumex`.

`lumex create my-project` scaffolds a new project using `my-project` as its
folder and app name. `lumex create .` scaffolds the current directory and infers
the app name from that directory; creation refuses to overwrite a non-empty
folder. `lumex clean` removes only the project's `target`, `build`, `dist`, and
`.lumex/cache` or `.lumex/tmp` generated directories. The existing
`lumex init <directory> --name <name>` form remains available.

## Virtual device images

Real OS images are licensed, multi-GB artifacts. The Rust service installs,
imports, and manages them but never generates an operating system from code. It
does not call `sdkmanager`, `avdmanager`, Xcode, or any other vendor CLI:

- `POST /api/vdevices/status` with `{ "platform": "android" }` (or `all`) reports
  platforms, images, virtual devices, jobs, storage, and limits.
- `POST /api/vdevices/images/register` registers a licensed local bundle path or
  download URL for a platform: `{ "platform": "ios", "name": "...", "path": "...", "url": "...", "version": "...", "arch": "...", "sha256": "..." }`.
- `POST /api/vdevices/images/install` downloads an artifact in Rust with
  progress, optional SHA-256 verification, size/time limits, and optional host
  allowlisting. Pass either `{ "id": "..." }` or the full image fields including
  `platform`, `name`, and `url`. Poll `POST /api/vdevices/job` with `{ "id": "..." }`
  for progress, or cancel with `POST /api/vdevices/cancel`.
- `POST /api/vdevices/images/remove` removes an image record and its virtual
  devices. Local artifact files are not deleted.
- `POST /api/vdevices/create` creates a virtual-device descriptor from an
  installed image: `{ "platform": "...", "image_id": "...", "name": "...", "profile": "phone" }`.
  `POST /api/vdevices/delete` removes one. `POST /api/vdevices/set-active` with
  `{ "platform": "...", "name": "...", "active": true|false }` toggles a device's
  active state. Status exposes `api_version`, `os_version`, and `active` for each
  device, plus `started_at` on download jobs for elapsed/remaining-time display.
- `POST /api/vdevices/catalog/refresh` fetches real Android system-image entries
  from eight official Google `sys-img` feeds (AOSP, Google APIs, Play Store,
  tablet, TV, and Wear), keeps Android 12/API 31+, filters images to the detected
  host ABI (`x86_64`, `arm64-v8a`, `x86`, or `armeabi-v7a`), and merges optional
  JSON catalog entries from `LUMEX_VDEVICE_CATALOG_URL`. It also adds a version
  catalog: iOS 27/26/18/17/16, macOS 27/26, Windows 11 only, HarmonyOS 7/6/5/4/3,
  Linux 7.3/6.18/6.12/6.6/6.1, and Zephyr 4.5/4.4/4.3/3.7/3.6. Send
  `{ "force": true }` to bypass the 15-minute cache. Results are reported per
  platform with installed/downloading status. Licensed vendor images for iOS,
  macOS, Windows, and HarmonyOS have no legal public feed and must be supplied by
  URL or local bundle.

Supported platform ids: `android`, `ios`, `macos`, `windows`, `linux`,
`harmonyos`, and `embedded`. All routes are exposed by the Node HTTP bridge, so
Electron and the browser use the same backend. In the IDE, open the emulator side
toolbar and click the toolbox button (Virtual Device Manager) to switch between
platform tabs, refresh the online catalog, download real artifacts, and create or
select virtual devices. The toolbar is right-aligned and vertically scrollable;
the real Android AVD button was removed.

Configuration: `LUMEX_VDEVICE_STORAGE_DIR` defaults to `sdk-rust/virtual-devices`;
`LUMEX_VDEVICE_CATALOG_URL` points to an optional JSON catalog;
`LUMEX_VDEVICE_MAX_DOWNLOAD_BYTES` defaults to 8 GiB;
`LUMEX_VDEVICE_DOWNLOAD_TIMEOUT_SECS` defaults to 1,800 seconds; and
`LUMEX_VDEVICE_DOWNLOAD_HOSTS` is an optional comma-separated host allowlist.
You must have the rights to every artifact you register or download.

## AI coding agent

The IDE agent grounds answers in the canonical profile in
`Lumex_Programming_Guide/DECISIONS.md`, the normative syntax profile, the Rust
profile, the canonical `main.lumex` example, the compiler, native codegen, and
the IDE server. The v11 master specification is retained as historical background.
It can call `openai`, `gemini`, `xai` (Grok), `anthropic` (Claude), `alibaba`
(Qwen), and `deepseek`. Use the four icons above the agent chat to open the AI
provider console for provider selection, model/base URL editing, server-side API
key management, and token usage statistics. Set the matching key in the repository
`.env`, such as `LUMEX_AI_GEMINI_API_KEY` or `LUMEX_AI_DEEPSEEK_API_KEY`.
`LUMEX_AI_PROVIDER` sets the startup default.
Provider base URLs and model IDs can be overridden with the matching
`LUMEX_AI_<PROVIDER>_BASE_URL` and `LUMEX_AI_<PROVIDER>_MODEL` values. Keys are
read only by the Rust service and are never returned by `/api/agent/status`.

The agent accepts `provider`, `model`, `target`, and `auto_fix` in addition to the
existing prompt, language, code, diagnostics, and history fields. With
`auto_fix` enabled, generated complete programs are compiled through the Lumex
SDK compiler; on failure the agent receives the diagnostics and makes one repair
attempt. Each answer reports the selected provider, retrieved SDK passages, and
the validation result. `LUMEX_AI_EMBEDDING_PROVIDER` chooses the RAG embedding
backend; lexical retrieval is used automatically when no embedding key is set.

## Lumex UI widget library

The lightweight `lumex-ui-renderer` crate under `sdk-rust/ui-renderer` exposes
the shared UI runtime and platform adapters; the Windows renderer is available
on Windows targets. Build a Web bundle from a `.lumex` screen with:

```powershell
cargo run --manifest-path sdk-rust/ui-renderer/Cargo.toml --bin lumex-ui -- `
  --manifest lumex_projects/lumex_tutorial/lumex.toml `
  --platform web --serve
```

The Web renderer and server use only the Rust standard library. Pass
`--output DIR` instead of `--serve` to generate deployable Web assets.
To build a standalone Windows app executable from a project manifest, run this
from the project directory:

```powershell
cargo run --manifest-path ..\..\sdk-rust\ui-renderer\Cargo.toml --bin lumex-ui -- `
  --manifest lumex.toml --platform windows --build --output build\lumex_tutorial.exe
```

The SDK generates and compiles the app bootstrap internally; projects need no
platform-specific Cargo manifest or local build script. Additional targets
still need concrete platform renderers.

The Rust SDK exposes a structured Lumex UI widget catalog that is separate from
the demo source templates. Detailed constructor properties and events come from
`flutter_3_47_widgets_api.txt`, including constructor variants. The full public
widget inventory comes from the official `flutter/tools_metadata` widget catalog
and official class pages for newer widgets, merged with Lumex-only
aliases that are not present in the Flutter reference. Widget names are
PascalCase; properties and events are camelCase and each definition marks
whether it is `required` or optional. The optional `key` property is present on
every generated widget except widgets where the source marks it as required.
Official metadata also records `parent`, `library`, and `abstract` status.

- `GET /api/ui/widgets` returns the catalog with `name`, `lumexCall`, `category`,
  `childMode`, `properties`, `events`, `parent`, `library`, and `abstract`;
  `lumexCall` is the PascalCase widget name itself, matching `name`.
- `POST /api/ui/widgets/validate` accepts `{ "widget": "ElevatedButton", "properties": ["child"], "events": ["onPressed"] }` and reports missing required and unknown members.
- The IDE proxy exposes the same routes, and `window.lumexUiLibrary.catalog()` /
  `window.lumexUiLibrary.validate(usage)` are available to the editor and agent.

## Canonical syntax and compiler subset

The normative sources are `Lumex_Programming_Guide/DECISIONS.md` and
`Lumex_Programming_Guide/13_section-10-normative-lumex-syntax-profile.md`.
Source files use `.lumex`; compiled bundles are named `.lumexb`. Canonical Edition
2.0 uses indentation-only blocks with 4 spaces per level: braces do not delimit
declarations, functions, control flow, stores, or UI. Braces remain only for
collection/map literals, enum bodies, and current-core `match` arms. Canonical
spelling is `module` / `import`, typed `const` / `let` / `var`, `fn` or `pub fn`
with explicit `return`, `class` with typed fields, `store` with `var` fields,
`pub screen` / `ui` / `adaptive`, `print`, and `+` / `str(value)` string building.

The Rust compiler currently verifies the core subset below. It also accepts
legacy brace and alias forms for compatibility, but new SDK code should use the
canonical profile. The full target-versus-core matrix is in `DECISIONS.md` §5.

- Core subset: `module`, `import`, `class` (field-only record alias), `const`
  (immutable binding), `let` (immutable local), `var` (mutable binding), `fn` /
  `return`, `store` / `screen` / `ui` declaration overlays, and the types `Int`,
  `Float`, `Bool`, `String`, `Void`, `List<T>`, `Map<String, T>`, and `T?`.
- Core behavior: positional constructors and calls, `null` / `??`, `if` /
  `else`, `while`, exclusive ranges (`start..end`), list/map iteration,
  `break` / `continue`, `&&` / `||` / `!`, matching numeric types or explicit
  `lx_cast_*` conversions, and verified `lx_*`, `str_*`, list, and map helpers.
- Target-profile extensions: `Result<T, E>` / `Ok` / `Err` / `?`, named or
  default arguments, inclusive ranges (`start..=end`), indentation `match`,
  `enum Name`, tuples, field-named record literals, `if` / `match` value
  expressions, generics, `impl` / traits / class methods / `self`, `try` /
  `finally`, store runtime access, `?.`, method-style helpers, closures,
  `Set<T>`, `range(...)`, mixed numeric arithmetic, `Array<T, N>`,
  `Tensor<Float>`, `action` / `reduce` / `view`, `tx` / `insert`,
  `model` / `train` / `infer`, async/concurrency, `quantum`, `adaptive`, and Web3.
  Use them only when the compiler or runtime reports support.
- Legacy compatibility: `pubx fnx`, `fixv` / `mutv`, `giv`, `state`, `struct`,
  `contract`, `lx_model`, `lx_contract`, `lx_enum`, `pullx`, `use`, `@`, `$`,
  `println`, lowercase type aliases, and `lx_*` library calls remain accepted
  where the compiler verifies them. They are not the preferred spelling.
- Naming rules enforced as compile errors: variables use camelCase, lowercase snake_case, or a lowercase single word; functions use camelCase or lowercase snake_case; UI widget calls, widget names, store names, and screen names use PascalCase. Project filenames and folder names use camelCase, lowercase snake_case, or a lowercase single word; file extensions stay lowercase.
- Signed/unsigned 32- and 64-bit integer types, 32- and 64-bit floats,
  booleans, strings, and `Void`/`void`; checked `lx_cast_i32/i64/u32/u64/f32/f64`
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
- `print`, `lx_print`, `lx_log_info`, `lx_log_warn`, `lx_log_error`, `str` /
  `lx_str`, `lx_str_len` (Unicode scalar count), trim/case/contains/prefix/suffix/replace/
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
