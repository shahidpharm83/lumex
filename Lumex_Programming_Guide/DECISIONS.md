# Canonical Lumex Profile and Editorial Decisions

This file records the single canonical profile used by every chapter in this guide. It is derived from the Rust compiler in `sdk-rust/src/compiler.rs`, the editor's `health_check` language profile, the root `main.lumex` sample, and the built-in tutorial lessons. Where an older chapter, catalog, or appendix disagrees, the rules below win and the older form is marked legacy.

## 1. Canonical profile

| Area | Canonical form | Notes |
| --- | --- | --- |
| Source files | `.lumex` source, `.lumexb` compiled bundle | `.lumexb` is an output, not a source extension. |
| Block structure | Indentation only, 4 spaces per level | The lexer emits INDENT/DEDENT. Braces are not used for declaration, function, control-flow, store, or UI blocks. |
| Braces | Collection/map literals, enum declaration bodies, and compiler-required `match` arms only | Never use `{ ... }` to delimit an ordinary declaration, function, control-flow, store, or UI block. The current Rust core also requires braces for `match` and `lx_enum`; see §5. |
| Module | `module path.to.module` | One module declaration per source file. |
| Import | `import lumex.ui`, `import lumex.std`, `import "path/file.lumex"` | `use`, `pull`, and `pullx` are legacy. |
| Bindings | `const`, `let`, `var` | `state` is an accepted alias for `var`. |
| Functions | `fn name(param: Type) -> ReturnType` | `return value` for values, bare `return` for void exits. |
| Objects | `class Name` | `struct` is an accepted compiler alias, but `class` is the documented form. |
| State | `store Name` with plain typed fields | Use `var field: Type = value`; methods are `fn`. Do not use `@field` or `$computed` in canonical code. |
| UI roots | `pub screen Name`, `ui Name`, `adaptive Name` | `screen` and `ui` are the documented roots; `view` is legacy outside the state extension. |
| UI widgets | lowercase `snake_case` built-ins | Examples: `column`, `row`, `text`, `elevated_button`, `list_view`, `ui_input`, `scaffold`, `app_bar`. Custom widgets use `PascalCase`. |
| Types | `Int`, `Float`, `Bool`, `String`, `Array<T, N>`, `List<T>`, `Map<K, V>`, `Result<T, E>`, `T?` | Lowercase aliases are accepted but not documented as canonical: `i32`, `i64`, `u32`, `f32`, `f64`, `str`, `bool`, `bitflag`, `list`, `map`. `Result<T, E>` is a target-profile extension; the current core compiler rejects it (see §5). |
| Output | `print(...)` | `println` is legacy. `print` already writes a newline. |
| String building | `+` concatenation and `str(value)` conversion | Canonical code uses `"Total: " + str(total)`. `{expr}` and `${expr}` interpolation are legacy. |
| Null safety | `T?`, `?.`, `??` | Use `null` for the empty value. `T?`, `null`, and `??` are compiler-core; `?.` is a target-profile extension not yet implemented by the current core (see §5). |
| Colors | `#RRGGBB` or a named color token | `$` is not used for colors because `$` is not canonical. |
| CLI | `lumex init`, `check`, `test`, `sim`, `build`, `ide`, `run`, `fmt`, `install` | `create` is a legacy alias for `init`; `analyze` is a legacy alias for `check`. |
| Project layout | `lumex.toml`, `lib/main.lumex`, `lib/shared`, `lib/frontend`, `lib/backend`, platform folders, `assets`, `test` | `src/main.lumex` and `client/entries/` are legacy. |
| Keyword catalogs | `001-600` in Section 5, `601-1200` in Section 7 | Stage 1 and Appendix A are historical alternate catalogs and do not define a third numbering. |

## 2. Canonical style example (target profile)

This example shows canonical spelling, naming, indentation, and layout. It deliberately uses target-profile extensions that the current Rust core does not yet execute: method-style list helpers (`catalog.sum`, `cart.add`), `.length`, named constructor arguments (`CartItem(product: ..., qty: ...)`), and store runtime access (`ShopStore.addToCart`). See §5 for the compiler-core equivalents. When an example must run on the current SDK, rewrite those calls to positional arguments and core helpers such as `lx_list_append`/`lx_list_len`, or move the logic into ordinary functions.

