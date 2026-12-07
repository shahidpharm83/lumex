# Section 1: Clean Indentation Grammar & 80-Character AST Formatter (lumex fmt)

## 1.1 Core Syntax & Indentation Grammar Specification (For Rust Lexer/Parser)

**Block Structure and Canonical Formatting:** Lumex Edition 2.0 uses indentation-only blocks with 4 spaces per level. The lexer emits INDENT/DEDENT tokens for declaration, function, control-flow, store, and UI bodies. Braces are not used to delimit code blocks; they remain valid only inside collection/map literals when a literal form is required. The canonical formatter uses 4-space indentation and must preserve the INDENT/DEDENT hierarchy. All examples must preserve explicit type information and unambiguous ownership of UI properties and child nodes.

**Property vs. Child Node Disambiguation:** Inside a UI declaration, a line matching **<identifier>: <expression>** is a property. A line beginning with a widget, layout, control, conditional, or loop keyword is a child UI node. Canonical strings use `+` concatenation and `str(value)` conversion, not `{expression}` or `${expression}` interpolation. Computed values are ordinary named functions or bindings; `$`, `@`, and `#` are not declaration prefixes. The **#** character is reserved for hexadecimal colors and gradients.

**Core Keywords and Bindings:** The authoritative compiler-core reserved vocabulary is: module, import, class, extends, super, self, public, pub, private, restricted, fn, let, const, var, if, else, while, for, in, break, continue, return, match, true, false, null, as, is, store, screen, ui, and adaptive. The compiler also accepts `struct` as an alias of `class` and `state` as an alias of `var`; new documentation uses `class` and `var`. Identifiers such as print, length, map, Clock.now, and file or network operations are library functions or methods, not reserved keywords. The advanced Edition 2.0 design words action, reduce, view, tx, insert, model, train, and infer are specification extensions, not compiler-core keywords.

### 1.1.1 Approved Keyword Mapping

**Normative mapping:** The following mappings define the approved current Lumex syntax for new code and for migration of legacy examples. Where a legacy form differs, the current form shall be used.

| Legacy form | Approved current form |
| --- | --- |
| use lumex.core | import lumex.std |
| pull / pullx | import |
| pubx fnx main | pub fn main |
| struct Product { ... } | class Product with an indented body |
| model Product { ... } | class Product with an indented body |
| state name: Type = value | var name: Type = value |
| cart: List<CartItem> | var cart: List<CartItem> = [] |
| @cart: List<CartItem> = [] | var cart: List<CartItem> = [] |
| $subtotal: Float = ... | fn subtotal() -> Float |
| function addToCart(product: Product) | fn addToCart(product: Product) -> Void |
| component ProductCard { ... } | ui ProductCard(product: Product) |
| button "Save" -> action() | elevated_button "Save" -> action() |
| screen ShopScreen { ... } | pub screen ShopScreen |
| println("Hello") | print("Hello") |
| "Score: {score}" | "Score: " + str(score) |
| "Score: ${score}" | "Score: " + str(score) |
| frontend/app.lumex | lib/frontend/app.lumex |
| src/main.lumex | lib/main.lumex |
| client/entries/android_main.lumex | android/android_main.lumex |

## 1.2 Auto-Formatter Rules (`lumex fmt` on Save)

- **Indentation Rule:** Every block increases indentation by 4 spaces. The formatter emits INDENT/DEDENT information and never inserts braces.

- **80-Character Line Wrap Rule:** If a node or call with inline properties fits within 80 columns (`text "Score: " + str(score) size: 24 color: blue`), `lumex fmt` keeps it on one line. If it exceeds 80 columns, `lumex fmt` breaks every `key: value` property onto its own line indented by +4 spaces.

- **Strict Semantic Preservation (AST Round-Trip Verification):** `lumex fmt` parses source -> builds AST -> pretty-prints canonical code -> re-parses the output -> asserts 100% AST equality before writing to disk. Formatting can never alter program semantics or indentation hierarchy.
