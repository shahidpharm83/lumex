const EXPL = {
    add:'returns the sum of two integers', add_tax:'pure function computing a tax-inclusive total',
    boost_scores:'adds a bonus to every score via list_map',
    boot_for_target:'initializes the target platform, including custom others targets',
    broadcast_and_enqueue:'broadcasts a WebSocket event and queues a background job',
    classify_intent_local:'runs local inference and returns the highest scoring label',
    classify_score:'maps a numeric score to a grade band',
    collection_demo:'builds a list and a map, then validates a string',
    create_order_tx:'validates input and inserts an order atomically',
    data_types:'demonstrates primitive types and conversions',
    demo:'composes factorial and add in one call',
    encrypt_and_sign_record:'encrypts text and attaches an HMAC after a path check',
    factorial:'recursive factorial with a base case', factorial_u64:'recursive unsigned factorial',
    get_cached_summary:'cache-aside lookup guarded by a URL safety check',
    guard_positive:'Void function that rejects non-positive input early',
    handle_create_order_http:'REST handler with Bearer auth and JSON responses',
    help:'prints CLI commands and IDE shortcuts', ide_tour:'prints a guided tour of the IDE panels',
    increment:'increments the counter and refreshes the bound label',
    inspect_source:'lexes, parses, checks and lowers source into IR',
    load_note:'reads a file only when the path is safe',
    main:'entry point that greets and initializes the platform',
    open_confirm_dialog:'asks confirmation before exporting records',
    process_jobs_concurrently:'spawns workers, drains a channel and commits UI changes',
    reactive_profile:'wires signals, computed values, effects and scoped cleanup',
    read_sensor_and_publish_iot:'reads the ADC, publishes MQTT and feeds the watchdog',
    rename:'validates a name, snapshots state and pushes undo',
    reset:'resets the counter to zero',
    retrieve_rag_context:'searches a vector index and assembles RAG context',
    run_pipeline:'worker pool, channel, mutex and arena pipeline',
    save_note:'writes a file only after a path safety check',
    sdk_overview:'lists the six core SDK commands',
    secure_request:'chains URL, path, rate, TLS and signature guards',
    semantic_similarity:'computes cosine similarity between two embeddings',
    submit_new_record:'validates and appends a record to the store',
    sum_to:'accumulates a total with a while loop',
    syntax_basics:'shows immutable and mutable bindings with return',
    traced_run:'wraps work in a timing span',
    transform_scores:'transforms a list through a callback',
    validate_batch:'Void guard function for batch codes',
    validate_batch_code:'Void guard function for batch codes',
    weighted_score:'closure capturing outer bindings',
    weighted_score_with_closure:'closure capturing outer bindings',
    AdaptiveScreen:'adaptive layout screen for all viewport sizes',
    AllUiComponentsScreen:'showcase screen for the full UI catalog',
    AppStore:'reactive store used by the demo app',
    CounterStore:'persisted counter state with increment and reset',
    DashboardScreen:'reactive dashboard screen at 240Hz',
    FullUiCatalogStore:'typed state for the full UI catalog',
    HelloScreen:'minimal responsive screen with a button',
    HelloStore:'state for the tap counter',
    OrderRecord:'ORM model with primary key and index',
    ProfileStore:'profile state with snapshot and undo support',
    ViewStore:'records displayed by the adaptive screen',
    _digest:'received digest, intentionally discarded', _h:'channel handle, intentionally discarded',
    accepted_policy:'checkbox state for policy acceptance',
    active:'boolean flag controlling the branch',
    active_tab_idx:'index of the selected tab',
    add_bonus:'closure that adds a bonus to one score',
    amt:'amount parsed from the JSON payload',
    app_name:'application name',
    arena:'linear arena reset after use to avoid GC',
    ast:'parsed abstract syntax tree',
    auth_hdr:'Authorization header from the request',
    balance:'floating point account balance',
    before:'state snapshot taken before mutation',
    best_idx:'index of the highest probability class',
    boosted:'list after the bonus transformation',
    cached:'value read from the cache',
    ch:'bounded channel carrying task results',
    cipher_bytes:'encrypted byte buffer',
    cipher_hex:'hex encoded ciphertext',
    clean:'trimmed and validated text',
    code:'source text or customer code',
    compact:'AST after dead-code elimination',
    compute:'closure computing a weighted score',
    compute_total:'closure computing a weighted total',
    context_list:'accumulated RAG context chunks',
    count:'current counter value',
    counter:'mutable counter binding',
    derived:'computed reactive value',
    digest:'hash of the current job',
    display_name:'profile display name',
    done:'number of completed jobs',
    done_count:'completed job counter',
    drawer_open:'navigation drawer visibility flag',
    fields:'record field assignments',
    first:'first tag in the list',
    flags:'list of feature tags',
    frame_us:'measured frame time in microseconds',
    fresh:'fresh response from the API',
    graph:'module dependency graph',
    hit_id:'index of a vector search hit',
    hits:'vector search results',
    i:'loop index',
    idx:'loop index',
    inp_tensor:'input tensor for model inference',
    ir:'generated LLVM / MLIR intermediate representation',
    item:'current job item',
    job:'current job in the pipeline',
    key:'derived signing key',
    label:'trimmed, validated label',
    language:'language name',
    last_handle:'handle of the most recently spawned task',
    login_count:'number of profile logins',
    logits:'raw model output tensor',
    mac_hex:'HMAC signature in hex',
    mdl:'loaded model handle',
    meta:'map of metadata key-value pairs',
    modal_visible:'modal dialog visibility flag',
    name:'generic name value',
    name_signal:'reactive signal holding the name',
    notifications_on:'notification toggle state',
    ok:'transaction success flag',
    payload:'request, event or payload text',
    pool:'worker pool handle',
    probs:'softmax probabilities',
    progress_ratio:'progress bar value between 0 and 1',
    raw_val:'raw ADC sensor reading',
    rec:'record being inserted',
    records:'list of records shown in the UI',
    search_query:'text input used for filtering',
    selected_role:'currently selected radio role',
    signature:'HMAC signature to verify',
    symbols:'number of built-in SDK symbols',
    tags:'list of built-in tags',
    taps:'number of button taps',
    title:'title text',
    tokens:'tokenized input text',
    total:'accumulated running total',
    trimmed:'trimmed input code',
    v_idx:'vector index handle',
    version:'SDK version number',
    wide_layout:'true when viewport is wide enough for a grid',
    width_dp:'viewport width in device pixels',
    ws:'WebSocket connection handle',
    zoom_level:'slider value controlling zoom'
};

