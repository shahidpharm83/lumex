const introTutorials = [
    {
        id:'00_language', icon:'fa-language',
        titles:{en:'Lesson 1 · Meet Lumex: language, uses and advantages',bn:'প্রথম পাঠ · লুমেক্স চিনুন',es:'Lección 1 · Conoce Lumex',ar:'الدرس الأول · تعرف على Lumex',hi:'पाठ १ · लुमेक्स से परिचित',zh:'第一课 · 认识 Lumex',ja:'第1課 · Lumex を知る',ko:'1단원 · Lumex 알아보기'},
        summaries:{en:'A beginner introduction to Lumex by Md. Shahidul Islam (2026): modern easy syntax, nice indentation, all-in-one code-once targets, Android, iOS, macOS, Windows, Linux, HarmonyOS, embedded IoT, web, AI/ML, AI models, OS tooling, game engines, games, AR/VR, servers, database engines, 2D/3D design, Web3, fast development and fewer code lines',bn:'লুমেক্স কী, কী বানানো যায়, কেন এটি সাহায্য করে এবং ছোট প্রোগ্রাম কীভাবে চলে',es:'Qué es .lumex, qué puedes crear y por qué ayuda',ar:'ما هو .lumex وماذا يمكنك بناؤه ولماذا يساعد',hi:'.lumex क्या है, क्या बनाया जा सकता है और यह क्यों मदद करता है',zh:'了解 .lumex、能构建什么、优势和一个小程序',ja:'.lumex の概要、用途、利点、小さなプログラム',ko:'.lumex 소개, 활용 분야, 장점, 작은 프로그램'},
        steps:['Meet Lumex: inventor Md. Shahidul Islam in 2026 and its purpose','Why Lumex is modern: easy development, easiest syntax and nice indentation','Lumex is all-in-one: code once, run everywhere','Major platforms: Android, iOS, macOS, Windows, Linux, HarmonyOS, embedded IoT and web','Built-in domains: AI/ML, AI models, server, database engine and Web3','Built-in domains: operating systems, game engine, games and AR/VR','Creative tools: 2D/3D design with typed widgets','Speed and smaller programs: fastest runtime and fewer code lines','A .lumex file begins with an fn main() -> Void function','const or let keeps a value safe from accidental change','var holds a value you are allowed to change','print outputs a message in the terminal','str joins a number with text','Built-in symbols are ready from the SDK catalog'],
        code:`module lessons.l00_language

// tutorials/00_language.lumex
// Lesson 1 - meet the language.
// You write apps in .lumex files. The SDK is Rust underneath,
// but the app source stays small, typed and easy to read.

fn main() -> Void {
  let language: String = "Lumex"
  var lesson_number: Int = 1

  print("Hello from " + language)
  print("Lesson number: " + str(lesson_number))
  print("One language: phone, web, desktop, cloud and devices")
}`
    },
    {
        id:'00_sdk', icon:'fa-screwdriver-wrench',
        titles:{en:'Introduction · The Rust SDK & Toolchain',bn:'পরিচয় · রাস্ট SDK ও টুলচেইন',es:'Introducción · SDK Rust',ar:'مقدمة · مجموعة أدوات Rust',hi:'परिचय · Rust SDK और टूलचेन',zh:'简介 · Rust SDK 与工具链',ja:'はじめに · Rust SDK とツールチェーン',ko:'소개 · Rust SDK 및 도구'},
        summaries:{en:'Lexer, parser, semantic checker, compiler, runtime, LSP, CLI and IDE',bn:'লেক্সার, পার্সার, সেমানটিক চেকার, কম্পাইলার, রানটাইম, LSP, CLI ও IDE',es:'Lexer, parser, compilador, runtime, LSP, CLI e IDE',ar:'محلل وترجمة وفحص وتشغيل و LSP و CLI',hi:'लेक्सर, पार्सर, कंपाइलर, रनटाइम, LSP, CLI और IDE',zh:'词法器、语法器、语义检查、编译器、运行时、LSP、CLI 与 IDE',ja:'字句解析、構文解析、意味検査、コンパイラ、LSP、CLI、IDE',ko:'렉서, 파서, 의미 검사, 컴파일러, 런타임, LSP, CLI, IDE'},
        steps:['Install once: lumex install','lumex check <file.lumex> validates source','lumex build --target <name> emits IR','lumex test <file.lumex> runs test blocks','lumex sim previews at 240Hz','lumex ide opens the browser IDE'],
        code:`module lessons.l00_sdk

// tutorials/00_sdk.lumex
// Introduction — The Rust-engineered SDK toolchain.
// One install provides: lexer, parser, semantic/ownership checker,
// MLIR/LLVM AOT compiler + --min-size tree-shaker, GC-free runtime,
// LSP, CLI, built-in IDE, emulator, AI agent and 600 symbols.

fn sdk_overview() -> Void {
  print("1. lumex install        — install toolchain")
  print("2. lumex check file     — lex/parse/type check")
  print("3. lumex test file      — run test cases")
  print("4. lumex sim file       — 240Hz emulator")
  print("5. lumex build --target — AOT + min-size")
  print("6. lumex ide            — browser IDE")
}`
    },
    {
        id:'00_ide', icon:'fa-desktop',
        titles:{en:'Introduction · IDE UI & Navigation',bn:'পরিচয় · IDE UI ও নেভিগেশন',es:'Introducción · IDE e interfaz',ar:'مقدمة · واجهة IDE',hi:'परिचय · IDE UI और नेविगेशन',zh:'简介 · IDE 界面与导航',ja:'はじめに · IDE UI と操作',ko:'소개 · IDE UI 및 탐색'},
        summaries:{en:'Editor, explorer, tutorial hub, symbols, terminal, AI agent and emulator',bn:'এডিটর, এক্সপ্লোরার, টিউটোরিয়াল হাব, সিম্বল, টার্মিনাল, AI এজেন্ট ও এমুলেটর',es:'Editor, explorador, tutoriales, terminal y agente IA',ar:'المحرر والمستكشف والدروس والطرفية ووكيل الذكاء',hi:'एडिटर, एक्सप्लोरर, ट्यूटोरियल, टर्मिनल, AI एजेंट और एमुलेटर',zh:'编辑器、资源管理器、教程、符号、终端、AI 助手与模拟器',ja:'エディタ、エクスプローラ、チュートリアル、端末、AI エージェント',ko:'편집기, 탐색기, 튜토리얼, 터미널, AI 에이전트, 에뮬레이터'},
        steps:['Left dock: Files, Search, Tutorials (this path), Language','Center: code editor + compile target selector','Bottom dock: terminal, tests, API/AI/DB labs','Right dock: AI chat agent + 240Hz emulator','Drag panel headers or use the grid menu to dock','Ctrl+B left · Ctrl+J terminal · Ctrl+Alt+B right'],
        code:`module lessons.l00_ide

// tutorials/00_ide.lumex
// Introduction — IDE UI tour.
// [ Left dock ]   Files | Search | Tutorials | Language (600 SDK symbols)
// [ Center ]      .lumex editor + AOT target selector
// [ Bottom dock ] Compiler terminal, tests, API/DB/AI labs
// [ Right dock ]  AI coding agent | 240Hz cross-host emulator
// Panels are collapsible, resizable and dockable.

fn ide_tour() -> Void {
  print("Open the Tutorials tab to follow this learning path")
  print("Use Build & Run to compile, Run Tests for test blocks")
}`
    },
    {
        id:'00_help', icon:'fa-circle-question',
        titles:{en:'Introduction · Help & Shortcuts',bn:'পরিচয় · সাহায্য ও শর্টকাট',es:'Introducción · Ayuda y atajos',ar:'مقدمة · المساعدة والاختصارات',hi:'परिचय · सहायता और शॉर्टकट',zh:'简介 · 帮助与快捷键',ja:'はじめに · ヘルプとショートカット',ko:'소개 · 도움말 및 단축키'},
        summaries:{en:'Where to get help, CLI commands, keyboard shortcuts and LSP features',bn:'সাহায্য কোথায় পাবেন, CLI কমান্ড, কীবোর্ড শর্টকাট ও LSP',es:'Dónde obtener ayuda, comandos CLI y LSP',ar:'أين تجد المساعدة وأوامر CLI واختصارات LSP',hi:'सहायता, CLI कमांड, शॉर्टकट और LSP',zh:'获取帮助、CLI 命令、快捷键与 LSP 功能',ja:'ヘルプ、CLI コマンド、ショートカット、LSP',ko:'도움말, CLI 명령, 단축키 및 LSP'},
        steps:['lumex --help lists every CLI command','lumex symbols --search built-ins browses 600 symbols','LSP: completions, hover, diagnostics, outline','Ctrl+B / Ctrl+J / Ctrl+Alt+B toggle panels','Tutorial: Complete + Next track your progress','AI agent answers SDK-grounded questions'],
        code:`module lessons.l00_help

// tutorials/00_help.lumex
// Introduction — Help, CLI commands and shortcuts.

fn help() -> Void {
  print("CLI: lumex --help | lumex symbols | lumex targets")
  print("CLI: lumex tutorials --lang bn | lumex devices")
  print("IDE: Ctrl+B explorer | Ctrl+J terminal | Ctrl+Alt+B agent")
  print("LSP: completion, hover, diagnostics, outline")
  print("Ask the AI agent: 'Build a 240Hz UI dashboard'")
}`
    },
    {
        id:'00_introduction', icon:'fa-flag-checkered',
        titles:{en:'Introduction 1 · Welcome to Lumex',bn:'পরিচয় ১ · লুমেক্সে স্বাগতম',es:'Introduction 1 · Bienvenido a Lumex',ar:'مقدمة ١ · مرحباً بكم في Lumex',hi:'परिचय १ · लुमेक्स में स्वागत',zh:'Introduction 1 · 欢迎使用 Lumex',ja:'Introduction 1 · Lumex へようこそ',ko:'Introduction 1 · Lumex 소개'},
        summaries:{en:'What Lumex is, the Rust toolchain, project layout and your first program',bn:'লুমেক্স কী, রাস্ট টুলচেইন, প্রজেক্ট গঠন ও প্রথম প্রোগ্রাম',es:'Qué es Lumex, herramientas Rust y tu primer programa',ar:'ما هو Lumex وأدوات Rust وبرنامجك الأول',hi:'लुमेक्स क्या है, Rust टूलचेन और पहला प्रोग्राम',zh:'Lumex 简介、Rust 工具链、项目结构与第一个程序',ja:'Lumex とは、Rust ツールチェーン、最初のプログラム',ko:'Lumex 소개, Rust 도구, 프로젝트 구조, 첫 프로그램'},
        steps:['Lumex source files use .lumex','SDK toolchain is written in Rust','Project: lumex.toml + src/main.lumex','Install: lumex install → lumex ide','First function with fn and print'],
        code:`module lessons.l00_introduction

// tutorials/00_introduction.lumex
// Introduction 1 — Welcome to Lumex.
// Lumex apps are written in .lumex; the SDK (lexer, parser, compiler,
// runtime, LSP, CLI, IDE, emulator) is engineered in Rust.
//
// Project layout:
//   lumex.toml
//   src/main.lumex
//   tutorials/*.lumex
// Commands: lumex install | lumex check | lumex build | lumex ide

fn main() -> Void {
  print("Hello Lumex!")
  print("Engine: Rust SDK | Language: .lumex | Frame budget: 4166us")
  platform_init(platform_name())
}`
    },
    {
        id:'01_syntax_basics', icon:'fa-font',
        titles:{en:'Variables & Bindings (const / let / var)',bn:'ভেরিয়েবল ও বাইন্ডিং (const / let / var)',es:'Variables y enlaces (const / let / var)',ar:'المتغيرات والروابط (const / let / var)',hi:'चर और बाइंडिंग (const / let / var)',zh:'变量与绑定（const / let / var）',ja:'変数とバインディング (const / let / var)',ko:'변수 및 바인딩 (const / let / var)'},
        summaries:{en:'const, let, var, fn, return and primitive types',bn:'const, let, var, fn, return ও প্রাথমিক টাইপ',es:'const, let, var, fn, return y tipos primitivos',ar:'const, let, var, fn, return والأنواع الأساسية',hi:'const, let, var, fn, return और मूल प्रकार',zh:'const、let、var、fn、return 与基础类型',ja:'const、let、var、fn、return と基本型',ko:'const, let, var, fn, return 및 기본 타입'},
        steps:['const/let = immutable binding','var = mutable binding','return = return value','String / Int / Float / Bool','public exposes a symbol publicly'],
        code:`module lessons.l01_syntax_basics

// tutorials/01_syntax_basics.lumex
// Introduction 2 — Syntax, types and bindings.

fn syntax_basics() -> String {
  let app_name: String = "Lumex"
  let version: Float = 0.1
  var count: Int = 0
  var active: Bool = true

  count = count + 1
  if active {
    return app_name + " v" + str(version) + " #" + str(count)
  }
  return app_name
}`
    },
    {
        id:'02_data_types', icon:'fa-shapes',
        titles:{en:'Data Types & Conversions',bn:'ডাটা টাইপ ও রূপান্তর',es:'Tipos de datos y conversiones',ar:'أنواع البيانات والتحويلات',hi:'डेटा प्रकार और रूपांतरण',zh:'数据类型与转换',ja:'データ型と変換',ko:'데이터 타입 및 변환'},
        summaries:{en:'Primitives String, Int, Float, Bool and casting',bn:'প্রিমিটিভ String, Int, Float, Bool ও কাস্টিং',es:'Primitivos y conversiones',ar:'الأنواع الأساسية والتحويلات',hi:'मूल प्रकार और कास्टिंग',zh:'基础类型与类型转换',ja:'基本型とキャスト',ko:'기본 타입과 변환'},
        steps:['Integers: Int','Floats: Float','String for text, Bool for booleans','Cast with str() and checked conversions','Composite types: List<T>, Map<K,V>'],
        code:`module lessons.l02_data_types

// tutorials/02_data_types.lumex
// Introduction — Primitive and composite data types.

fn data_types() -> String {
  let name: String = "Lumex"
  let count: Int = 42
  let balance: Float = 19.99
  let active: Bool = true
  let flags: List<String> = ["a", "b"]

  print("Int -> String: " + str(count))
  print("Float -> String: " + str(balance))
  print("Bool: " + str(active))
  return name + " items=" + str(list_len(flags))
}`
    },
    {
        id:'02_control_flow', icon:'fa-code-branch',
        titles:{en:'Introduction 3 · Conditions & Loops',bn:'পরিচয় ৩ · শর্ত ও লুপ',es:'Introduction 3 · Condiciones y bucles',ar:'مقدمة ٣ · الشروط والحلقات',hi:'परिचय ३ · शर्तें और लूप',zh:'Introduction 3 · 条件与循环',ja:'Introduction 3 · 条件とループ',ko:'Introduction 3 · 조건과 반복'},
        summaries:{en:'if / else guards, while loops and early returns',bn:'if/else গার্ড, while লুপ ও অ্যারলি রিটার্ন',es:'Guardias if/else, bucles while y retornos',ar:'شروط if/else وحلقات while وعودة مبكرة',hi:'if/else गार्ड, while लूप और जल्दी वापसी',zh:'if/else 守卫、while 循环与提前返回',ja:'if/else ガード、while ループ、早期リターン',ko:'if/else 가드, while 루프, 조기 반환'},
        steps:['if branches with return','while loop over a counter','Early return guard for invalid input','Nested conditions for grade bands'],
        code:`module lessons.l02_control_flow

// tutorials/02_control_flow.lumex
// Introduction 3 — Conditions, guards and loops.

fn classify_score(score: Int) -> String {
  if score >= 90 {
    return "A"
  }
  if score >= 70 {
    return "B"
  }
  return "C"
}

fn sum_to(n: Int) -> Int {
  var total: Int = 0
  var i: Int = 0
  while i <= n {
    total = total + i
    i = i + 1
  }
  return total
}

fn guard_positive(value: Int) -> Void {
  if value <= 0 {
    log_warn("Expected a positive value")
    return
  }
  print("Accepted: " + str(value))
}`
    },
    {
        id:'03_collections_strings', icon:'fa-list',
        titles:{en:'Introduction 4 · Strings, Lists & Maps',bn:'পরিচয় ৪ · স্ট্রিং, লিস্ট ও ম্যাপ',es:'Introduction 4 · Cadenas, listas y mapas',ar:'مقدمة ٤ · النصوص والقوائم والخرائط',hi:'परिचय ४ · स्ट्रिंग, सूची और मानचित्र',zh:'Introduction 4 · 字符串、列表与映射',ja:'Introduction 4 · 文字列・リスト・マップ',ko:'Introduction 4 · 문자열, 목록 및 맵'},
        summaries:{en:'str_trim, list_push/get and map_put/get',bn:'str_trim, list_push/get ও map_put/get',es:'Recorte de texto, listas y mapas',ar:'تنسيق النصوص والقوائم والخرائط',hi:'टेक्स트 ट्रिम, सूची और मानचित्र',zh:'字符串修剪、列表与映射操作',ja:'文字列処理、リストとマップ操作',ko:'문자열 처리, 목록 및 맵 사용'},
        steps:['list_new creates a list','list_push appends values','map_new / map_put / map_get','str_trim and str_len for validation'],
        code:`module lessons.l03_collections_strings

// tutorials/03_collections_strings.lumex
// Introduction 4 — Strings, lists and maps.

fn collection_demo() -> String {
  let tags: List<String> = list_new()
  list_push(tags, "rust")
  list_push(tags, "lumex")

  let meta = map_new()
  map_put(meta, "engine", "rust")
  map_put(meta, "language", "lumex")

  let first: String = list_get(tags, 0)
  let label: String = str_trim(first)
  if str_len(label) == 0 {
    return ""
  }
  return label + "/" + map_get(meta, "engine")
}`
    },
    {
        id:'04_functions_basics', icon:'fa-function',
        titles:{en:'Introduction 5 · Your First Functions',bn:'পরিচয় ৫ · প্রথম ফাংশন',es:'Introduction 5 · Tus primeras funciones',ar:'مقدمة ٥ · أول دوالك',hi:'परिचय ५ · आपके पहले फ़ंक्शन',zh:'Introduction 5 · 第一个函数',ja:'Introduction 5 · 最初の関数',ko:'Introduction 5 · 첫 함수'},
        summaries:{en:'Pure functions, void guards and recursion',bn:'শুদ্ধ ফাংশন, ভয়েড গার্ড ও রিকার্সন',es:'Funciones puras, guardias y recursión',ar:'دوال نقية وحارسة وتكرارية',hi:'शुद्ध फ़ंक्शन, वॉइड गार्ड और रिकर्सन',zh:'纯函数、空返回守卫与递归',ja:'純粋関数、void ガード、再帰',ko:'순수 함수, 보이드 가드, 재귀'},
        steps:['Pure typed function returns a value','Void function with early return guard','Recursive function terminates at base case','Call functions from other functions'],
        code:`module lessons.l04_functions_basics

// tutorials/04_functions_basics.lumex
// Introduction 5 — Pure, Void/guard and recursive functions.

fn add(a: Int, b: Int) -> Int {
  return a + b
}

fn validate_batch(code: String) -> Void {
  let clean: String = str_trim(code)
  if str_len(clean) < 3 {
    log_warn("Batch code too short")
    return
  }
  print("Accepted: " + clean)
}

fn factorial(n: Int) -> Int {
  if n <= 1 {
    return 1
  }
  return n * factorial(n - 1)
}

fn demo() -> Int {
  return add(factorial(4), 6)
}`
    },
    {
        id:'05_tests_debug', icon:'fa-vial',
        titles:{en:'Introduction 6 · Tests & Debugging',bn:'পরিচয় ৬ · টেস্ট ও ডিবাগিং',es:'Introduction 6 · Pruebas y depuración',ar:'مقدمة ٦ · الاختبارات والتصحيح',hi:'परिचय ६ · टेस्ट और डिबगिंग',zh:'Introduction 6 · 测试与调试',ja:'Introduction 6 · テストとデバッグ',ko:'Introduction 6 · 테스트 및 디버깅'},
        summaries:{en:'fn test functions, assert_eq, printing and trace spans',bn:'fn টেস্ট ফাংশন, assert_eq, প্রিন্ট ও ট্রেস স্প্যান',es:'Funciones de prueba fn, assert_eq, impresión y trazas',ar:'دوال اختبار fn، assert_eq، طباعة وتتبع',hi:'fn टेस्ट फ़ंक्शन, assert_eq, प्रिंट और ट्रेस',zh:'fn 测试函数、assert_eq、打印与追踪',ja:'fn テスト関数、assert_eq、出力とトレース',ko:'fn 테스트 함수, assert_eq, 출력 및 추적'},
        steps:['Declare a test function with fn test_...() -> Void','Assert with assert_eq and a message','Run: lumex test file.lumex','Use trace_span for timing'],
        code:`module lessons.l05_tests_debug

// tutorials/05_tests_debug.lumex
// Introduction 6 — Tests, assertions and tracing.

fn add(a: Int, b: Int) -> Int {
  return a + b
}

fn test_add() -> Void {
  assert_eq(add(2, 3), 5, "add 2+3")
  assert_eq(add(1, 1), 2, "add 1+1")
}

fn traced_run() -> Void {
  trace_span("add_step")
  print("result=" + str(add(10, 32)))
}`
    },
    {
        id:'06_closures_higher_order', icon:'fa-layer-group',
        titles:{en:'Introduction 7 · Closures & Higher-Order Functions',bn:'পরিচয় ৭ · ক্লোজার ও হায়ার-অর্ডার ফাংশন',es:'Introduction 7 · Closures y funciones de orden superior',ar:'مقدمة ٧ · الإغلاقات والدوال ذات الرتبة الأعلى',hi:'परिचय ७ · क्लोज़र और उच्च-क्रम फ़ंक्शन',zh:'Introduction 7 · 闭包与高阶函数',ja:'Introduction 7 · クロージャと高階関数',ko:'Introduction 7 · 클로저와 고차 함수'},
        summaries:{en:'Capture let values, pass callbacks, transform lists',bn:'let মান ক্যাপচার, কলব্যাক পাস, লিস্ট রূপান্তর',es:'Capturar valores, pasar callbacks, transformar listas',ar:'التقاط القيم وتمرير الدوال وتحويل القوائم',hi:'मान कैप्चर, कॉलबैक और सूची रूपांतरण',zh:'捕获值、传递回调、转换列表',ja:'値の捕捉、コールバック、リスト変換',ko:'값 캡처, 콜백 전달, 목록 변환'},
        steps:['Helper function receives captured values explicitly','Reusable function acts as a callback','list_push builds the transformed aggregate','Return a computed aggregate'],
        code:`module lessons.l06_closures_higher_order

// tutorials/06_closures_higher_order.lumex
// Introduction 7 — Closures and higher-order functions.

fn compute_weighted(base: Int, bonus: Int, extra: Int) -> Int {
  return base + bonus + extra
}

fn weighted_score(base: Int, bonus: Int) -> Int {
  return compute_weighted(base, bonus, 5)
}

fn add_bonus(value: Int, bonus: Int) -> Int {
  return value + bonus
}

fn boost_scores(scores: List<Int>, bonus: Int) -> List<Int> {
  let boosted: List<Int> = []
  for value in scores {
    list_push(boosted, add_bonus(value, bonus))
  }
  return boosted
}`
    },
    {
        id:'07_state_basics', icon:'fa-database',
        titles:{en:'Introduction 8 · State Basics with store',bn:'পরিচয় ৮ · store দিয়ে স্টেট',es:'Introduction 8 · Estado con store',ar:'مقدمة ٨ · الحالة باستخدام store',hi:'परिचय ८ · store से स्टेट',zh:'Introduction 8 · 使用 store 管理状态',ja:'Introduction 8 · store による状態管理',ko:'Introduction 8 · store 상태 관리'},
        summaries:{en:'Typed store, state, state fields and mark_dirty',bn:'টাইপড স্টোর, state, state ফিল্ড ও mark_dirty',es:'Store tipado, persistencia y nodos sucios',ar:'مخزن مكتوب والحالة المستمرة والتحديث',hi:'टाइप्ड स्टोर, persistência और डर्टी नोड',zh:'类型化存储、状态保持与脏节点更新',ja:'型付きストア、状態保持、ダーティ更新',ko:'타입 저장소, 상태 유지 및 더티 노드'},
        steps:['Declare store','state preserves values across hot reload','state fields hold mutable values','mark_dirty updates only affected nodes'],
        code:`module lessons.l07_state_basics

// tutorials/07_state_basics.lumex
// Introduction 8 — State management basics.

store CounterStore {
  state count: Int = 0
  state title: String = "Counter"

  fn increment() -> Void {
    count = count + 1
  }

  fn reset() -> Void {
    count = 0
  }
}`
    },
    {
        id:'08_ui_basics', icon:'fa-window-maximize',
        titles:{en:'Introduction 9 · Your First 240Hz Screen',bn:'পরিচয় ৯ · প্রথম ২৪০Hz স্ক্রিন',es:'Introduction 9 · Tu primera pantalla 240Hz',ar:'مقدمة ٩ · أول شاشة 240Hz',hi:'परिचय ९ · पहली 240Hz स्क्रीन',zh:'Introduction 9 · 第一个 240Hz 界面',ja:'Introduction 9 · 最初の 240Hz 画面',ko:'Introduction 9 · 첫 240Hz 화면'},
        summaries:{en:'screen, Scaffold, panels, labels and buttons',bn:'screen, Scaffold, প্যানেল, লেবেল ও বাটন',es:'Pantallas, paneles, etiquetas y botones',ar:'الشاشات واللوحات والتسميات والأزرار',hi:'स्क्रीन, पैनल, लेबल और बटन',zh:'界面、面板、标签与按钮',ja:'画面、パネル、ラベル、ボタン',ko:'화면, 패널, 레이블 및 버튼'},
        steps:['screen declares a screen','Scaffold(fps_cap: 240) sets frame budget','Container + Column build layout','Button on_tap handles input'],
        code:`module lessons.l08_ui_basics

// tutorials/08_ui_basics.lumex
// Introduction 9 — A minimal responsive screen.

store HelloStore {
  state taps: Int = 0
}

screen HelloScreen(fps_cap: 240) {
  Scaffold(fps_cap: 240) {
    Container(pad: 16.0) {
      Column(gap: 8.0) {
        Text("Hello Lumex", size: 20.0)
        Button("Tap me", on_tap: () => {
          HelloStore.taps = HelloStore.taps + 1
        })
      }
    }
  }
}`
    },
    {
        id:'09_files_errors', icon:'fa-folder-open',
        titles:{en:'Introduction 10 · Files & Error Guards',bn:'পরিচয় ১০ · ফাইল ও এরর গার্ড',es:'Introduction 10 · Archivos y guardias',ar:'مقدمة ١٠ · الملفات والشروط',hi:'परिचय १० · फ़ाइलें और गार्ड',zh:'Introduction 10 · 文件与安全守卫',ja:'Introduction 10 · ファイルとガード',ko:'Introduction 10 · 파일 및 오류 가드'},
        summaries:{en:'Safe paths, fs read/write and boolean error signals',bn:'নিরাপদ পাথ, fs রিড/রাইট ও বুলিয়ন এরর সিগন্যাল',es:'Rutas seguras, lectura/escritura y errores',ar:'مسارات آمنة وقراءة وكتابة وأخطاء',hi:'सुरक्षित पथ, फ़ाइल पढ़ना/लिखना और त्रुटि',zh:'安全路径、文件读写与错误信号',ja:'安全なパス、ファイル access、エラー',ko:'안전한 경로, 파일 읽기/쓰기 및 오류'},
        steps:['path_is_safe blocks traversal','fs_write_text / fs_read_text','Bool communicates success','log_warn records rejected input'],
        code:`module lessons.l09_files_errors

// tutorials/09_files_errors.lumex
// Introduction 10 — Filesystem access with guards.

fn save_note(path: String, text: String) -> Bool {
  if !path_is_safe(path) {
    log_warn("Unsafe path rejected: " + path)
    return false
  }
  fs_write_text(path, text)
  return true
}

fn load_note(path: String) -> String {
  if !path_is_safe(path) {
    return ""
  }
  return fs_read_text(path)
}`
    },
    {
        id:'10_compiler_lsp', icon:'fa-gears',
        titles:{en:'EXPERT · Compiler & LSP internals',bn:'এক্সপার্ট · কম্পাইলার ও এলএসপি',es:'EXPERTO · Compilador y LSP',ar:'خبير · المترجم و LSP',hi:'एक्सपर्ट · कंपाइलर और LSP',zh:'专家 · 编译器与 LSP 内部',ja:'エキスパート · コンパイラと LSP',ko:'전문가 · 컴파일러 및 LSP'},
        summaries:{en:'Lex, parse, type-check, DCE, emit IR and query LSP',bn:'লেক্স, পার্স, টাইপ চেক, DCE, IR এমিট ও LSP কুয়েরি',es:'Lexer, parser, tipos, DCE, IR y LSP',ar:'تحليل وترجمة وتحقق وتقليل وتوليد IR',hi:'लेक्स, पार्स, टाइप चेक, DCE, IR और LSP',zh:'词法、语法、类型检查、精简、IR 生成与 LSP',ja:'字句・構文・型チェック・DCE・IR・LSP',ko:'렉스, 파싱, 타입 검사, DCE, IR 및 LSP'},
        steps:['lex_string tokenizes source','parse_tokens builds AST','type_and_borrow_check validates','dce_pass tree-shakes unused symbols','emit_llvm_mlir + strip_binary','lsp_hover / lsp_completions'],
        code:`module lessons.l10_compiler_lsp

// tutorials/10_compiler_lsp.lumex
// EXPERT — Compiler pipeline and LSP helpers.

fn inspect_source(src: String, target: String) -> String {
  let tokens = lex_string(src)
  let ast = parse_tokens(tokens)
  ast_dump(ast)
  type_and_borrow_check(ast)

  let graph = build_module_graph([src])
  if detect_cycles(graph) {
    diag_emit("cyclic module graph")
  }

  let compact = dce_pass(ast)
  let ir = emit_llvm_mlir(compact, target)
  strip_binary(ir)
  print("IR bytes=" + str(binary_size_bytes(ir)))
  return lsp_hover(ast, "print")
}`
    }
];
