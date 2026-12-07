# Section 11: Legacy-to-Current Migration Map

| Legacy form | Current form used in the e-commerce reference |
| --- | --- |
| use lumex.core | import lumex.std |
| pull / pullx | import |
| pubx fnx main | pub fn main |
| model Product { ... } | class Product with an indented body |
| struct Product { ... } | class Product with an indented body |
| state name: Type = value | var name: Type = value |
| cart: List<CartItem> | var cart: List<CartItem> = [] |
| @cart: List<CartItem> = [] | var cart: List<CartItem> = [] |
| $subtotal: Float = ... | fn subtotal() -> Float |
| action / reduce blocks | fn methods inside the store |
| function addToCart(product: Product) | fn addToCart(product: Product) -> Void |
| const code = ... | const code = voucherInput.trim().toUpperCase() |
| component ProductCard { ... } | ui ProductCard(product: Product) |
| button "Save" -> action() | elevated_button "Save" -> action() |
| col { ... } | column with an indented body |
| list ... { ... } | list_view ... with an indented body |
| input value: ... | ui_input value: ... |
| screen ShopScreen { ... } | pub screen ShopScreen |
| println(...) | print(...) |
| "Total: {total}" | "Total: " + str(total) |
| "Total: ${total}" | "Total: " + str(total) |
| item \|> ... or \|item\| ... | item => ... |
| str / f64 / u32 / bitflag | String / Float / Int / Bool |
| frontend/app.lumex | lib/frontend/app.lumex |
| src/main.lumex | lib/main.lumex |
| client/entries/android_main.lumex | android/android_main.lumex |
| lumex create | lumex init |
| lumex analyze | lumex check |