function annotateCode(code) {
    return code.split('\n').map(line => {
        let m = line.match(/^(\s*)(?:public\s+)?fn\s+(\w+)/);
        if (m) return `${m[1]}// fn ${m[2]} — ${EXPL[m[2]] || 'function implementing this lesson step'}\n${line}`;
        m = line.match(/^(\s*)(?:public\s+)?(store|screen|class|struct)\s+(\w+)/);
        if (m) return `${m[1]}// ${m[2]} ${m[3]} — ${EXPL[m[3]] || 'typed declaration used by this lesson'}\n${line}`;
        m = line.match(/^(\s*)(const|let|var|state)\s+(\w+)/);
        if (m && !line.includes('//') && EXPL[m[3]]) return `${line}  // ${EXPL[m[3]]}`;
        return line;
    }).join('\n');
}

const LUMEX_PRIMER_ITEMS = [
    { title: 'What Lumex is', text: 'Lumex is a modern all-in-one programming language created by Md. Shahidul Islam in 2026. Its purpose is to make development easy: short, clear code with the easiest syntax and nice indentation. Source files end in .lumex and compiled bundles in .lumexb; the Rust SDK checks, runs and compiles them.', code: 'let app: String = "School Helper"' },
    { title: 'Type of language', text: 'It is an explicitly typed, compiled and interpreter-backed application language built for fast, less-code-line development. You write functions, typed records, state stores, UI widgets and concurrent work in the same language.', code: 'let student: String = "Asha"' },
    { title: 'What you can build', text: 'Use one language for frontend screens, server APIs, microservices, game engines and games, AR/VR scenes, 2D/3D design, Web3 services, AI models, AI/ML and RAG services, database engines, operating-system tooling, embedded sensors, desktop tools, mobile apps and web apps.', code: 'print("frontend + server + game + AI")' },
    { title: 'Platforms supported', text: 'Lumex follows code once, run everywhere. It supports Android, iOS, macOS, Windows, Linux, HarmonyOS, embedded IoT and the web, with cloud services available from the same SDK.', code: 'platform_init("harmonyos")' },
    { title: 'Code once, run everywhere', text: 'One .lumex source carries the same types and built-ins across targets. You only branch when a target really needs different behavior.', code: 'if target == "web" { print("web") }' },
    { title: 'Adaptive UI', text: 'Screens are typed widget trees. view_width and wide_layout choose compact or wide layouts, while ui_commit publishes changes at a 240Hz frame boundary.', code: 'ui_commit(() => { print("frame ready") })' },
    { title: 'State management', text: 'const and let name unchangeable values, var names a value that may change, and store groups typed fields with public mutators. Signals, computed values, effects, snapshots and undo build on that base.', code: 'var score: Int = 0' },
    { title: 'Concurrency', text: 'Parallel work is visible: spawn starts a task, worker_pool limits how many run at once, channels carry results, mutex protects short critical sections, and await waits for a handle.', code: 'spawn(() => { chan_send(ch, "done") })' },
    { title: 'Type safety', text: 'Every value has a declared type, and function signatures, generics and assignments are checked before the program runs. The compiler reports a mismatch instead of guessing.', code: 'let cents: Int = 250' },
    { title: 'Null-safe habits', text: 'The beginner path uses concrete types with guards and result values instead of surprise nulls. Missing names, unsafe paths and bad URLs are handled before they reach a sensitive operation.', code: 'if str_len(name) < 1 { return }' },
    { title: 'Garbage collection', text: 'The core runtime is GC-free. State is explicit, and arenas can be reset as a whole, so short-lived data is released predictably without a stop-the-world garbage collection pause.', code: 'arena_reset(arena)' },
    { title: 'Server and APIs', text: 'Lumex can handle REST requests, JSON bodies, Bearer auth, database transactions, ORM records, cache TTLs, WebSockets, background job queues and Web3 or AI model services.', code: 'db_tx(db, (tx) => { tx_commit(tx) })' },
    { title: 'Frontend', text: 'A frontend is a screen declaration built from the typed widget catalog. It covers 2D/3D design, adaptive layouts and event callbacks, and the emulator previews the result with live values.', code: 'Scaffold(Text("Hello Lumex"))' },
    { title: 'Microservices', text: 'A service can validate input, write a typed record, return a status and enqueue slow work. The same language describes the handler and the business rule.', code: 'job_q_enqueue("index_order", payload)' },
    { title: 'Game engine work', text: 'Game engines, games and AR/VR scenes use state for scores and timers, frame_time_us for measured work, widgets and 2D/3D assets for rendering, and concurrency for background tasks. The 240Hz budget is about 4166 microseconds per frame.', code: 'print("frame " + str(frame_time_us()))' },
    { title: 'Operating systems', text: 'Lumex supports operating-system targets and tooling: the SDK manages licensed OS images and virtual devices for Android, iOS, macOS, Windows, Linux and HarmonyOS. The language itself does not generate an OS from source.', code: 'platform_init("harmonyos")' }
];