```lumex
module shop.checkout

import lumex.ui
import lumex.std

class Product
    id: String
    name: String
    price: Float

class CartItem
    product: Product
    qty: Int

store ShopStore
    var catalog: List<Product> = []
    var cart: List<CartItem> = []

    fn subtotal() -> Float
        return catalog.sum(item => item.product.price * item.qty)

    fn addToCart(product: Product) -> Void
        cart.add(CartItem(product: product, qty: 1))

ui ProductCard(product: Product)
    column
        text product.name
        text "Price: " + str(product.price)
        elevated_button "Add to cart" -> ShopStore.addToCart(product)

pub screen ShopScreen
    column
        text "Items: " + str(ShopStore.cart.length)
        list_view ShopStore.catalog as product
            ProductCard(product)
        ui_input value: ShopStore.voucherInput
        elevated_button "Apply voucher" -> ShopStore.applyVoucher()
        text ShopStore.message ?? "Ready"
```

## 3. Legacy-to-canonical mapping

| Legacy form | Canonical replacement |
| --- | --- |
| `use lumex.core` | `import lumex.std` |
| `pullx` / `pull` | `import` |
| `pubx fnx` | `pub fn` |
| `fixv` / `final` | `const` or `let` |
| `mutv` | `var` |
| `struct Name { ... }` | `class Name` with an indented body |
| `model Name` | `class Name` |
| `state name: Type = value` | `var name: Type = value` |
| `@field: Type = value` in a store | `var field: Type = value` |
| `$computed: Type = ...` in a store | `fn computed() -> Type` |
| `action` / `reduce` blocks | `fn` methods inside the store |
| `component Name` | `ui Name` |
| `btn` / `button` | `elevated_button` (or `text_button`, `icon_button`) |
| `col` | `column` |
| `list` widget | `list_view` |
| `input` widget | `ui_input` |
| `println(...)` | `print(...)` |
| `str` type | `String` |
| `f64` / `f32` | `Float` |
| `u32` / `i64` / `i32` | `Int` |
| `bitflag` / `bool` | `Bool` |
| `list<T>` / `map<K, V>` | `List<T>` / `Map<K, V>` |
| `"Hello {name}"` | `"Hello " + str(name)` |
| `"Hello ${name}"` | `"Hello " + str(name)` |
| `lumex create` | `lumex init` |
| `lumex analyze` | `lumex check` |
| `src/main.lumex` | `lib/main.lumex` |
| `client/entries/android_main.lumex` | `android/android_main.lumex` |
| `frontend/app.lumex` | `lib/frontend/app.lumex` |

## 4. Extensions that are specified but not compiler-core

The Rust core compiler implements the core subset in §5, not every construct in §1. The following Edition 2.0 design concepts and syntax forms are retained as specification extensions and must not be presented as current compiler-core syntax:

- `action`, `reduce`, `view`, `tx`, `insert`
- `model`, `train`, `infer`, `Tensor<Float>`
- `contract`, `quantum`, `qubit`, `gate`
- `async` / `await`, `spawn`, channels and worker pools beyond the built-in runtime helpers
- `Set<T>` and `set_*` helpers where a runtime build exposes them; compiler-core code models the same data with `List<T>` or `Map<K, V>`
- `Result<T, E>`, `Ok`, `Err`, and the `?` propagation operator
- named call arguments, default parameter values, and optional call arguments
- field-named record/class literals such as `Product { code: ..., name: ... }`
- inclusive ranges `start..=end`
- indentation-style `match`, integer/string match arms, and `if`/`match` used as value-producing expressions
- `enum Name { ... }` source declarations; the current core recognizes `lx_enum Name { ... }`
- tuples, tuple types, and tuple indexing
- generic functions, generic records, and trait constraints such as `<T>` or `<T: Printable>`
- `impl` blocks, traits, class methods, and `self`
- `try`/`finally` cleanup blocks
- store runtime access from ordinary functions; store declarations are UI overlays in the current core
- `?.` safe navigation
- method-style stdlib helpers such as `.push`, `.length`, `.append`, `.trim`, `.sum`, and closure values such as `item => expression`
- mixed numeric arithmetic such as `Float * Int`; the current core requires matching numeric types or an explicit cast
- `range(...)`
- Networking, filesystem, database, and WebSocket helper functions that are not in the core catalog
- Hardware routing, AGI UI contracts, and the 601-1200 widget catalog unless a specific runtime build exposes them

Examples that use these constructs must be labelled as design or catalog material. They are not part of the compiler-core profile and must not contradict the canonical forms above.

## 5. Compiler-core compatibility matrix

Verified against `sdk-rust` through `POST /api/compile` on 2026-12-04. The target profile is the full documented language; the current core is what this SDK build accepts today.

