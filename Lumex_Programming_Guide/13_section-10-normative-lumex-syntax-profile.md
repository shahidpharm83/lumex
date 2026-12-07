# Section 10: Normative Lumex Syntax Profile

**Normative rule:** Every implementation example, project path, compiler rule, SDK sample, UI declaration, quantum routine, and migration mapping in this specification shall use `.lumex` files and the canonical forms below: indentation-only blocks with 4-space steps, `module`, `import`, `class`, `let`/`const`/`var`, `fn`, `return`, `store`, and `pub screen`/`ui`/`adaptive`. Any remaining `use`, `pull`, `pullx`, `@`, `$`, brace-delimited code blocks, `println`, or interpolation syntax is non-normative legacy text and shall be converted before compilation.

> **Compiler note:** This profile is the target Edition 2.0 language. The current Rust core implements only the subset in [DECISIONS.md §5](DECISIONS.md#5-compiler-core-compatibility-matrix). The e-commerce reference below uses target-profile extensions — named constructor arguments, `Result`/`?`, method-style list helpers, `?.`, and store runtime access. For current-SDK execution, use positional arguments, `T?`/`null`/`??` without `?.`, `lx_list_append`/`lx_list_len`, `str_*` helpers, and ordinary functions instead of store runtime calls.

| Concept | Normative syntax | Rule |
| --- | --- | --- |
| Source extension | `.lumex` | All Lumex source files use the `.lumex` extension. |
| Blocks | 4-space indentation | Lexer emits INDENT/DEDENT; braces do not delimit code blocks. |
| Import | `import lumex.std` | Canonical import form. Replaces `use`, `pull`, and `pullx`. |
| Local binding | `let name: Type = value` | `const` is the compile-time immutable form; `var` is mutable. |
| Mutable binding | `var name: Type = value` | `state` is a compiler alias, not the documented form. |
| Persistent store state | `store Name` with `var field: Type = value` | Plain typed fields. `@field` and `$computed` are legacy. |
| Derived value | `fn name() -> Type` | Use a named function or binding; no `$` prefix. |
| Model | `class Name` with typed fields | `struct` is a compiler alias; documentation uses `class`. |
| Interface | `contract Name` | Specification extension until implemented by the compiler. |
| Return | `return value` | Use bare `return` for an early exit from a void function. |
| UI declaration | `pub screen Name` / `ui Name(...)` / `adaptive Name` | `view` is legacy outside the state extension. |
| Events | `on_tap: () =>` | Event property followed by an indented callback body. |
| Closures | `item => expression` | The `|x| expression` form is legacy. |
| Null safety | `T?`, `?.`, `??` | Target-profile notation. `T?`, `null`, and `??` are compiler-core; `?.` is not yet implemented by the current core. |
| Color | `#RRGGBB` or named token | Colors do not use `$`. |
| Output | `print(...)` | `println` is legacy; `print` writes a newline. |
| String building | `+` and `str(value)` | `{expr}` and `${expr}` interpolation are legacy. |

## 10.1 Updated Full-Stack E-Commerce Reference

This reference aligns file names, declarations, state, computed values, functions, UI components, events, null handling, colors, concurrency, and formatting with the normative Lumex syntax defined in this specification.

```lumex
module shop.ecommerce

import lumex.ui
import lumex.std

class Product
    id: String
    name: String
    category: String
    price: Float
    rating: Float
    flash: Bool
    eta: String
    badgeNote: String?

class CartItem
    product: Product
    qty: Int

class Order
    id: String
    buyer: String
    phone: String
    address: String
    paymentMethod: String
    voucherApplied: String?
    total: Float
    status: String

store ShopStore
    var catalog: List<Product> = []
    var cart: List<CartItem> = []
    var orders: List<Order> = []
    var voucherInput: String = ""
    var appliedVoucher: String? = null
    var discount: Float = 0.0
    var paymentMethod: String = "bKash"
    var message: String? = null

    fn subtotal() -> Float
        return cart.sum(item => item.product.price * item.qty)

    fn grandTotal() -> Float
        return math_max(0.0, subtotal() - discount)

    fn cartCount() -> Int
        return cart.sum(item => item.qty)

    fn addToCart(product: Product) -> Void
        cart.add(CartItem(product: product, qty: 1))

    fn applyVoucher() -> Void
        const code = voucherInput.trim().toUpperCase()
        discount = code == "LUMEX10" ? subtotal() * 0.10 : 0.0
        appliedVoucher = discount > 0 ? code : null

    fn placeOrder() -> Void
        const result = submit_order(cart, grandTotal(), paymentMethod)
        message = result?.message ?? "Order submitted"

ui ProductCard(product: Product)
    column
        text product.name
        text "৳" + str(product.price)
        text product.badgeNote ?? "Standard delivery"
        elevated_button "Add to cart" -> ShopStore.addToCart(product)
        color: product.flash ? #FF3C7A : #0F766E

pub screen ShopScreen
    column
        text "Cart (" + str(ShopStore.cartCount()) + ")"
        list_view ShopStore.catalog as product
            ProductCard(product)
        ui_input value: ShopStore.voucherInput
        elevated_button "Apply voucher" -> ShopStore.applyVoucher()
        text ShopStore.message ?? "Ready"
        elevated_button "Place order" -> ShopStore.placeOrder()
```