function renderLumexPrimer(lesson) {
    const primer = lessonDom('lessonPrimer');
    if (primer) primer.open = /^00_/.test(String(lesson?.id || ''));
    const cards = LUMEX_PRIMER_ITEMS.map((item, index) => `<div class="lumex-primer-card"><span class="lumex-primer-num">${index + 1}</span><div><strong>${escapeHtml(item.title)}</strong><p>${escapeHtml(item.text)}</p><pre>${escapeHtml(item.code)}</pre></div></div>`).join('');
    const books = typeof LUMEX_BOOK_PLAN !== 'undefined'
        ? `<div class="lumex-primer-books"><strong>Edition 2.0 book plan</strong>${LUMEX_BOOK_PLAN.map(book => `<p>${escapeHtml(`${book.book} (${book.range}): ${book.focus}`)}</p>`).join('')}</div>`
        : '';
    setLessonHtml('lessonPrimerContent', `<div class="lumex-primer-intro">Read these sixteen cards once before the guided steps. Start with who created Lumex and why, then see its syntax, platforms, all-in-one domains and speed. Each topic returns later with runnable code in the workbench.</div><div class="lumex-primer-grid">${cards}</div>${books}`);
}

const lessonOverview = {
    '00_language': '<strong>Lumex</strong> is a modern, all-in-one programming language created by <strong>Md. Shahidul Islam in 2026</strong> to make development easy. Every source file ends in <strong>.lumex</strong> and every compiled bundle ends in <strong>.lumexb</strong>. Its syntax is deliberately short and readable, with nice indentation and explicit types. One source follows the code-once, run everywhere idea: Android, iOS, macOS, Windows, Linux, HarmonyOS, embedded IoT and web, plus AI/ML, AI models, servers, database engines, operating-system tooling, game engines, games, AR/VR, 2D/3D design, Web3 and fast, fewer-line programs. The SDK internals are Rust, but you never write Rust to build an app. Keywords such as <code>public</code>, <code>const</code>/<code>let</code>, <code>var</code>, <code>fn</code> and <code>return</code> keep code explicit, and the GC-free runtime uses resettable arenas for predictable memory.',
    '00_introduction': 'This is your first runnable program. It shows how a typed function is declared, how to print a message and how to query the host platform. Press <strong>Build & Run</strong> to compile it for the selected target, then read the MLIR/LLVM IR in the terminal.',
    '00_sdk': 'One <strong>lumex install</strong> gives you the entire toolchain: lexer, parser, semantic/ownership checker, AOT compiler with <code>--min-size</code> tree-shaking, GC-free runtime, LSP, CLI, this IDE, the 240Hz emulator and the grounded AI agent. Learn the six commands here before moving on.',
    '00_ide': 'The IDE is split into four work areas. The <strong>left dock</strong> holds Files, this Tutorial Hub and the 600-symbol index. The <strong>center</strong> is the editor with line numbers, syntax colors and foldable blocks. The <strong>bottom terminal</strong> runs builds, tests and the API/AI/DB labs. The <strong>right dock</strong> has the AI agent and the cross-host emulator. Drag any panel header to re-dock it.',
    '00_help': 'When you are stuck: run <code>lumex --help</code>, search symbols with <code>lumex symbols --search</code>, hover symbols in the editor for LSP info, or ask the AI agent in the right dock. Keyboard shortcuts Ctrl+B, Ctrl+J and Ctrl+Alt+B show or hide the left, bottom and right panels.',
    '01_syntax_basics': 'A <code>const</code>/<code>let</code> binding is immutable and a <code>var</code> binding can be reassigned. The compiler checks ownership and borrows at build time, so accidental mutation is caught before runtime. <code>return</code> returns a value; a Void function may use a bare <code>return</code> as an early exit.',
    '02_data_types': 'Lumex has explicit primitives: the canonical integer (<code>Int</code>), float (<code>Float</code>), text (<code>String</code>) and boolean (<code>Bool</code>) types, plus composites such as <code>List&lt;T&gt;</code> and <code>Map&lt;K, V&gt;</code>. Width-specific numeric names are legacy aliases; use <code>str()</code> and checked casts to convert between types.',
    '02_control_flow': 'Conditions use <code>if</code> blocks and <code>return</code> for early returns, which keeps guard clauses flat. <code>while</code> loops are the basic iteration tool; pair them with <code>var</code> counters. Notice how invalid input exits before any real work.',
    '03_collections_strings': 'Most Lumex programs move data through lists and maps. Create lists with <code>list_new</code>, append with <code>list_push</code>, read with <code>list_get</code>. Maps use <code>map_new</code>, <code>map_put</code> and <code>map_get</code>. Always validate text with <code>str_trim</code> and <code>str_len</code>.',
    '04_functions_basics': 'A pure function maps inputs to a returned value with no side effects. A Void function with a guard validates input and exits early. A recursive function calls itself and must reach a base case. These three shapes cover the majority of functions you will write.',
    '05_tests_debug': 'Tests are declared as <code>fn test_...() -> Void</code> functions and assertions use <code>assert_eq(actual, expected, "message")</code>. Run them with the <strong>Run Tests</strong> button or <code>lumex test</code>. <code>trace_span</code> adds timing instrumentation for the 4166µs frame budget.'
};

