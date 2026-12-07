fullTutorials.push(
    {
        id: '11_variables_mastery', icon: 'fa-code',
        titles: { en:'Complete Guide · Variables & Bindings' },
        summaries: { en:'Every binding form, scope rule, and naming rule for Lumex variables' },
        steps: [
            'public exposes functions, stores, screens and models',
            'let creates an immutable local binding',
            'var creates a mutable local binding',
            'let is accepted for ordinary local bindings',
            'state stores persistent state inside a store',
            'Use the reference panel for every supported binding form'
        ],
        reference: VARIABLE_REFERENCE,
        code:`module lessons.l11_variables_mastery

// tutorials/11_variables_mastery.lumex
store VariableStore {
  state owner: String = "Ada"
  state visits: Int = 1
}

fn main() -> String {
  let app_name: String = "Lumex"
  let local_count: Int = 2
  var total: Int = local_count + 3
  total = total + 1
  print(app_name + ":" + str(total))
  return app_name
}`
    },
    {
        id: '12_data_types_mastery', icon: 'fa-database',
        titles: { en:'Complete Guide · Data Types' },
        summaries: { en:'All primitive types, aliases, generics and typed constant families' },
        steps: [
            'Integers: Int',
            'Floats: Float',
            'Booleans: Bool / Bool',
            'Text: String with str/string/String aliases',
            'Collections: List<T> and Map<String, V>',
            'Icons and colors are typed string constants'
        ],
        reference: TYPE_REFERENCE,
        code:`module lessons.l12_data_types_mastery

// tutorials/12_data_types_mastery.lumex
fn types_demo() -> String {
  let count: Int = 7
  let big: Int = 9000000
  let unsigned: Int = 42
  let huge: Int = 2147483647
  let ratio: Float = 1.5
  let precise: Float = 3.14159
  let ready: Bool = true
  let label: String = "types"
  let values: List<Int> = [1, 2, 3]
  let scores: Map<String, Int> = {"a": 1}
  print(label + "=" + str(count) + " ready=" + str(ready))
  return label
}

fn main() -> String { return types_demo() }`
    },
    {
        id: '13_functions_mastery', icon: 'fa-function',
        titles: { en:'Complete Guide · Functions & All 1,200 SDK Symbols' },
        summaries: { en:'Function forms plus the entire generated SDK symbol catalog with signatures' },
        steps: [
            'Declare functions with fn and explicit return types',
            'Return values with return; void functions may use return as a guard',
            'Pure functions, guard clauses and recursion are all supported',
            'Recursive functions call themselves normally',
            'Open the reference panel for all 1,200 SDK symbols',
            'Type a symbol in the editor and press Ctrl+Space to complete it'
        ],
        reference: FUNCTION_FORM_REFERENCE,
        referenceEndpoint: '/api/sdk/catalog',
        code:`module lessons.l13_functions_mastery

// tutorials/13_functions_mastery.lumex
fn add(a: Int, b: Int) -> Int { return a + b }

fn factorial(n: Int) -> Int {
  if n <= 1 { return 1 }
  return n * factorial(n - 1)
}

fn guard_positive(value: Int) -> Void {
  if value <= 0 {
    print("guard: value must be positive")
    return
  }
  print("value=" + str(value))
}

fn double(value: Int) -> Int { return value * 2 }

fn main() -> Int {
  guard_positive(8)
  return add(double(4), factorial(3))
}`
    },
    {
        id: '14_color_constants_catalog', icon: 'fa-palette',
        titles: { en:'Complete Guide · All Color Constants' },
        summaries: { en:'Every Colors.* constant, swatch, shade and indexed alias in the SDK tutorial' },
        steps: [
            'Lumex embeds all color constants',
            'Simple colors: Colors.black, Colors.white, Colors.transparent',
            'Swatch bases: Colors.red, Colors.deepPurple',
            'Shades: Colors.red.shade500',
            'Indexed aliases: Colors.red[500]',
            'Type Colors. in the editor and press Ctrl+Space'
        ],
        reference: buildColorReference(),
        code:`module lessons.l14_color_constants_catalog

// tutorials/14_color_constants_catalog.lumex
fn log_palette() -> Void {
  print(Colors.black)
  print(Colors.white)
  print(Colors.deepPurple.shade500)
  print(Colors.red.shade500)
}

screen ColorCatalogScreen {
  Scaffold(fps_cap: 240) {
    Container(pad: 16.0, color: Colors.deepPurple.shade500) {
      Text("All Color Constants", color: Colors.white, size: 20.0)
    }
    Container(pad: 12.0, color: Colors.red.shade100) {
      Text("Colors.red.shade100", color: Colors.red.shade900, size: 14.0)
    }
  }
}`
    },
    {
        id: '15_icon_constants_catalog', icon: 'fa-icons',
        titles: { en:'Complete Guide · All Icon Constants' },
        summaries: { en:'All 7,999 Icons.* constants across filled, outlined, rounded and sharp styles' },
        steps: [
            'Lumex embeds all 7,999 icon constants',
            'Styles: filled, outlined, rounded and sharp',
            'Icons resolve to typed string constants in the compiler',
            'Use Icon(Icons.home) in UI declarations',
            'Type Icons. in the editor and press Ctrl+Space',
            'Use the complete reference panel to search every icon'
        ],
        reference: buildIconReference(),
        code:`module lessons.l15_icon_constants_catalog

// tutorials/15_icon_constants_catalog.lumex
fn log_icons() -> Void {
  print(Icons.home)
  print(Icons.favorite)
  print(Icons.star)
}

screen IconCatalogScreen {
  Scaffold(fps_cap: 240) {
    Row(gap: 12.0) {
      Icon(Icons.home, color: Colors.blue)
      Icon(Icons.favorite, color: Colors.red)
      Icon(Icons.star, color: Colors.amber)
    }
  }
}`
    }
);