| Feature | Target profile | Current Rust core |
| --- | --- | --- |
| 4-space indentation, `module`, `import` | Canonical | Supported |
| `const` / `let` / `var`, `fn`, `return` | Canonical | Supported |
| `class` fields and positional construction | Canonical | Supported (`class` aliases `struct`/record) |
| `class` methods, `self`, `impl` blocks, and traits | Canonical | Spec extension; records expose fields only |
| Generic functions, generic records, and trait constraints | Canonical | Spec extension; core has no generics |
| `try` / `finally` cleanup | Canonical | Spec extension; core has no cleanup blocks |
| `store`, `ui`, `screen`, `adaptive` declarations | Canonical | Parsed as opaque UI overlays; no runtime execution |
| Store access from ordinary code (`ShopStore.field`, `ShopStore.fn()`) | Canonical | Spec extension; works only as a UI overlay reference |
| `Int`, `Float`, `Bool`, `String`, `List<T>`, `Map<String, V>`, `T?` | Canonical | Supported; map keys must be `String` |
| `Result<T, E>`, `Ok`, `Err`, `?` | Canonical | Spec extension; core rejects the `Result` type |
| `null`, `T?`, `??` | Canonical | Supported |
| `?.` safe navigation | Canonical | Spec extension; core parser rejects `?.` |
| `if` / `else`, `while`, `for ... in`, list/map indexing | Canonical | Supported |
| Exclusive range `start..end` | Canonical | Supported (end excluded) |
| Inclusive range `start..=end` | Canonical | Spec extension; core rejects `..=` |
| Indentation-style `match` | Canonical | Spec extension; core requires `{ ... }` arms |
| `if` or `match` used as a value expression | Canonical | Spec extension; core supports statement blocks only |
| Enum pattern matching | Canonical | Supported only for compiler-recognized enum types |
| `enum Name { ... }` declaration | Canonical | Spec extension; core recognizes `lx_enum Name { ... }` |
| Positional call arguments | Canonical | Supported |
| Named or default call arguments (`f(x: 1)`, `f(x: Int = 1)`) | Canonical | Spec extension; core requires positional arguments with explicit values |
| Field-named record literal (`Product { code: ... }`) | Canonical | Spec extension; core constructs with positional `Product(...)` |
| Tuples, tuple types, tuple indexing | Canonical | Spec extension; core has records and lists only |
| `&&`, `||`, `!` logical operators | Canonical | Supported |
| Mixed numeric arithmetic (`Float * Int`) | Used in some lessons | Spec extension; core requires matching numeric types or an explicit cast |
| `print`, `str`, `str_trim`, `str_to_upper`, `str_contains`, and related `str_*` helpers | Canonical | Supported |
| Method-style stdlib (`.push`, `.length`, `.append`, `.trim`, `.sum`) | Canonical | Spec extension; core uses `lx_list_append`, `lx_list_len`, `str_trim`, and explicit loops/functions |
| `Set<T>`, `range(...)` | Canonical | Spec extension; core uses `List`/`Map` and `start..end` |
| Closure values (`item => expression`) | Canonical | Spec extension; arrows are supported in `match` arms only |
| `fn main()` entry point | Canonical | Supported; top-level statements after declarations are not |

When a tutorial must run on the current SDK, use the "Current Rust core" column. When documenting the target language, keep the canonical forms and label the section as target profile.

## 6. Editorial rules for this guide

1. Every normative example uses indentation-only blocks with 4-space steps.
2. Every normative example uses `import`, `class`, `const`/`let`/`var`, `fn`, `print`, and `+`/`str()` string building.
3. Legacy syntax may appear only inside a chapter that carries a clear `Legacy` or `Historical` banner.
4. A catalog may keep implementation names that are not yet in the compiler, but its type notation must use canonical spellings or carry a legacy banner.
5. File paths, CLI commands, and project layout must match the canonical layout above.
6. When two chapters disagree, this file and Section 10 govern; if this file is silent, the Rust compiler governs.
7. Examples that use target-profile extensions must carry or inherit a note pointing to §4 and §5; examples intended to run on the current SDK must use the compiler-core column.
8. Before publishing, run `python scripts/check_guide_snippets.py` from the repository root. It compiles canonical guide snippets through `/api/compile`, reports covered target-profile failures, and fails only on snippets without a compatibility note or known extension pattern. Use `--audit-covered` to fail on covered failures that could not be matched to a known extension; this catches real typos hidden by a broad compatibility note.