function lessonGuide(lesson, index = guidedStepIndex) {
    const steps = Array.isArray(lesson?.steps) ? lesson.steps : [];
    const number = Math.max(0, Math.min(steps.length - 1, Number(index) || 0));
    const step = steps[number] || '';
    const guide = stepExplanation(lesson, step, number);
    const source = codeLinesForStep(lesson, step, number).join('\n') || String(lesson?.code || '');
    const decls = [...new Set((source.match(/(?:public\s+)?(?:fn|store|screen|struct|class)\s+[A-Za-z_]\w*/g) || []).map(s => s.replace(/^public\s+/, '')))]
        .map(s => `<span class="symbol-chip">${escapeHtml(s)}</span>`).join('');
    const symbols = [...new Set((source.match(/\b[a-z][a-z0-9_]*(?=\s*\()/g) || []))]
        .filter(s => !['if', 'while', 'for', 'return', 'fn', 'public', 'state', 'let', 'var', 'await', 'spawn', 'in'].includes(s) && s !== 'String').slice(0, 14)
        .map(s => `<span class="symbol-chip">${escapeHtml(s)}</span>`).join('');
    const loop = (guide.flow || []).slice(0, 4).map((item, i) => `${i + 1}. ${escapeHtml(item)}`).join(' → ');
    return `<div class="lesson-guide-step">Step ${number + 1} of ${steps.length || 1} · ${escapeHtml(step)}</div>
        <div><strong>Overview</strong><br>${escapeHtml(guide.overview)}</div>
        <div class="mt-2"><strong>Declared in this step</strong><br>${decls || '<span class="text-slate-600">—</span>'}</div>
        <div class="mt-2"><strong>Key symbols used</strong><br>${symbols || '<span class="text-slate-600">—</span>'}</div>
        <div class="mt-2"><strong>Follow the data</strong><br>${loop || 'Read the step code, change one value, then compile.'}</div>`;
}

const DEEP = {
    '01_core_functions': {
        idea: 'core.lumex is the smallest complete library in the SDK. It proves that one file can declare typed functions, build text, do math and draw native windows without a framework or a runtime adapter.',
        walk: ['<code>fn</code> declares a typed function; add <code>public</code> only when another module needs it.', '<code>str()</code> creates an owned string; <code>str_to_int()</code> converts text before arithmetic.', '<code>math_sqrt()</code> returns <code>Float</code>, so the result must stay in a floating-point binding.', '<code>win_window()</code> and <code>win_text()</code> describe native widgets that the emulator renders directly.'],
        try: ['Change the greeting string and watch the emulator text update.', 'Replace <code>math_sqrt</code> with <code>math_pow</code> and compile again.', 'Add a second <code>win_text</code> call to print the square root.'],
        out: 'The emulator shows the exported functions, the converted numeric value and the native window text.'
    },
    '02_fullstack_backend': {
        idea: 'A Lumex backend is an unhosted service: routes, ORM models and transactions live in the same language as the UI. There is no JSON bridge, no separate controller layer and no ORM package to install.',
        walk: ['<code>db_schema</code> declares tables with typed fields and indexes.', '<code>store</code> models rows as reactive state that the UI can observe.', '<code>db_tx</code> wraps writes so validation failure rolls the whole operation back.', '<code>fn</code> handlers return JSON and status codes for HTTP calls.'],
        try: ['Add a new field to the record model and include it in the transaction.', 'Change the validation guard and observe the rollback path in the terminal.', 'Rename a route and call it from the emulator preview.'],
        out: 'The emulator lists the declared routes and records; the terminal logs the transaction result.'
    },
    '03_ai_ml_rag': {
        idea: 'AI is a language feature in Lumex, not a network-only add-on. Tensors, embeddings, vector search and grounded retrieval are available through the same built-ins namespace as strings and lists.',
        walk: ['<code>model_load</code> loads a local model handle.', '<code>tensor_from_list</code> turns ordinary data into rank-1 tensors.', '<code>ai_embed</code> produces an embedding vector for similarity work.', '<code>vector_search</code> retrieves context that can be passed to a prompt.'],
        try: ['Change the embedding text and compare similarity scores.', 'Increase the number of retrieved context chunks.', 'Run this lesson with Run Tests to verify the vector shape.'],
        out: 'The emulator shows the model name, embedding dimensions and retrieved context snippets.'
    },
    '04_multiplatform_security': {
        idea: 'One <code>.lumex</code> source tree targets desktop, mobile, web, embedded and custom platforms. Platform code is selected with guards rather than duplicated projects.',
        walk: ['<code>os_info()</code> reports the host at runtime.', '<code>path_safe()</code> and <code>url_safe()</code> block traversal and unsafe schemes.', '<code>tls_verify()</code> keeps transport checks explicit.', 'The custom <code>others</code> target uses the same compiled core with a host adapter.'],
        try: ['Add another platform branch to the host guard.', 'Pass an unsafe path to see the rejection message.', 'Switch the target select and recompile the same source.'],
        out: 'The emulator badge changes with the selected target and the guard results appear as live values.'
    },
    '05_all_ui_components': {
        idea: 'This lesson is a catalog of every native widget family: text, buttons, inputs, lists, dialogs, charts, media and navigation. Each widget is a typed call, not an untyped markup string.',
        walk: ['Screens are declared with <code>screen</code>.', '<code>ui_*()</code> functions create widgets with typed properties.', '<code>ui_commit()</code> batches changes into a single frame.', 'Reactive stores supply values without manual refresh calls.'],
        try: ['Change a widget label and run it in the emulator.', 'Toggle a dialog or slider value in the playground.', 'Remove a widget and see how the adaptive layout reflows.'],
        out: 'The emulator renders the widget catalog and highlights the values you changed.'
    },
    '06_state_management': {
        idea: 'State in Lumex lives in typed stores. Signals expose values, computed values derive new ones and effects react to changes under a scoped cleanup.',
        walk: ['<code>store</code> declares the state shape and public mutators.', '<code>signal()</code> creates a reactive source value.', '<code>compute()</code> derives a value that updates automatically.', '<code>scope()</code> and <code>effect_watch()</code> control lifetimes and side effects.'],
        try: ['Add a new field to the store and display it.', 'Change the computed formula and watch the derived value.', 'Remove the scope to see why cleanup matters.'],
        out: 'The emulator shows the store field, derived value and the effect log.'
    },
    '07_concurrency_runtime': {
        idea: 'Lumex concurrency is explicit: worker pools produce jobs, channels carry results, mutexes protect shared state and arenas recycle memory without a GC pause.',
        walk: ['<code>worker_pool()</code> creates a fixed set of workers.', '<code>channel()</code> passes results without shared mutable buffers.', '<code>mutex()</code> protects the small critical section.', '<code>arena_new()</code> plus <code>arena_reset()</code> gives predictable allocation.'],
        try: ['Increase the worker count and compare completion time.', 'Change the channel capacity and observe backpressure.', 'Replace the arena with normal allocation and note the latency comment.'],
        out: 'The emulator reports completed jobs, frame time and arena reuse.'
    },
    '08_security_hardening': {
        idea: 'Security helpers are part of the standard library so the safe path is also the shortest path. Hardening covers paths, URLs, rate limits, TLS, signatures and encryption.',
        walk: ['<code>path_safe()</code> canonicalizes and rejects traversal.', '<code>rate_limit()</code> guards repeated requests.', '<code>hmac()</code> and <code>verify()</code> authenticate payloads.', '<code>encrypt()</code> protects private fields before storage.'],
        try: ['Try a malicious path string and read the rejection.', 'Change the rate-limit window.', 'Verify a tampered signature to see the failure branch.'],
        out: 'The emulator lists each guard with a pass or fail state.'
    },
    '09_adaptive_240hz_ui': {
        idea: 'Adaptive UI is built from viewport facts, not device names. Lumex reads width, layout mode and frame budget, then commits the right widget tree for that frame.',
        walk: ['<code>width_dp</code> identifies compact, medium and wide layouts.', '<code>wide_layout</code> selects grid versus column arrangements.', '<code>trace_span()</code> measures the 4166µs frame budget.', '<code>ui_commit()</code> publishes one coherent frame at 240Hz.'],
        try: ['Switch emulator device frames and watch the layout badge change.', 'Change the width breakpoint value.', 'Add a trace span around an expensive widget builder.'],
        out: 'The emulator shows the active layout mode and measured frame time.'
    },
    '00_language': {
        idea: 'Lumex is a modern, all-in-one programming language created by <strong>Md. Shahidul Islam in 2026</strong>. Its purpose is easy development: the easiest syntax, nice indentation, fewer code lines and fast builds. A <code>.lumex</code> file follows code once, run everywhere across Android, iOS, macOS, Windows, Linux, HarmonyOS, embedded IoT and web. The same language covers AI/ML, AI models, servers, microservices, database engines, operating-system tooling, game engines, games, AR/VR, 2D/3D design and Web3. It is explicitly typed with null-safe habits through concrete types and guards; the Rust SDK checks it before it runs; the GC-free runtime uses explicit state and resettable arenas; adaptive UI has a 240Hz frame budget; concurrency uses spawn, channels, pools and mutexes.',
        walk: ['The first step names the inventor, Md. Shahidul Islam, and the year 2026.', 'The second step explains the purpose: easy development, the easiest syntax and nice indentation.', 'The all-in-one step explains code once, run everywhere and why one source replaces many project files.', 'Platform steps list Android, iOS, macOS, Windows, Linux, HarmonyOS, embedded IoT and web.', 'Domain steps cover AI/ML, AI models, servers, database engines, Web3, OS tooling, game engines, games, AR/VR and 2D/3D design.', 'The speed step shows short typed programs with fewer code lines and a measured 4166µs frame budget.', '<code>fn main()</code> is the door where the program starts.', '<code>const language</code> stores a name that should never change, showing immutable state.', '<code>var lesson_number</code> stores a number you can change later, showing mutable state.', '<code>print()</code> prints a friendly message you can see in the terminal.', '<code>str()</code> turns the number into text so it can join a message safely.', 'The same syntax can be compiled for Android, iOS, macOS, Windows, Linux, HarmonyOS, web, cloud and embedded targets.', 'Frontend work uses typed widgets and adaptive layout; server work uses REST, DB transactions, cache, WebSockets and queues.', 'Concurrency is explicit, and GC-free arenas keep short-lived memory predictable inside a frame.'],
        try: ['Change the inventor message and run Compile again.', 'Rewrite the purpose line using your own words for easy syntax and indentation.', 'Add HarmonyOS, embedded IoT or web to the platform message.', 'Replace the domain message with AI models, a game engine, AR/VR or Web3.', 'Change <code>lesson_number</code> to 2 and read the new line.', 'Open the workbench tabs to see code, functions, widgets and backend views of the same lesson.', 'Change the target selector and note that the Lumex source stays the same.'],
        out: 'The terminal shows the inventor, purpose, platforms, domains and a tiny program message; the introduction cards explain where the same language can be used.'
    },
    '00_sdk': {
        idea: 'One SDK install provides lexer, parser, checker, AOT compiler, GC-free runtime, LSP, CLI, IDE, emulator and agent. There is no separate framework to wire into your project.',
        walk: ['<code>lumex build</code> compiles with MLIR and LLVM.', '<code>lumex test</code> runs <code>fn test_...() -> Void</code> functions.', '<code>lumex symbols</code> searches the 600 built-ins.', '<code>--min-size</code> tree-shakes unused language and UI code.'],
        try: ['Run Compile and read the IR in the terminal.', 'Add a test and run Run Tests.', 'Compare binary size with and without <code>--min-size</code>.'],
        out: 'The emulator shows the SDK command list and the latest compile status.'
    },
    '00_ide': {
        idea: 'The IDE is a workspace, not a single editor window. Docks can be collapsed, resized and re-docked, while the editor, terminal and emulator stay linked to the same source.',
        walk: ['The left dock holds Files, Search, Tutorials and Language.', 'The center editor has line numbers, colors and foldable blocks.', 'The bottom terminal runs compilation, tests and SDK labs.', 'The right dock hosts the agent and 240Hz emulator.'],
        try: ['Hide the left dock with Ctrl+B.', 'Drag a panel header into another dock.', 'Run a lesson and watch the emulator update from the edited code.'],
        out: 'The emulator shows the active panel layout and target label.'
    },
    '00_help': {
        idea: 'Help is built into the workflow: CLI help, symbol search, LSP hover, the AI agent and this tutorial hub all read the same SDK metadata.',
        walk: ['<code>lumex --help</code> lists global commands.', '<code>lumex symbols --search</code> finds built-ins.', 'Editor hover shows LSP signatures and docs.', 'The agent answers with grounded SDK symbols only.'],
        try: ['Search a symbol name in the SDK Reference Catalogue under the Language tab.', 'Ask the agent to explain one built-in call.', 'Run the lesson and inspect the terminal output.'],
        out: 'The emulator shows the help commands and the symbol you searched.'
    },
    '00_introduction': {
        idea: 'Your first program proves the full path: a typed function, a string message, a platform query and a native build. Small as it is, it uses the same compiler and runtime as a large app.',
        walk: ['<code>main()</code> is the entry point.', '<code>print()</code> writes to the SDK terminal.', '<code>os_info()</code> returns the host name.', '<code>return</code> completes the function with an integer status.'],
        try: ['Change the greeting string.', 'Return a different status value.', 'Add a second <code>print()</code> line.'],
        out: 'The emulator shows the greeting, host name and returned status.'
    },
    '01_syntax_basics': {
        idea: 'Lumex syntax is deliberately explicit. You say whether a binding may change, whether a function is visible to other modules, and where a value is returned; the compiler never has to guess.',
        walk: ['<code>const name</code> and <code>let name</code> cannot be reassigned.', '<code>var counter</code> can be changed inside a loop or handler.', '<code>fn</code> declares a function; <code>public</code> makes it visible outside the file.', '<code>return value</code> is the only return form.'],
        try: ['Reassign the <code>let</code> binding and read the compiler diagnostic.', 'Add another <code>var</code> counter.', 'Add a bare <code>return</code> early exit.'],
        out: 'The emulator lists each binding with its type and whether it is mutable.'
    },
    '02_data_types': {
        idea: 'Types are concrete in Lumex: unsigned and signed integers, floats, strings, bit flags and generic collections. Conversions are explicit calls so no numeric surprise hides in a cast.',
        walk: ['<code>Int</code> is the Edition 2.0 integer type; width-specific names are legacy aliases.', '<code>Float</code> is the Edition 2.0 floating-point type; width-specific names are legacy aliases.', '<code>str()</code> owns text and <code>str_to_int()</code> parses it.', '<code>List&lt;T&gt;</code> parameterizes a collection.'],
        try: ['Change an integer to a wider type and recompile.', 'Add a malformed string conversion.', 'Create a list of floats instead of integers.'],
        out: 'The emulator shows each typed value and the conversion result.'
    },
    '02_control_flow': {
        idea: 'Control flow stays flat with guard clauses. Invalid input returns early, so the main path is not nested inside layers of conditions.',
        walk: ['An <code>if</code> block tests a boolean condition.', 'A bare <code>return</code> exits a Void function early.', 'A <code>while</code> loop repeats while its condition is true.', 'The <code>var</code> counter advances inside the loop.'],
        try: ['Pass invalid input to trigger the guard.', 'Change the loop bound.', 'Replace <code>while</code> with a nested <code>if</code> and compare readability.'],
        out: 'The emulator highlights the branch taken and the final loop count.'
    },
    '03_collections_strings': {
        idea: 'Lists, maps and strings are the daily data structures of Lumex. The APIs are consistent: create, insert, read and validate, all with typed keys and values.',
        walk: ['<code>list_new</code> creates an empty list.', '<code>list_push</code> appends and <code>list_get</code> reads by index.', '<code>map_new</code>, <code>map_put</code> and <code>map_get</code> handle key-value data.', '<code>str_trim</code> and <code>str_len</code> validate text before use.'],
        try: ['Add a fourth list item.', 'Use a different map key.', 'Pass a padded string through <code>str_trim</code>.'],
        out: 'The emulator shows the list items, map entries and trimmed string.'
    },
    '04_functions_basics': {
        idea: 'Three function shapes cover most programs: pure functions, Void guards and recursion. Each shape has one clear responsibility and one clear exit.',
        walk: ['A pure function returns a value and changes nothing outside.', 'A Void guard validates input and exits with bare <code>return</code>.', 'A recursive function solves a smaller case until it reaches its base case.', 'Functions are declared with <code>fn</code>; <code>public</code> marks exports.'],
        try: ['Change the recursive base case.', 'Add a second guard to the Void function.', 'Call the pure function from the recursive one.'],
        out: 'The emulator lists each function shape and its returned value.'
    },
    '05_tests_debug': {
        idea: 'Tests are normal functions in the same language. <code>fn test_...() -> Void</code> declares a case, <code>assert_eq</code> checks a value with a message, and tracing records timing for the 240Hz budget.',
        walk: ['<code>fn test_...() -> Void</code> declares a named test function.', '<code>assert_eq(actual, expected, "message")</code> compares two values.', '<code>assert_eq(value, true, "message")</code> checks a boolean invariant.', '<code>trace_span</code> measures work inside the frame budget.'],
        try: ['Break an assertion and run Run Tests.', 'Add a third test case.', 'Wrap the slowest call in a trace span.'],
        out: 'The emulator shows test function names, pass state and measured frame time.'
    },
    '06_closures_higher_order': {
        idea: 'Reusable functions replace inline closures in runnable lessons. Passing values as parameters makes captured data explicit, and a named helper can be called from a loop or from another function.',
        walk: ['<code>compute_weighted</code> receives all values as typed parameters.', '<code>weighted_score</code> calls the helper with explicit arguments.', '<code>add_bonus</code> is a reusable transformation for one score.', '<code>boost_scores</code> uses <code>for in</code> and <code>list_push</code> to build a new list.'],
        try: ['Change the extra value passed to <code>compute_weighted</code>.', 'Add another helper and call it from <code>boost_scores</code>.', 'Change the bonus passed to <code>weighted_score</code>.'],
        out: 'The emulator shows the original scores and the transformed list.'
    },
    '07_state_basics': {
        idea: 'A store is typed state with public mutators. UI code reads it reactively, so one update propagates to every bound widget in the same frame.',
        walk: ['<code>store</code> declares the state type.', 'Fields such as <code>value</code> hold the current snapshot.', 'A public <code>fn</code> mutator validates and updates state.', '<code>ui_commit</code> publishes the change to the UI tree.'],
        try: ['Add a second field to the store.', 'Change the increment step.', 'Add a guard that rejects negative updates.'],
        out: 'The emulator shows the store value and the last mutator called.'
    },
    '08_ui_basics': {
        idea: 'A Lumex screen is a typed function that returns a widget tree. There is no markup compiler in the middle: the same language builds the tree and handles its events.',
        walk: ['<code>screen</code> declares a screen.', '<code>ui_text</code>, <code>ui_button</code> and layout calls create widgets.', 'A store field supplies the visible value.', '<code>ui_commit</code> applies updates at frame boundaries.'],
        try: ['Change the button label.', 'Add a text widget that shows the store value.', 'Switch the layout direction.'],
        out: 'The emulator renders the screen with your edited labels and values.'
    },
    '09_files_errors': {
        idea: 'File and error handling in Lumex is guarded by default. Paths are checked before access and errors are returned as values you must handle.',
        walk: ['<code>path_safe()</code> validates a path string.', '<code>file_read()</code> returns a result instead of throwing.', 'A guard exits early on failure.', '<code>print()</code> reports the recovered state.'],
        try: ['Use a traversal path and inspect the guard.', 'Read a missing file.', 'Add a fallback message for the error branch.'],
        out: 'The emulator shows the sanitized path and the handled error state.'
    },
    '10_compiler_lsp': {
        idea: 'The compiler pipeline is visible: source becomes tokens, then an AST, then checked IR, then a native binary. The LSP exposes the same analysis to the editor.',
        walk: ['The lexer produces tokens with positions.', 'The parser builds an abstract syntax tree.', 'Ownership and type checks annotate the AST.', 'LLVM lowering emits MLIR and LLVM IR for the target.'],
        try: ['Introduce a syntax error and read the diagnostic.', 'Hover a symbol in the editor to see LSP info.', 'Compare IR before and after a small code change.'],
        out: 'The emulator shows the pipeline stages and the latest diagnostic count.'
    }
};

function deepDive(lesson, index = guidedStepIndex) {
    const steps = Array.isArray(lesson?.steps) ? lesson.steps : [];
    const number = Math.max(0, Math.min(steps.length - 1, Number(index) || 0));
    const step = steps[number] || '';
    const guide = stepExplanation(lesson, step, number);
    const lines = codeLinesForStep(lesson, step, number);
    const walk = (guide.walkthrough || []).map(item => `<li><code>${escapeHtml(item.line)}</code> — ${escapeHtml(item.note)}</li>`).join('');
    const tryIt = (guide.tryIt || []).map(item => `<li>${escapeHtml(item)}</li>`).join('');
    const pitfalls = (guide.pitfalls || []).map(item => `<li>${escapeHtml(item)}</li>`).join('');
    const sample = lines.slice(0, 12).join('\n');
    return `<div class="deep-card">
        <div class="deep-title">Deep Dive · step ${number + 1} of ${steps.length || 1}</div>
        <div class="deep-grid">
            <div class="deep-item"><strong>Big idea</strong>${escapeHtml(guide.overview)}</div>
            <div class="deep-item"><strong>Line-by-line</strong><ol>${walk || '<li>No matching line was found for this step.</li>'}</ol></div>
            <div class="deep-item"><strong>Try it yourself</strong><ul>${tryIt || '<li>Change one value and compile again.</li>'}</ul></div>
            <div class="deep-item"><strong>What you should see</strong>${escapeHtml(guide.expected)}</div>
            <div class="deep-item"><strong>Avoid these mistakes</strong><ul>${pitfalls || '<li>Keep the declared type and guard intact.</li>'}</ul></div>
        </div>
        <div class="deep-code">${escapeHtml(sample || String(lesson?.code || '').split('\n').slice(0, 12).join('\n'))}</div>
    </div>`;
}
