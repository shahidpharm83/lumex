const WORKSPACE_KEY = 'lumexWorkspaceV2';
const PROJECT_KEY = 'lumexProjectV2';
const DB_KEY = 'lumexDatabaseV2';
let autosaveTimer = null;
let hotTimer = null;
let restoringWorkspace = false;
let wizardStep = 1;
let treeContextKey = '__tree_root__';
let treeClipboard = null;
const DEFAULT_TREE_NODES = {
    src: { type: 'folder', path: 'src', name: 'src' },
    main: { type: 'file', path: 'src/main.lumex', name: 'main.lumex', icon: 'fa-file-code' },
    fullui: { type: 'file', path: 'src/all_ui_components.lumex', name: 'all_ui_components.lumex', icon: 'fa-layer-group' },
    backend: { type: 'file', path: 'src/backend_orm.lumex', name: 'backend_orm.lumex', icon: 'fa-database' },
    ai: { type: 'file', path: 'src/ai_rag_tensor.lumex', name: 'ai_rag_tensor.lumex', icon: 'fa-brain' },
    crypto: { type: 'file', path: 'src/security_crypto.lumex', name: 'security_crypto.lumex', icon: 'fa-shield-halved' }
};
let activeFileKey = null;
let localDirHandle = null;
let localFileHandles = new Map();
let localParentHandles = new Map();

function loadJson(key, fallback) {
    try {
        const raw = localStorage.getItem(key);
        return raw ? JSON.parse(raw) : fallback;
    } catch (e) {
        return fallback;
    }
}

function defaultDbState() {
    return {
        name: 'app_data',
        engine: 'sqlite',
        connection: 'local',
        selected: 'users',
        tables: [
            { name: 'users', columns: ['id', 'name', 'email', 'role'], rows: [[1, 'Ada Lovelace', 'ada@lumex.dev', 'admin'], [2, 'Grace Hopper', 'grace@lumex.dev', 'developer']] },
            { name: 'orders', columns: ['id', 'customer_code', 'amount_cents', 'status'], rows: [[101, 'ACME-01', 12500, 'CREATED'], [102, 'NORTH-22', 8900, 'PAID']] },
            { name: 'events', columns: ['id', 'kind', 'frame_us'], rows: [[1, 'ui_commit', 142], [2, 'query', 820]] }
        ]
    };
}

function normalizeDb(state) {
    const base = defaultDbState();
    if (!state || typeof state !== 'object') return base;
    const tables = Array.isArray(state.tables) && state.tables.length ? state.tables.map(t => ({
        name: String(t.name || 'table'),
        columns: Array.isArray(t.columns) && t.columns.length ? t.columns.map(String) : ['id', 'value'],
        rows: Array.isArray(t.rows) ? t.rows : []
    })) : base.tables;
    return {
        name: state.name || base.name,
        engine: state.engine || base.engine,
        connection: state.connection || base.connection,
        selected: tables.some(t => t.name === state.selected) ? state.selected : tables[0].name,
        tables
    };
}

let currentProject = loadJson(PROJECT_KEY, null);
let dbState = normalizeDb(loadJson(DB_KEY, null));

function setSaveStatus(text) {
    const el = document.getElementById('saveStatus');
    if (el) el.innerText = text;
}

function setDbStatus(text) {
    const el = document.getElementById('dbStatus');
    if (el) el.textContent = text;
}

function workspaceState() {
    return {
        code: document.getElementById('codeEditor').value,
        fileName: document.getElementById('activeFileName').innerText,
        target: document.getElementById('targetSelect').value,
        project: currentProject,
        db: dbState,
        savedAt: Date.now()
    };
}

function persistWorkspace() {
    try {
        const state = workspaceState();
        localStorage.setItem(WORKSPACE_KEY, JSON.stringify(state));
        localStorage.setItem(PROJECT_KEY, JSON.stringify(currentProject));
        localStorage.setItem(DB_KEY, JSON.stringify(dbState));
    } catch (e) {
        setSaveStatus('Save failed');
    }
}

function timestamp() {
    return new Date().toLocaleTimeString();
}

function hotReloadPreview() {
    const code = document.getElementById('codeEditor').value;
    const lesson = typeof activeLesson !== 'undefined' ? activeLesson : null;
    if (typeof renderLessonEmulatorPreview === 'function') renderLessonEmulatorPreview(code, lesson);
    const pane = document.getElementById('paneEmulator');
    if (pane && !pane.classList.contains('hidden')) loadDeviceProfile(document.getElementById('deviceProfileSelect').value || 'android_phone');
    logToConsole(`[Hot Reload] Emulator preview refreshed from edited source at ${timestamp()}.`);
}

window.updateCodePreview = function () {
    if (restoringWorkspace) return;
    setSaveStatus('Saving...');
    clearTimeout(autosaveTimer);
    autosaveTimer = setTimeout(() => {
        persistWorkspace();
        setSaveStatus(`Saved ${timestamp()}`);
        saveActiveLocalFile();
    }, 350);
    clearTimeout(hotTimer);
    hotTimer = setTimeout(hotReloadPreview, 700);
};

function restoreWorkspace() {
    const state = loadJson(WORKSPACE_KEY, null);
    if (!state) {
        setSaveStatus('Saved');
        return;
    }
    restoringWorkspace = true;
    if (state.project) currentProject = state.project;
    if (state.db) dbState = normalizeDb(state.db);
    if (typeof state.code === 'string') {
        const staleBinary = state.code.startsWith('[binary file ·');
        const fallback = staleBinary && currentProject
            ? (ensureProjectNodes(currentProject).find(node => node.type === 'file' && node.key === 'main') || ensureProjectNodes(currentProject).find(node => node.type === 'file' && /(^|\/)main\.lumex$/i.test(node.path || '')) || ensureProjectNodes(currentProject).find(node => node.type === 'file'))?.code
            : null;
        document.getElementById('codeEditor').value = staleBinary && typeof fallback === 'string' ? fallback : state.code;
    }
    if (state.fileName) document.getElementById('activeFileName').innerText = state.fileName;
    if (state.target) document.getElementById('targetSelect').value = state.target;
    window.lumexResetEditorHistory?.();
    if (currentProject) renderProjectFiles(currentProject);
    renderDbManager();
    restoringWorkspace = false;
    setSaveStatus(`Restored ${timestamp()}`);
    logToConsole('[Auto-save] Workspace restored from local storage.');
}

const PLATFORM_OPTIONS = [
    { id: 'platWindows', value: 'Windows' },
    { id: 'platLinux', value: 'Linux' },
    { id: 'platMac', value: 'macOS' },
    { id: 'platIos', value: 'iOS' },
    { id: 'platAndroid', value: 'Android' },
    { id: 'platWeb', value: 'Web (WASM)' },
    { id: 'platEmbedded', value: 'Embedded/IoT' },
    { id: 'platHarmony', value: 'HarmonyOS' },
    { id: 'platOthers', value: 'others' }
];

const DB_ENGINE_LABELS = {
    none: 'None', mysql: 'MySQL', pgsql: 'PostgreSQL', mssql: 'Microsoft SQL Server',
    nosql: 'NoSQL / Document', oracle: 'Oracle', firebase: 'Firebase / Firestore',
    sqlite: 'SQLite', redis: 'Redis', mongodb: 'MongoDB', cassandra: 'Apache Cassandra',
    dynamodb: 'Amazon DynamoDB', supabase: 'Supabase / Postgres', clickhouse: 'ClickHouse',
    cockroach: 'CockroachDB', db2: 'IBM Db2'
};

const WIZARD_STEPS = [
    { label: 'Details', icon: 'fa-file-circle-plus' },
    { label: 'Target', icon: 'fa-crosshairs' },
    { label: 'Features', icon: 'fa-screwdriver-wrench' },
    { label: 'Review', icon: 'fa-check-double' }
];

function openProjectWizard() {
    wizardStep = 1;
    const p = currentProject || {};
    const isElectron = window.lumexRuntime === 'electron';
    const storage = isElectron ? 'local' : (p.storage === 'local' ? 'local' : 'cloud');
    document.getElementById('storageLocal').checked = storage === 'local';
    document.getElementById('storageCloud').checked = storage === 'cloud';
    document.getElementById('projFolder').value = p.sourcePath || p.folder || '.';
    if (typeof syncProjectStorageUI === 'function') syncProjectStorageUI();
    if (isElectron && typeof chooseProjectFolder === 'function') chooseProjectFolder();
    document.getElementById('projName').value = p.name || 'my_lumex_app';
    document.getElementById('projAuthor').value = p.author || 'Lumex Developer';
    document.getElementById('projDesc').value = p.description || 'A native Lumex application with reactive UI and a 240Hz frame budget.';
    const appType = p.appType || p.template || 'fullstack';
    document.getElementById('projAppType').value = appType;
    document.getElementById('projTarget').value = p.target || 'Windows';
    document.getElementById('projSdk').value = p.sdk || 'stable';
    document.getElementById('projPackage').value = p.package || 'com.lumex.app';
    const savedPlatforms = Array.isArray(p.platforms) ? p.platforms : ['Windows', 'Web (WASM)'];
    PLATFORM_OPTIONS.forEach(o => {
        const box = document.getElementById(o.id);
        if (box) box.checked = savedPlatforms.includes(o.value);
    });
    const dbEngineSelect = document.getElementById('projDbEngine');
    dbEngineSelect.innerHTML = Object.entries(DB_ENGINE_LABELS).map(([value, label]) => `<option value="${value}">${escapeHtml(label)}</option>`).join('');
    dbEngineSelect.value = p.databaseEngine || dbState.engine || 'sqlite';
    document.getElementById('projDbName').value = p.databaseName || dbState.name || 'app_data';
    const features = p.features || {};
    document.getElementById('featUi').checked = features.ui !== false;
    document.getElementById('featDb').checked = features.db !== false;
    document.getElementById('featAi').checked = !!features.ai;
    document.getElementById('featSecurity').checked = features.security !== false;
    document.getElementById('featTests').checked = features.tests !== false;
    renderWizard();
    document.getElementById('projectWizardModal').classList.add('open');
}

function closeProjectWizard() {
    document.getElementById('projectWizardModal').classList.remove('open');
}

function toggleAllPlatforms(checked) {
    PLATFORM_OPTIONS.forEach(o => {
        const box = document.getElementById(o.id);
        if (box) box.checked = !!checked;
    });
}

function collectProjectDraft() {
    return {
        name: document.getElementById('projName').value.trim() || 'my_lumex_app',
        author: document.getElementById('projAuthor').value.trim() || 'Lumex Developer',
        description: document.getElementById('projDesc').value.trim() || 'A native Lumex application.',
        storage: document.querySelector('input[name="projStorage"]:checked')?.value || 'cloud',
        folder: document.getElementById('projFolder').value.trim() || '.',
        appType: document.getElementById('projAppType').value,
        template: document.getElementById('projAppType').value,
        target: document.getElementById('projTarget').value,
        sdk: document.getElementById('projSdk').value,
        package: document.getElementById('projPackage').value.trim() || 'com.lumex.app',
        platforms: PLATFORM_OPTIONS.filter(o => document.getElementById(o.id) && document.getElementById(o.id).checked).map(o => o.value),
        databaseEngine: document.getElementById('projDbEngine').value,
        databaseName: document.getElementById('projDbName').value.trim() || 'app_data',
        features: {
            ui: document.getElementById('featUi').checked,
            db: document.getElementById('featDb').checked,
            ai: document.getElementById('featAi').checked,
            security: document.getElementById('featSecurity').checked,
            tests: document.getElementById('featTests').checked,
            autoSave: true,
            hotReload: true
        },
        createdAt: new Date().toISOString()
    };
}

function renderWizard() {
    document.getElementById('wizardStepper').innerHTML = WIZARD_STEPS.map((s, i) => {
        const n = i + 1;
        const state = n === wizardStep ? 'active' : (n < wizardStep ? 'done' : '');
        return `<div class="wizard-step ${state}"><span class="step-dot">${n < wizardStep ? '✓' : n}</span><span>${s.label}</span><i class="fa-solid ${s.icon} ml-auto opacity-60"></i></div>`;
    }).join('');
    document.querySelectorAll('.wizard-panel').forEach(panel => {
        panel.classList.toggle('active', Number(panel.dataset.step) === wizardStep);
    });
    document.getElementById('wizardHint').innerText = `Step ${wizardStep} of 4`;
    const back = document.getElementById('wizardBackBtn');
    const next = document.getElementById('wizardNextBtn');
    const create = document.getElementById('wizardCreateBtn');
    back.style.opacity = wizardStep === 1 ? '0.45' : '1';
    back.disabled = wizardStep === 1;
    next.classList.toggle('hidden', wizardStep === 4);
    create.classList.toggle('hidden', wizardStep !== 4);
    if (wizardStep === 4) {
        const p = collectProjectDraft();
        const f = p.features;
        const enabled = Object.keys(f).filter(k => f[k]).join(', ');
        const platforms = p.platforms.length ? p.platforms.join(', ') : 'none selected';
        document.getElementById('wizardReview').innerHTML = [
            ['Project', p.name], ['Description', p.description], ['Author', p.author],
            ['Storage', p.storage === 'local' ? `Local folder · ${p.folder}` : 'Cloud workspace'],
            ['Package', p.package], ['App type', p.appType], ['Primary target', p.target],
            ['Platform matrix', platforms], ['SDK', p.sdk],
            ['Database engine', DB_ENGINE_LABELS[p.databaseEngine] || p.databaseEngine],
            ['Database', p.databaseName], ['Features', enabled]
        ].map(([k, v]) => `<div class="review-row"><span>${escapeHtml(k)}</span><span>${escapeHtml(String(v))}</span></div>`).join('');
    }
}

function wizardNext() {
    if (wizardStep === 1 && !document.getElementById('projName').value.trim()) {
        document.getElementById('projName').focus();
        setSaveStatus('Project name required');
        return;
    }
    if (wizardStep === 1 && document.querySelector('input[name="projStorage"]:checked')?.value === 'local' && !document.getElementById('projFolder').value.trim()) {
        document.getElementById('projFolder').focus();
        setSaveStatus('Project folder required');
        return;
    }
    if (wizardStep === 2 && !PLATFORM_OPTIONS.some(o => document.getElementById(o.id) && document.getElementById(o.id).checked)) {
        setSaveStatus('Select at least one platform');
        return;
    }
    if (wizardStep < 4) wizardStep += 1;
    renderWizard();
}

function wizardBack() {
    if (wizardStep > 1) wizardStep -= 1;
    renderWizard();
}

function edition2Indent(code) {
    return String(code || '').split('\n').map(line => {
        const leading = line.match(/^ */)[0].length;
        return `${'  '.repeat(Math.floor(leading / 2))}${line.slice(leading)}`;
    }).join('\n');
}

function testsSnippet() {
    return edition2Indent('lx_test smoke_test() {\n    lx_expect_true(true)\n}\n\nlx_test project_ready() {\n    lx_expect_eq(1, 1)\n}');
}

function appTypeCode(type) {
    if (type === 'empty') return edition2Indent('fn main() -> Int {\n    return 0\n}');
    if (type === 'cli') return edition2Indent('fn main(args: List<String>) -> Int {\n    const count: Int = lx_list_len(args)\n    print("lumex cli ready with " + str(count) + " args")\n    return 0\n}');
    if (type === 'backend') return edition2Indent(codeSnippets.backend);
    if (type === 'fullstack') return edition2Indent(`${codeSnippets.main}\n\n${codeSnippets.backend}`);
    if (type === 'game') return edition2Indent(`store GameStore {
  var score: Int = 0
  var frame: Int = 0

  fn tick() -> Void {
    score = score + 10
    frame = frame + 1
    lx_mark_dirty("game_hud")
  }
}

screen GameScreen(fps_cap: Int) {
  Scaffold(fps_cap: fps_cap) {
    Container(pad: 12.0) {
      Column(gap: 8.0) {
        Text("Score: " + str(GameStore.score), size: 18.0)
        Text("Frame: " + str(GameStore.frame), size: 12.0)
        Button("Advance", on_tap: () => {
          GameStore.tick()
        })
      }
    }
  }
}`);
    return edition2Indent(codeSnippets.main);
}

function projectTemplateCode(p) {
    const type = p.appType || p.template || 'fullstack';
    const base = appTypeCode(type);
    const extras = [];
    if (p.features.db && p.databaseEngine !== 'none') extras.push(codeSnippets.backend);
    if (p.features.ui && !['frontend', 'fullstack', 'game'].includes(type)) extras.push(codeSnippets.fullui);
    if (p.features.ai) extras.push(codeSnippets.ai);
    if (p.features.security && !['backend', 'fullstack'].includes(type)) extras.push(codeSnippets.crypto);
    if (p.features.tests) extras.push(testsSnippet());
    return [base, ...extras.filter(x => x && x !== base && !base.includes(x))].join('\n\n');
}

function fullStackProjectFileCode(p, key) {
    const quote = value => `"${String(value).replace(/\\/g, '\\\\').replace(/"/g, '\\"').replace(/[\r\n]/g, ' ')}"`;
    const xmlEscape = value => String(value).replace(/&/g, '&amp;').replace(/</g, '&lt;').replace(/>/g, '&gt;').replace(/"/g, '&quot;').replace(/'/g, '&apos;');
    const packageId = String(p.package || 'com.lumex.app');
    const platforms = Array.isArray(p.platforms) && p.platforms.length ? p.platforms : ['Windows', 'Web (WASM)'];
    const features = p.features || {};
    const targetNames = {
        'Android': 'android',
        'iOS': 'ios',
        'Windows': 'windows',
        'Linux': 'linux',
        'macOS': 'macos',
        'Web (WASM)': 'web',
        'Embedded/IoT': 'embedded',
        'HarmonyOS': 'harmonyos',
        'others': 'others'
    };
    const enabledTargets = platforms.map(platform => targetNames[platform]).filter(Boolean);
    const nameLabel = String(p.name || 'my_lumex_app').replace(/[\r\n]/g, ' ');
    const xmlName = xmlEscape(nameLabel);
    const xmlPackageId = xmlEscape(packageId);
    const source = {
        'lumex.toml': `[project]\nname = ${quote(nameLabel)}\npackage = ${quote(packageId)}\nversion = "0.1.0"\nlanguage = "lumex"\nextension = ".lumex"\nbundle_extension = ".lumexb"\nsdk_channel = ${quote(p.sdk || 'stable')}\nauthor = ${quote(p.author || 'Lumex Developer')}\ndescription = ${quote(p.description || 'A cross-platform Lumex application.')}\n\n[compiler]\noptimize = "release"\nmin_size = true\nstrict_modular_max_lines = 250\n\n[ui]\ndefault_fps_cap = 240\nframe_budget_us = 4166\n\n[features]\nui = ${features.ui !== false}\ndatabase = ${features.db !== false && p.databaseEngine !== 'none'}\nai = ${features.ai === true}\nsecurity = ${features.security !== false}\ntests = ${features.tests !== false}\n\n[targets]\nenabled = [${enabledTargets.map(quote).join(', ')}]\n`,
        'lumex.lock': `# Generated by Lumex Studio. Resolve packages with the Lumex package manager.\nlock_version = 1\nsdk_channel = ${quote(p.sdk || 'stable')}\nproject_version = "0.1.0"\n`,
        'README.md': `# ${nameLabel}\n\nCross-platform Lumex application scaffold.\n\n## Quickstart\n\n\`\`\`sh\nlumex check\nlumex sim --target ${enabledTargets[0] || 'windows'} --fps 240\nlumex build --target ${enabledTargets[0] || 'windows'} --min-size\n\`\`\`\n\nProject configuration is in \`lumex.toml\`. Copy \`.env.example\` to \`.env\` and fill in local development values before starting backend services.\n`,
        '.gitignore': `# Lumex build outputs\n/build/\n/dist/\n/target/\n*.lumexdb\n\n# Local configuration and credentials\n.env\n.env.*.local\n\n# Editor and OS state\n.vscode/\n.idea/\n.DS_Store\nThumbs.db\n`,
        '.env.example': `DB_URI=sqlite://./${nameLabel}.lumexdb\nAPI_BASE_URL=http://127.0.0.1:8080\nJWT_SECRET=replace-with-a-local-random-secret\nAI_KEY=\n`,
        'main.lumex': `fn main() -> Void {\n    print("${nameLabel} started on " + lx_platform_name())\n}\n`,
        'lib/main.lumex': `fn lib_main() -> Void {\n    print("${nameLabel} library ready on " + lx_platform_name())\n}\n\nfn main() -> Void {\n    lib_main()\n}\n`,
        'lib/shared/models/user_model.lumex': `module ${packageId}.shared.user_model\n\nclass UserRecord\n    id: Int\n    email: String\n    display_name: String\n    role: String\n    password_hash: String\n    created_at_sec: Int\n`,
        'lib/shared/models/order_model.lumex': `module ${packageId}.shared.order_model\n\nclass OrderRecord\n    id: Int\n    user_id: Int\n    order_code: String\n    amount_cents: Int\n    status: String\n    created_at_sec: Int\n\nclass OrderItemRecord\n    id: Int\n    order_id: Int\n    sku: String\n    qty: Int\n    unit_price_cents: Int\n`,
        'lib/shared/contracts/auth_contract.lumex': `module ${packageId}.shared.auth_contract\n\nclass LoginRequest\n    email: String\n    password: String\n\nclass AuthTokenResponse\n    token: String\n    refresh_token: String\n    expires_in_sec: Int\n`,
        'lib/shared/contracts/order_contract.lumex': `module ${packageId}.shared.order_contract\n\nclass CreateOrderRequest\n    order_code: String\n    amount_cents: Int\n\nclass OrderListResponse\n    orders: List<OrderRecord>\n    next_cursor: String\n`,
        'lib/shared/validation/input_guards.lumex': `module ${packageId}.shared.input_guards\n\nimport lumex.std.*\n\nfn is_valid_email(value: String) -> Bool\n    return is_email(value)\n\nfn is_safe_path(value: String) -> Bool\n    return path_is_safe(value)\n\nfn is_safe_url(value: String) -> Bool\n    return url_is_safe(value)\n`,
        'lib/shared/security/crypto_helpers.lumex': `module ${packageId}.shared.crypto_helpers\n\nimport lumex.std.*\n\nfn hash_secret(secret: String) -> String\n    return sha256(secret)\n\nfn sign_payload(payload: String, secret: String) -> String\n    return hmac_sha256(secret, payload)\n\nfn redact_secret(value: String) -> String\n    return secret_redact(value)\n`,
        'lib/frontend/frontend_app.lumex': `import { HomeScreen } from "screens/home_screen.lumex"\nimport { SplashScreen } from "screens/splash_screen.lumex"\n\nclass FrontendApp() {\n    lx_router_new(initial: SplashScreen, home: HomeScreen)\n}\n`,
        'lib/frontend/theme/app_colors.lumex': `fn register_app_colors() : Void {\n    Columnor_hex("primary", "#6366f1")\n    Columnor_hex("surface", "#0f172a")\n    Columnor_hex("background", "#020617")\n    Columnor_hex("danger", "#ef4444")\n}\n`,
        'lib/frontend/theme/app_typography.lumex': `fn register_app_typography() : Void {\n    lx_font_load("body", "Inter")\n    lx_font_scale("body", 14.0, 32.0)\n    lx_font_weight("heading", 700)\n}\n`,
        'lib/frontend/theme/platform_theme.lumex': `fn resolve_platform_theme(platform: String) : String {\n    return lx_theme_for_platform(platform, "adaptive")\n}\n`,
        'lib/frontend/state/auth_store.lumex': `store AuthStore {\n    var token: String = ""\n    var role: String = "guest"\n\n    fn set_session(value: String, next_role: String) : Void {\n        token = value\n        role = next_role\n        lx_mark_dirty("auth")\n    }\n}\n`,
        'lib/frontend/state/order_store.lumex': `store OrderStore {\n    var orders: List<OrderRecord> = []\n    var undo_stack: List<OrderRecord> = []\n\n    fn replace_orders(next: List<OrderRecord>) : Void {\n        undo_stack = orders\n        orders = next\n        lx_mark_dirty("orders")\n    }\n}\n`,
        'lib/frontend/state/offline_sync_store.lumex': `store OfflineSyncStore {\n    var pending_mutations: List<String> = []\n\n    fn enqueue(mutation: String) : Void {\n        lx_sync_queue_push(pending_mutations, mutation)\n    }\n\n    fn flush() : Void {\n        lx_sync_queue_run_now(pending_mutations, "lww")\n    }\n}\n`,
        'lib/frontend/services/api_client.lumex': `fn get_orders() : List<OrderRecord> {\n    return lx_http_get(lx_env_get("API_BASE_URL") + "/api/v1/orders")\n}\n\nfn create_order(payload: CreateOrderRequest) : OrderRecord {\n    return lx_http_post(lx_env_get("API_BASE_URL") + "/api/v1/orders", payload)\n}\n`,
        'lib/frontend/services/local_ai_client.lumex': `fn search_local_help(query: String) : List<String> {\n    const embedding = lx_ai_embed(query)\n    return lx_semantic_search("help_index", embedding, 5)\n}\n`,
        'lib/frontend/widgets/adaptive_scaffold.lumex': `class AdaptiveScaffold(title: String) {\n    AdaptiveLayout(title, compact: "stack", expanded: "split")\n}\n`,
        'lib/frontend/widgets/primary_button.lumex': `class PrimaryButton(label: String, on_tap: lx_callback) {\n    Button(label, radius: lx_platform_radius(), haptic: true, on_tap: on_tap)\n}\n`,
        'lib/frontend/widgets/order_list_tile.lumex': `class OrderListTile(order: OrderRecord) {\n    Row { Text(order.order_code) Text(order.status) }\n}\n`,
        'lib/frontend/screens/splash_screen.lumex': `screen SplashScreen(fps_cap: 240) {\n    Scaffold(fps_cap: 240) {\n        Column(gap: 12.0) {\n            Text("${nameLabel}", size: 24.0)\n            ProgressIndicator()\n        }\n    }\n}\n`,
        'lib/frontend/screens/home_screen.lumex': `screen HomeScreen(fps_cap: 240) {\n    Scaffold(fps_cap: 240) {\n        Column(gap: 12.0) {\n            Text("${nameLabel}", size: 24.0)\n            Text("Orders", size: 16.0)\n            OrderList(OrderStore.orders, recycle: true)\n        }\n    }\n}\n`,
        'lib/frontend/screens/order_detail_screen.lumex': `screen OrderDetailScreen(order_id: Int, fps_cap: 240) {\n    Scaffold(fps_cap: 240) {\n        Column(gap: 10.0) {\n            Text("Order details", size: 20.0)\n            OrderDetails(order_id)\n        }\n    }\n}\n`,
        'lib/backend/server_main.lumex': `import { register_health_routes } from "routes/health_routes.lumex"\nimport { register_auth_routes } from "routes/auth_routes.lumex"\nimport { register_order_routes } from "routes/order_routes.lumex"\nimport { init_db_and_cache } from "config/db_pool.lumex"\n\nfn start_backend_server() : Void {\n    const ctx = init_db_and_cache()\n    const router = lx_router_new()\n    register_health_routes(router, ctx)\n    register_auth_routes(router, ctx)\n    register_order_routes(router, ctx)\n    const server = lx_http_server("0.0.0.0", 8080)\n    lx_http_listen(server, router)\n}\n`,
        'lib/backend/config/db_pool.lumex': `fn init_db_and_cache() : lx_ctx {\n    const pool = lx_pool_cfg(max: 16, timeout_ms: 5000)\n    const db = lx_db_connect(lx_env_get("DB_URI"), pool)\n    const cache = lx_cache_new(ttl_sec: 60)\n    return lx_ctx_new(db, cache)\n}\n`,
        'lib/backend/migrations/001_init_users.sql': `CREATE TABLE users (\n    id INTEGER PRIMARY KEY AUTOINCREMENT,\n    email TEXT NOT NULL UNIQUE,\n    display_name TEXT NOT NULL,\n    role TEXT NOT NULL DEFAULT 'user',\n    password_hash TEXT NOT NULL,\n    created_at_sec INTEGER NOT NULL\n);\n`,
        'lib/backend/migrations/002_init_orders.sql': `CREATE TABLE orders (\n    id INTEGER PRIMARY KEY AUTOINCREMENT,\n    user_id INTEGER NOT NULL,\n    order_code TEXT NOT NULL UNIQUE,\n    amount_cents INTEGER NOT NULL,\n    status TEXT NOT NULL,\n    created_at_sec INTEGER NOT NULL\n);\n`,
        'lib/backend/middleware/auth_rbac_mw.lumex': `fn authorize(token: String, permission: String) : Bool {\n    const claims = lx_token_verify(token, lx_env_get("JWT_SECRET"))\n    return lx_role_has(claims.role, permission) && lx_perm_allow(claims, permission)\n}\n`,
        'lib/backend/middleware/rate_security_mw.lumex': `fn allow_request(ip: String) : Bool {\n    lx_security_headers()\n    return lx_rate_allow(ip, 120, 60) && lx_csrf_valid()\n}\n`,
        'lib/backend/repositories/user_repo.lumex': `import { UserRecord } from "../../shared/models/user_model.lumex"\n\nfn find_user_by_id(ctx: lx_ctx, id: Int) : UserRecord {\n    return lx_orm_find_by_id(ctx.db, UserRecord, id)\n}\n`,
        'lib/backend/repositories/order_repo.lumex': `import { OrderRecord } from "../../shared/models/order_model.lumex"\n\nfn insert_order(ctx: lx_ctx, order: OrderRecord) : OrderRecord {\n    lx_db_tx(ctx.db, () => {\n        lx_orm_insert(ctx.db, order)\n        lx_tx_commit(ctx.db)\n    })\n    return order\n}\n`,
        'lib/backend/services/order_service.lumex': `import { insert_order } from "../repositories/order_repo.lumex"\n\nfn create_order(ctx: lx_ctx, order: OrderRecord) : OrderRecord {\n    const saved = insert_order(ctx, order)\n    lx_cache_put(ctx.cache, "order:" + saved.order_code, saved)\n    lx_job_q_push(ctx.jobs, "index_order", saved.order_code)\n    return saved\n}\n`,
        'lib/backend/services/realtime_hub.lumex': `fn broadcast_order_event(topic: String, payload: String) : Void {\n    lx_ws_send(topic, payload)\n    lx_pubsub_publish("orders", payload)\n}\n`,
        'lib/backend/services/rag_ai_service.lumex': `fn retrieve_order_context(query: String) : List<String> {\n    const embedding = lx_ai_embed(query)\n    return lx_vec_index_search("orders", embedding, 5)\n}\n`,
        'lib/backend/routes/health_routes.lumex': `fn register_health_routes(router: lx_router, ctx: lx_ctx) : Void {\n    lx_route_get(router, "/health", () => lx_health_ok(lx_db_ping(ctx.db)))\n}\n`,
        'lib/backend/routes/auth_routes.lumex': `fn register_auth_routes(router: lx_router, ctx: lx_ctx) : Void {\n    lx_route_post(router, "/api/v1/auth/login", (request) => lx_auth_login(ctx, request))\n    lx_route_post(router, "/api/v1/auth/refresh", (request) => lx_auth_refresh(ctx, request))\n}\n`,
        'lib/backend/routes/order_routes.lumex': `fn register_order_routes(router: lx_router, ctx: lx_ctx) : Void {\n    lx_route_get(router, "/api/v1/orders", (request) => lx_orders_list(ctx, request))\n    lx_route_post(router, "/api/v1/orders", (request) => lx_orders_create(ctx, request))\n    lx_route_put(router, "/api/v1/orders", (request) => lx_orders_update(ctx, request))\n    lx_route_delete(router, "/api/v1/orders", (request) => lx_orders_delete(ctx, request))\n}\n`,
        'test/shared_validation_test.lumex': `lx_test_case input_guards() {\n    lx_expect_eq(is_valid_email("dev@example.test"), true)\n    lx_expect_eq(is_safe_path("../secrets"), false)\n}\n`,
        'test/frontend_render_test.lumex': `lx_test_case home_screen_renders() {\n    const screen = lx_render_test(HomeScreen)\n    lx_expect_true(lx_node_exists(screen, "Orders"))\n}\n`,
        'test/backend_api_test.lumex': `lx_test_case health_endpoint_responds() {\n    const response = lx_test_get("/health")\n    lx_expect_eq(response.status, 200)\n}\n`,
        'test/frame_budget_bench.lumex': `lx_bench_run home_screen_frame_budget() {\n    lx_expect_lt(lx_frame_time_us(), 4166)\n}\n`,
        'assets/locales/en.json': JSON.stringify({ 'app.title': nameLabel, 'auth.login': 'Sign in', 'orders.title': 'Orders' }, null, 2) + '\n',
        'assets/locales/bn.json': JSON.stringify({ 'app.title': nameLabel, 'auth.login': 'লগ ইন', 'orders.title': 'অর্ডার' }, null, 2) + '\n',
        'assets/locales/es.json': JSON.stringify({ 'app.title': nameLabel, 'auth.login': 'Iniciar sesión', 'orders.title': 'Pedidos' }, null, 2) + '\n',
        'assets/locales/ar.json': JSON.stringify({ 'app.title': nameLabel, 'auth.login': 'تسجيل الدخول', 'orders.title': 'الطلبات', 'direction': 'rtl' }, null, 2) + '\n',
        'assets/locales/hi.json': JSON.stringify({ 'app.title': nameLabel, 'auth.login': 'साइन इन करें', 'orders.title': 'ऑर्डर' }, null, 2) + '\n',
        'assets/locales/zh.json': JSON.stringify({ 'app.title': nameLabel, 'auth.login': '登录', 'orders.title': '订单' }, null, 2) + '\n',
        'assets/locales/ja.json': JSON.stringify({ 'app.title': nameLabel, 'auth.login': 'ログイン', 'orders.title': '注文' }, null, 2) + '\n'
    };
    if (source[key]) return edition2Indent(source[key]);

    const platformFiles = {
        'android/android_target.toml': `[target]\nplatform = "android"\npackage_id = ${quote(packageId)}\nmin_sdk = 26\ntarget_sdk = 35\nrefresh_rate_hz = 240\n`,
        'ios/ios_target.toml': `[target]\nplatform = "ios"\nbundle_id = ${quote(packageId)}\ndeployment_target = "15.0"\nsafe_area = true\n`,
        'windows/windows_target.toml': `[target]\nplatform = "windows"\napp_id = ${quote(packageId)}\nhigh_dpi = true\nwindow_width = 1280\nwindow_height = 800\n`,
        'linux/linux_target.toml': `[target]\nplatform = "linux"\napp_id = ${quote(packageId)}\npackage_formats = ["appimage", "deb"]\n`,
        'macos/macos_target.toml': `[target]\nplatform = "macos"\nbundle_id = ${quote(packageId)}\ndeployment_target = "12.0"\n`,
        'harmonyos/harmonyos_target.toml': `[target]\nplatform = "harmonyos"\nbundle_name = ${quote(nameLabel)}\ndevice_types = ["phone", "tablet"]\n`,
        'others/others_target.toml': `[target]\nplatform = "others"\nprofile = "custom"\ncustom_entry = "others/custom_target.lumex"\n`,
        'embedded/embedded_target.toml': `[target]\nplatform = "embedded"\nprofile = "generic-mcu"\narena_bytes = 65536\n`,
        'web/web_target.toml': `[target]\nplatform = "web"\nformat = "wasm"\npwa = true\ncsp = "self"\n`,
        'android/AndroidManifest.lumex.xml': `<?xml version="1.0" encoding="utf-8"?>\n<manifest xmlns:android="http://schemas.android.com/apk/res/android" package="${xmlPackageId}">\n  <application android:label="${xmlName}" android:usesCleartextTraffic="false" />\n</manifest>\n`,
        'ios/Info.lumex.plist': `<?xml version="1.0" encoding="UTF-8"?>\n<plist version="1.0"><dict>\n                  <key>CFBundleDisplayName</key><string>${xmlName}</string>\n  <key>CFBundleIdentifier</key><string>${xmlPackageId}</string>\n  <key>UIRequiresFullScreen</key><false/>\n</dict></plist>\n`,
        'harmonyos/module.lumex.json': JSON.stringify({ module: { name: nameLabel, type: 'entry', deviceTypes: ['phone', 'tablet'], abilities: [{ name: 'MainAbility', exported: true }] } }, null, 2) + '\n',
        'web/index.html': `<!doctype html>\n<html lang="en">\n<head><meta charset="utf-8"><meta name="viewport" content="width=device-width, initial-scale=1"><meta http-equiv="Content-Security-Policy" content="default-src 'self'; script-src 'self'; style-src 'self'"><title>${xmlName}</title></head>\n<body><main id="lumex-root" aria-label="${xmlName}"></main><script type="module" src="./assets/lumex.js"><\/script></body>\n</html>\n`,
        'web/manifest.json': JSON.stringify({ name: nameLabel, short_name: nameLabel, start_url: '/', display: 'standalone', background_color: '#020617', theme_color: '#6366f1' }, null, 2) + '\n'
    };
    if (Object.prototype.hasOwnProperty.call(platformFiles, key)) return edition2Indent(platformFiles[key]);

    const entryPlatforms = {
        'android/android_main.lumex': 'android',
        'ios/ios_main.lumex': 'ios',
        'windows/windows_main.lumex': 'windows',
        'linux/linux_main.lumex': 'linux',
        'macos/macos_main.lumex': 'macos',
        'harmonyos/harmonyos_main.lumex': 'harmonyos',
        'others/harmonyos_main.lumex': 'harmonyos',
        'others/custom_target.lumex': 'others',
        'embedded/embedded_main.lumex': 'embedded',
        'web/web_main.lumex': 'web'
    };
    if (entryPlatforms[key]) {
        const platform = entryPlatforms[key];
        const platformSetup = platform === 'ios' ? '    safe_area(true)\n' : '';
        const hostSetup = ['windows', 'linux', 'macos'].includes(platform)
            ? `    window_set_title("${nameLabel}")\n    window_set_size(1280, 800)\n`
            : '';
        return edition2Indent(`module ${packageId}.${platform}\n\nimport lumex.std.*\nimport lib.main.*\n\nfn main() -> Void {\n    platform_init("${platform}")\n${platformSetup}${hostSetup}    lib_main()\n}\n`);
    }
    if (key === 'embedded/board_pins.lumex') {
        return edition2Indent(`module ${packageId}.embedded.board_pins\n\nimport lumex.std.*\n\nfn configure_board() -> Void {\n    gpio_mode(4, "input")\n    gpio_mode(5, "output")\n    i2c_open(0, 400000)\n    spi_open(0, 8000000, 0)\n}\n`);
    }
    return null;
}

function fullStackFileCode(p, key) {
    const generated = fullStackProjectFileCode(p, key === 'main' ? 'main.lumex' : key);
    if (typeof generated === 'string') return generated;
    const name = p.name || 'my_fullstack_app';
    const map = {
        'lumex.toml': `[project]\nname = "${name}"\nversion = "0.1.0"\nlanguage = "lumex"\nextension = ".lumex"\nbundle_extension = ".lumexb"\nsdk_engine = "rust-aot"\n\n[compiler]\noptimize = "max-speed"\nmin_size_tree_shake = true\ngc_mode = "none"\nstrict_modular_max_lines = 250\n\n[ui]\ndefault_fps_cap = 240\nframe_budget_us = 4166\nadaptive_breakpoints_dp = [480, 768, 1200]\n\n[targets]\nenabled = ["android", "ios", "linux", "windows", "macos", "web", "iot", "others"]\nothers_profiles = ["harmonyos", "custom_kiosk"]\n`,
        'README.md': `# ${name}\n\nFull-stack Lumex multi-platform scaffold.\n\n## Quickstart\n\n\`\`\`bash\nlumex init ${name} --template fullstack-multiplatform --with-others harmonyos\ncd ${name}\nlumex check --strict-modular\nlumex sim --profile android_6_7 --fps 240 --hot-reload --profiler\nlumex sim --profile others --custom-target harmonyos --fps 240 --hot-reload\nlumex build --target android --min-size --out build/android/app.apk\n\`\`\`\n`,
        '.env.example': `DB_URI=sqlite://./${name}.lumexdb\nJWT_SECRET=replace-with-a-long-random-secret\nAI_PROVIDER_KEY=replace-with-provider-key\n`,
        'shared/models/user_model.lumex': `class UserRecord {\n    id: Int\n    email: String\n    role: String\n    password_hash: String\n    created_at_sec: Int\n}\n`,
        'shared/models/order_model.lumex': `class OrderRecord {\n    id: Int\n    order_code: String\n    amount_cents: Int\n    status: String\n    updated_at_sec: Int\n}\n\nclass OrderItemRecord {\n    id: Int\n    order_id: Int\n    sku: String\n    qty: Int\n    unit_price_cents: Int\n}\n`,
        'shared/contracts/auth_contract.lumex': `class LoginRequest {\n    email: String\n    password: String\n}\n\nclass AuthTokenResponse {\n    token: String\n    refresh_token: String\n    expires_in_sec: Int\n}\n`,
        'shared/contracts/order_contract.lumex': `class CreateOrderRequest {\n    order_code: String\n    amount_cents: Int\n}\n\nclass OrderListResponse {\n    orders: List<OrderRecord>\n    next_cursor: String\n}\n`,
        'shared/validation/input_guards.lumex': `fn is_valid_email(value: String) : Bool {\n    return lx_is_email(value)\n}\n\nfn is_safe_path(value: String) : Bool {\n    return lx_path_is_safe(value) && lx_is_alnum(value)\n}\n\nfn is_safe_url(value: String) : Bool {\n    return lx_url_is_safe(value)\n}\n`,
        'shared/security/crypto_helpers.lumex': `fn hash_password(secret: String) : String {\n    const salt = lx_random_bytes(16)\n    return lx_sha256_hex(secret + salt)\n}\n\nfn sign_token(payload: String, secret: String) : String {\n    return lx_hmac_sha256_hex(payload, secret)\n}\n\nfn redact(value: String) : String {\n    return lx_secret_redact(value)\n}\n`,
        'server/main_server.lumex': `import { register_health_routes } from "routes/health_routes.lumex"\nimport { register_order_routes } from "routes/order_routes.lumex"\nimport { init_db_and_cache } from "config/db_pool.lumex"\n\nfn main() : Void {\n    const ctx = init_db_and_cache()\n    const router = lx_router_new()\n    register_health_routes(router, ctx)\n    register_order_routes(router, ctx)\n\n    const srv = lx_http_server("0.0.0.0", 8080)\n    lx_log_info("Lumex backend listening on :8080")\n    lx_http_listen(srv)\n}\n`,
        'server/config/db_pool.lumex': `fn init_db_and_cache() : lx_ctx {\n    const pool = lx_pool_cfg(max: 32, timeout_ms: 5000)\n    const db = lx_db_connect(lx_env("DB_URI"), pool)\n    const cache = lx_cache_new(ttl_sec: 60)\n    const jobs = lx_job_q_new()\n    return lx_ctx_new(db, cache, jobs)\n}\n`,
        'server/migrations/001_init_users.sql': `CREATE TABLE users (\n    id INTEGER PRIMARY KEY AUTOINCREMENT,\n    email TEXT NOT NULL UNIQUE,\n    role TEXT NOT NULL DEFAULT 'user',\n    password_hash TEXT NOT NULL,\n    created_at_sec INTEGER NOT NULL\n);\n\nCREATE TABLE roles (\n    id INTEGER PRIMARY KEY AUTOINCREMENT,\n    name TEXT NOT NULL UNIQUE\n);\n`,
        'server/migrations/002_init_orders.sql': `CREATE TABLE orders (\n    id INTEGER PRIMARY KEY AUTOINCREMENT,\n    order_code TEXT NOT NULL,\n    amount_cents INTEGER NOT NULL,\n    status TEXT NOT NULL,\n    updated_at_sec INTEGER NOT NULL\n);\n\nCREATE TABLE audit_logs (\n    id INTEGER PRIMARY KEY AUTOINCREMENT,\n    entity TEXT NOT NULL,\n    entity_id INTEGER NOT NULL,\n    action TEXT NOT NULL,\n    at_sec INTEGER NOT NULL\n);\n`,
        'server/middleware/auth_rbac_mw.lumex': `fn authorize(token: String, permission: String) : Bool {\n    const claims = lx_token_verify(token, lx_env("JWT_SECRET"))\n    return lx_role_has(claims.role, permission) && lx_perm_allow(claims, permission)\n}\n`,
        'server/middleware/rate_security_mw.lumex': `fn allow_request(ip: String) : Bool {\n    lx_cors_allow(["*"])\n    lx_security_headers()\n    return lx_rate_allow(ip, 120, 60) && lx_csrf_valid()\n}\n`,
        'server/repositories/user_repo.lumex': `import { UserRecord } from "../../shared/models/user_model.lumex"\n\nfn find_user_by_id(ctx: lx_ctx, id: Int) : UserRecord {\n    return lx_orm_find_by_id(ctx.db, UserRecord, id)\n}\n\nfn find_user_by_email(ctx: lx_ctx, email: String) : List<UserRecord> {\n    return lx_orm_query(ctx.db, UserRecord, "email", email)\n}\n`,
        'server/repositories/order_repo.lumex': `import { OrderRecord } from "../../shared/models/order_model.lumex"\n\nfn insert_order(ctx: lx_ctx, order: OrderRecord) : Int {\n    lx_db_tx(ctx.db)\n    const id = lx_orm_insert(ctx.db, order)\n    lx_tx_commit(ctx.db)\n    return id\n}\n`,
        'server/services/order_service.lumex': `import { insert_order } from "../repositories/order_repo.lumex"\n\nfn create_order(ctx: lx_ctx, order_code: String, amount_cents: Int) : Int {\n    const cache_key = "order:" + order_code\n    const cached = lx_cache_get(ctx.cache, cache_key)\n    if cached != "" { return lx_u64(cached) }\n    const id = insert_order(ctx, OrderRecord { order_code: order_code, amount_cents: amount_cents })\n    lx_cache_put(ctx.cache, cache_key, str(id))\n    lx_job_q_push(ctx.jobs, "index_order", str(id))\n    return id\n}\n`,
        'server/services/realtime_hub.lumex': `fn broadcast_order_event(topic: String, payload: String) : Void {\n    lx_ws_send(topic, payload)\n    lx_pubsub_publish("orders", payload)\n}\n`,
        'server/routes/health_routes.lumex': `fn register_health_routes(router: lx_router, ctx: lx_ctx) : Void {\n    lx_route_get(router, "/health", () => {\n        const db_ok = lx_db_ping(ctx.db)\n        return lx_health_ok(db_ok)\n    })\n}\n`,
        'server/routes/auth_routes.lumex': `fn register_auth_routes(router: lx_router, ctx: lx_ctx) : Void {\n    lx_route_post(router, "/api/v1/auth/login", (req) => {\n        return lx_auth_login(ctx, req)\n    })\n    lx_route_post(router, "/api/v1/auth/refresh", (req) => {\n        return lx_auth_refresh(ctx, req)\n    })\n}\n`,
        'server/routes/order_routes.lumex': `fn register_order_routes(router: lx_router, ctx: lx_ctx) : Void {\n    lx_route_get(router, "/api/v1/orders", (req) => lx_orders_list(ctx, req))\n    lx_route_post(router, "/api/v1/orders", (req) => lx_orders_create(ctx, req))\n    lx_route_put(router, "/api/v1/orders", (req) => lx_orders_update(ctx, req))\n    lx_route_delete(router, "/api/v1/orders", (req) => lx_orders_delete(ctx, req))\n}\n`,
        'ai_engine/models/tiny_classifier.bin': `[quantized int8 local inference weights · placeholder]`,
        'ai_engine/pipelines/embedding_search.lumex': `fn embed_and_search(text: String) : List<Float> {\n    const tokens = lx_tokenize(text)\n    const embedding = lx_ai_embed(tokens)\n    lx_vec_index_add("docs", embedding, text)\n    return lx_vec_index_search("docs", embedding, 8)\n}\n`,
        'ai_engine/pipelines/rag_retriever.lumex': `fn build_rag_context(query: String) : String {\n    const hits = lx_vec_index_search("docs", lx_ai_embed(lx_tokenize(query)), 4)\n    return lx_context_assemble(hits, 2048)\n}\n`,
        'ai_engine/pipelines/intent_classifier.lumex': `fn classify_intent(text: String) : String {\n    const model = lx_model_load("ai_engine/models/tiny_classifier.bin")\n    const tensor = lx_tensor_from_list(lx_tokenize(text))\n    const logits = lx_model_infer(model, tensor)\n    return lx_argmax(lx_softmax(logits))\n}\n`,
        'client/state/auth_store.lumex': `store AuthStore {\n    var token: String = ""\n    var role: String = "guest"\n\n    fn set_session(value: String, next_role: String) : Void {\n        token = value\n        role = next_role\n        lx_mark_dirty("auth")\n    }\n}\n`,
        'client/state/order_store.lumex': `store OrderStore {\n    var orders: List<OrderRecord> = []\n    var signal: lx_signal = lx_signal_new()\n\n    fn add(order: OrderRecord) : Void {\n        lx_list_push(orders, order)\n        lx_signal_emit(signal, "orders")\n        lx_mark_dirty("orders")\n    }\n}\n`,
        'client/state/offline_sync_store.lumex': `store OfflineSyncStore {\n    var queue: List<String> = []\n\n    fn enqueue(mutation: String) : Void {\n        lx_sync_queue_push(queue, mutation)\n    }\n\n    fn flush() : Void {\n        lx_sync_queue_run_now(queue, "lww")\n    }\n}\n`,
        'client/theme/design_tokens.lumex': `fn apply_design_tokens() : Void {\n    Columnor_hex("primary", "#6366f1")\n    lx_font_load("body", "Inter")\n    lx_spacing_scale(4.0)\n    lx_radius_scale(8.0)\n}\n`,
        'client/components/app_header.lumex': `class AppHeader(title: String) {\n    Row(gap: 12.0) {\n        Text(title, size: 18.0)\n        Badge("LIVE")\n        StatusIndicator(AuthStore.role)\n    }\n}\n`,
        'client/components/order_form_card.lumex': `class OrderFormCard() {\n    Column(gap: 10.0) {\n        TextField("Order code", validators: [lx_is_alnum])\n        TextField("Amount", validators: [lx_is_number])\n        Dropdown("Status", ["new", "paid", "shipped"])\n        Button("Submit", on_tap: () => OrderStore.add(lx_new_order()))\n    }\n}\n`,
        'client/components/order_recycled_list.lumex': `class OrderRecycledList(items: List<OrderRecord>) {\n    ListView(items, recycle: true, fps_cap: 240) { order =>\n        Row { Text(order.order_code) Text(str(order.amount_cents)) }\n    }\n}\n`,
        'client/screens/login_screen.lumex': `screen LoginScreen(fps_cap: 240) {\n    Scaffold(fps_cap: 240) {\n        Column(gap: 12.0) {\n            Text("Sign in to ${name}", size: 24.0)\n            TextField("Email", validators: [lx_is_email])\n            TextField("Password", secure: true)\n            Button("Login", on_tap: () => lx_auth_submit())\n        }\n    }\n}\n`,
        'client/screens/dashboard_screen.lumex': `screen DashboardScreen(fps_cap: 240) {\n    Scaffold(fps_cap: 240) {\n        SplitRow(left: 280.0) {\n            Column(gap: 8.0) { AppHeader("Orders") OrderFormCard() }\n            GridView(cols: 2, gap: 12.0) { OrderRecycledList(OrderStore.orders) }\n        }\n    }\n}\n`,
        'client/screens/ai_assistant_screen.lumex': `screen AIAssistantScreen(fps_cap: 240) {\n    Scaffold(fps_cap: 240) {\n        Column(gap: 10.0) {\n            TextField("Ask about your orders")\n            Button("Search", on_tap: () => build_rag_context(lx_last_input()))\n            Text(lx_last_rag_context())\n        }\n    }\n}\n`,
        'client/entries/android_main.lumex': `import { DashboardScreen } from "../screens/dashboard_screen.lumex"\n\nfn main() : Void {\n    lx_platform_init("android")\n    lx_mount_screen(DashboardScreen)\n}\n`,
        'client/entries/ios_main.lumex': `import { DashboardScreen } from "../screens/dashboard_screen.lumex"\n\nfn main() : Void {\n    lx_platform_init("ios")\n    lx_safe_area(true)\n    lx_mount_screen(DashboardScreen)\n}\n`,
        'client/entries/linux_main.lumex': `import { DashboardScreen } from "../screens/dashboard_screen.lumex"\n\nfn main() : Void {\n    lx_platform_init("linux")\n    lx_window_new("${name}", 1280, 800)\n    lx_mount_screen(DashboardScreen)\n}\n`,
        'client/entries/windows_main.lumex': `import { DashboardScreen } from "../screens/dashboard_screen.lumex"\n\nfn main() : Void {\n    lx_platform_init("windows")\n    lx_window_new("${name}", 1280, 800)\n    lx_mount_screen(DashboardScreen)\n}\n`,
        'client/entries/macos_main.lumex': `import { DashboardScreen } from "../screens/dashboard_screen.lumex"\n\nfn main() : Void {\n    lx_platform_init("macos")\n    lx_window_new("${name}", 1280, 800)\n    lx_mount_screen(DashboardScreen)\n}\n`,
        'client/entries/web_main.lumex': `import { DashboardScreen } from "../screens/dashboard_screen.lumex"\n\nfn main() : Void {\n    lx_platform_init("web")\n    lx_canvas_responsive(true)\n    lx_mount_screen(DashboardScreen)\n}\n`,
        'embedded/iot_main.lumex': `fn main() : Void {\n    const arena = lx_arena_new(4096)\n    while true {\n        lx_arena_reset(arena)\n        const temp = lx_adc_read(0)\n        lx_mqtt_publish("sensors/temp", str(temp))\n        lx_wdt_feed()\n    }\n}\n`,
        'embedded/drivers/sensor_mqtt_bridge.lumex': `fn read_and_publish() : Void {\n    const gpio = lx_gpio_read(4)\n    const i2c = lx_i2c_read(0x48, 1)\n    lx_mqtt_publish("sensors/bridge", str(gpio) + ":" + str(i2c))\n}\n`,
        'others/harmonyos_main.lumex': `import { DashboardScreen } from "../client/screens/dashboard_screen.lumex"\n\nfn main() : Void {\n    lx_platform_init("others:harmonyos")\n    lx_mount_screen(DashboardScreen)\n}\n`,
        'others/custom_target.lumex': `import { DashboardScreen } from "../client/screens/dashboard_screen.lumex"\n\nfn main() : Void {\n    lx_platform_init("others:custom")\n    lx_mount_screen(DashboardScreen)\n}\n`,
        'locales/bn.json': `{\n  "app.title": "${name}",\n  "auth.login": "লগ ইন",\n  "orders.title": "অর্ডার"\n}\n`,
        'locales/en.json': `{\n  "app.title": "${name}",\n  "auth.login": "Sign in",\n  "orders.title": "Orders"\n}\n`,
        'locales/es.json': `{\n  "app.title": "${name}",\n  "auth.login": "Iniciar sesión",\n  "orders.title": "Pedidos"\n}\n`,
        'locales/ar.json': `{\n  "app.title": "${name}",\n  "auth.login": "تسجيل الدخول",\n  "orders.title": "الطلبات",\n  "direction": "rtl"\n}\n`,
        'locales/hi.json': `{\n  "app.title": "${name}",\n  "auth.login": "साइन इन करें",\n  "orders.title": "ऑर्डर"\n}\n`,
        'locales/zh.json': `{\n  "app.title": "${name}",\n  "auth.login": "登录",\n  "orders.title": "订单"\n}\n`,
        'locales/ja.json': `{\n  "app.title": "${name}",\n  "auth.login": "ログイン",\n  "orders.title": "注文"\n}\n`,
        'tests/shared_validation_test.lumex': `lx_test_case email_guard() {\n    lx_expect_eq(is_valid_email("dev@lumex.lang"), true)\n    lx_expect_eq(is_safe_path("../etc/passwd"), false)\n}\n`,
        'tests/server_order_api_test.lumex': `lx_test_case order_api_flow() {\n    lx_expect_eq(lx_route_exists("/api/v1/orders"), true)\n    lx_expect_eq(lx_db_tx_supported(), true)\n}\n`,
        'tests/ui_240hz_bench.lumex': `lx_bench_run frame_budget() {\n    lx_expect_lt(lx_frame_time_us(), 4166)\n}\n`
    };
    if (key === 'main') return edition2Indent(map['server/main_server.lumex'] || '');
    return Object.prototype.hasOwnProperty.call(map, key) ? edition2Indent(map[key]) : null;
}

function fullStackSpec(p) {
    const folders = [
        ['assets/images', 'fa-image', 'text-cyan-400'],
        ['assets/fonts', 'fa-font', 'text-cyan-400'],
        ['android/res', 'fa-folder', 'text-emerald-400'],
        ['ios/Assets.lxassets', 'fa-images', 'text-slate-400'],
        ['windows/resources', 'fa-folder', 'text-sky-400'],
        ['linux/packaging', 'fa-box', 'text-amber-400'],
        ['macos/Resources', 'fa-folder', 'text-slate-300'],
        ['harmonyos/resources', 'fa-folder', 'text-fuchsia-400'],
        ['others/resources', 'fa-folder', 'text-slate-400'],
        ['embedded/drivers', 'fa-microchip', 'text-emerald-400'],
        ['web/assets', 'fa-folder', 'text-cyan-400']
    ];
    const paths = [
        ['lumex.toml', 'fa-sliders', 'text-slate-400'],
        ['lumex.lock', 'fa-lock', 'text-slate-400'],
        ['README.md', 'fa-file-lines', 'text-emerald-400'],
        ['.gitignore', 'fa-ban', 'text-slate-400'],
        ['.env.example', 'fa-key', 'text-amber-400'],
        ['lib/main.lumex', 'fa-file-code', 'text-indigo-400'],
        ['lib/shared/models/user_model.lumex', 'fa-database', 'text-emerald-400'],
        ['lib/shared/models/order_model.lumex', 'fa-database', 'text-emerald-400'],
        ['lib/shared/contracts/auth_contract.lumex', 'fa-file-contract', 'text-sky-400'],
        ['lib/shared/contracts/order_contract.lumex', 'fa-file-contract', 'text-sky-400'],
        ['lib/shared/validation/input_guards.lumex', 'fa-shield-check', 'text-rose-400'],
        ['lib/shared/security/crypto_helpers.lumex', 'fa-key', 'text-rose-400'],
        ['lib/frontend/frontend_app.lumex', 'fa-window-maximize', 'text-indigo-400'],
        ['lib/frontend/theme/app_colors.lumex', 'fa-palette', 'text-fuchsia-400'],
        ['lib/frontend/theme/app_typography.lumex', 'fa-font', 'text-fuchsia-400'],
        ['lib/frontend/theme/platform_theme.lumex', 'fa-palette', 'text-fuchsia-400'],
        ['lib/frontend/state/auth_store.lumex', 'fa-user-lock', 'text-violet-400'],
        ['lib/frontend/state/order_store.lumex', 'fa-box', 'text-violet-400'],
        ['lib/frontend/state/offline_sync_store.lumex', 'fa-rotate', 'text-violet-400'],
        ['lib/frontend/services/api_client.lumex', 'fa-cloud-arrow-up', 'text-cyan-400'],
        ['lib/frontend/services/local_ai_client.lumex', 'fa-brain', 'text-amber-400'],
        ['lib/frontend/widgets/adaptive_scaffold.lumex', 'fa-table-columns', 'text-violet-400'],
        ['lib/frontend/widgets/primary_button.lumex', 'fa-hand-pointer', 'text-violet-400'],
        ['lib/frontend/widgets/order_list_tile.lumex', 'fa-list', 'text-violet-400'],
        ['lib/frontend/screens/splash_screen.lumex', 'fa-window-maximize', 'text-indigo-400'],
        ['lib/frontend/screens/home_screen.lumex', 'fa-window-maximize', 'text-indigo-400'],
        ['lib/frontend/screens/order_detail_screen.lumex', 'fa-window-maximize', 'text-indigo-400'],
        ['lib/backend/server_main.lumex', 'fa-server', 'text-indigo-400'],
        ['lib/backend/config/db_pool.lumex', 'fa-gears', 'text-emerald-400'],
        ['lib/backend/migrations/001_init_users.sql', 'fa-database', 'text-sky-400'],
        ['lib/backend/migrations/002_init_orders.sql', 'fa-database', 'text-sky-400'],
        ['lib/backend/middleware/auth_rbac_mw.lumex', 'fa-lock', 'text-rose-400'],
        ['lib/backend/middleware/rate_security_mw.lumex', 'fa-lock', 'text-rose-400'],
        ['lib/backend/repositories/user_repo.lumex', 'fa-layer-group', 'text-emerald-400'],
        ['lib/backend/repositories/order_repo.lumex', 'fa-layer-group', 'text-emerald-400'],
        ['lib/backend/services/order_service.lumex', 'fa-boxes-stacked', 'text-violet-400'],
        ['lib/backend/services/realtime_hub.lumex', 'fa-broadcast-tower', 'text-fuchsia-400'],
        ['lib/backend/services/rag_ai_service.lumex', 'fa-brain', 'text-amber-400'],
        ['lib/backend/routes/health_routes.lumex', 'fa-route', 'text-indigo-400'],
        ['lib/backend/routes/auth_routes.lumex', 'fa-route', 'text-indigo-400'],
        ['lib/backend/routes/order_routes.lumex', 'fa-route', 'text-indigo-400'],
        ['android/android_target.toml', 'fa-sliders', 'text-emerald-400'],
        ['android/android_main.lumex', 'fa-mobile-screen', 'text-emerald-400'],
        ['android/AndroidManifest.lumex.xml', 'fa-file-code', 'text-emerald-400'],
        ['ios/ios_target.toml', 'fa-sliders', 'text-slate-400'],
        ['ios/ios_main.lumex', 'fa-mobile-screen', 'text-slate-400'],
        ['ios/Info.lumex.plist', 'fa-file-code', 'text-slate-400'],
        ['windows/windows_target.toml', 'fa-sliders', 'text-sky-400'],
        ['windows/windows_main.lumex', 'fa-windows', 'text-sky-400'],
        ['linux/linux_target.toml', 'fa-sliders', 'text-amber-400'],
        ['linux/linux_main.lumex', 'fa-linux', 'text-amber-400'],
        ['macos/macos_target.toml', 'fa-sliders', 'text-slate-300'],
        ['macos/macos_main.lumex', 'fa-apple', 'text-slate-300'],
        ['harmonyos/harmonyos_target.toml', 'fa-sliders', 'text-fuchsia-400'],
        ['harmonyos/harmonyos_main.lumex', 'fa-desktop', 'text-fuchsia-400'],
        ['harmonyos/module.lumex.json', 'fa-file-code', 'text-fuchsia-400'],
        ['others/others_target.toml', 'fa-sliders', 'text-slate-400'],
        ['others/harmonyos_main.lumex', 'fa-desktop', 'text-fuchsia-400'],
        ['others/custom_target.lumex', 'fa-desktop', 'text-slate-400'],
        ['embedded/embedded_target.toml', 'fa-sliders', 'text-emerald-400'],
        ['embedded/embedded_main.lumex', 'fa-microchip', 'text-emerald-400'],
        ['embedded/board_pins.lumex', 'fa-microchip', 'text-emerald-400'],
        ['web/web_target.toml', 'fa-sliders', 'text-cyan-400'],
        ['web/web_main.lumex', 'fa-globe', 'text-cyan-400'],
        ['web/index.html', 'fa-file-code', 'text-cyan-400'],
        ['web/manifest.json', 'fa-file-code', 'text-cyan-400'],
        ['assets/locales/en.json', 'fa-language', 'text-sky-400'],
        ['assets/locales/bn.json', 'fa-language', 'text-sky-400'],
        ['assets/locales/es.json', 'fa-language', 'text-sky-400'],
        ['assets/locales/ar.json', 'fa-language', 'text-sky-400'],
        ['assets/locales/hi.json', 'fa-language', 'text-sky-400'],
        ['assets/locales/zh.json', 'fa-language', 'text-sky-400'],
        ['assets/locales/ja.json', 'fa-language', 'text-sky-400'],
        ['test/shared_validation_test.lumex', 'fa-check', 'text-sky-400'],
        ['test/frontend_render_test.lumex', 'fa-check', 'text-sky-400'],
        ['test/backend_api_test.lumex', 'fa-check', 'text-sky-400'],
        ['test/frame_budget_bench.lumex', 'fa-stopwatch', 'text-amber-400']
    ];
    return [
        ...folders.map(([path, icon, accent]) => ({
            key: `folder:${path}`, type: 'folder', path, name: treePathName(path), icon, accent
        })),
        ...paths.map(([path, icon, accent]) => ({
            key: path === 'lib/main.lumex' ? 'main' : `file:${path}`,
            type: 'file',
            path,
            icon,
            accent,
            code: fullStackFileCode(p, path)
        }))
    ];
}

function projectFileCode(p, key) {
    const type = p.appType || p.template || 'fullstack';
    if (type === 'fullstack') {
        const scaffold = fullStackFileCode(p, key);
        if (scaffold) return scaffold;
    }
    if (key === 'manifest') return `[project]\nname = "${p.name}"\npackage = "${p.package || 'com.lumex.app'}"\ntype = "${type}"\ntarget = "${p.target || 'universal'}"\nsdk = "${p.sdk || '1.0.0'}"\nauthor = "${p.author || 'Lumex Developer'}"\ndescription = "${p.description || 'A native Lumex application.'}"\nplatforms = [${(p.platforms || []).map(x => `"${x}"`).join(', ')}]\ndatabase = "${p.databaseName || 'app_data'}"\ndatabase_engine = "${p.databaseEngine || 'none'}"\nauto_save = true\nhot_reload = true\n`;
    if (key === 'cli') return appTypeCode('cli');
    if (key === 'game') return appTypeCode('game');
    if (key === 'fullui') return codeSnippets.fullui;
    if (key === 'backend') return codeSnippets.backend;
    if (key === 'ai') return codeSnippets.ai;
    if (key === 'crypto') return codeSnippets.crypto;
    if (key === 'tests') return testsSnippet();
    return appTypeCode(type);
}

function treePathDir(path) {
    const i = String(path || '').lastIndexOf('/');
    return i < 0 ? '' : String(path).slice(0, i);
}

function treePathName(path) {
    const parts = String(path || '').split('/');
    return parts[parts.length - 1] || 'untitled';
}

const lumexNameRule = () => 'use camelCase, lowercase snake_case, or a lowercase single word';

function isValidLumexPathSegment(name) {
    const value = String(name || '');
    if (!/^[A-Za-z][A-Za-z0-9_]*$/.test(value)) return false;
    if (/^[a-z][a-z0-9]*$/.test(value)) return true;
    if (/^[a-z][a-z0-9]*[A-Z][A-Za-z0-9]*$/.test(value)) return true;
    if (value.includes('__') || value.endsWith('_')) return false;
    return value.split('_').every(part => /^[a-z][a-z0-9]*$/.test(part));
}

function validateLumexFileName(name) {
    const base = String(name || '').trim().replace(/\\/g, '/').split('/').filter(Boolean).pop() || '';
    const dot = base.lastIndexOf('.');
    const stem = dot > 0 ? base.slice(0, dot) : base;
    const extension = dot > 0 ? base.slice(dot + 1) : '';
    if (!isValidLumexPathSegment(stem)) return `Invalid name '${base}'; ${lumexNameRule()}`;
    if (extension && !/^[a-z0-9]+$/.test(extension)) return `Invalid extension '${extension}'; use lowercase letters and digits`;
    return null;
}

function validateLumexFolderName(name) {
    const value = String(name || '').trim().replace(/\\/g, '/').split('/').filter(Boolean).pop() || '';
    if (value.includes('.')) return `Invalid folder name '${value}'; ${lumexNameRule()}`;
    if (!isValidLumexPathSegment(value)) return `Invalid folder name '${value}'; ${lumexNameRule()}`;
    return null;
}

function validateLumexProjectPath(path, kind) {
    const segments = String(path || '').replace(/\\/g, '/').split('/').filter(Boolean);
    if (!segments.length) return null;
    for (let i = 0; i < segments.length; i += 1) {
        const isLast = i === segments.length - 1;
        const issue = isLast && kind === 'file'
            ? validateLumexFileName(segments[i])
            : validateLumexFolderName(segments[i]);
        if (issue) return issue;
    }
    return null;
}

function suggestLumexPathSegment(name) {
    const value = String(name || '').trim().replace(/\\/g, '/').split('/').filter(Boolean).pop() || '';
    const stem = value.includes('.') ? value.slice(0, value.lastIndexOf('.')) : value;
    const cleaned = stem
        .replace(/([a-z0-9])([A-Z])/g, '$1_$2')
        .replace(/[^A-Za-z0-9_]+/g, '_')
        .replace(/^_+|_+$/g, '')
        .toLowerCase();
    return cleaned || 'untitled';
}

function sortProjectNodes(nodes) {
    nodes.sort((a, b) => {
        if (a.type !== b.type) return a.type === 'folder' ? -1 : 1;
        return String(a.path || '').localeCompare(String(b.path || ''));
    });
}

function ensureProjectNodes(p) {
    if (!Array.isArray(p.files) || !p.files.length) p.files = projectFiles(p);
    const paths = new Set();
    p.files.forEach(node => {
        node.type = node.type || 'file';
        node.path = node.path || node.label || 'untitled.lumex';
        node.name = node.name || treePathName(node.path);
        node.key = node.key || (node.type === 'folder' ? `folder:${node.path}` : `file:${node.path}`);
        paths.add(node.path);
        if (node.type === 'file' && typeof node.code !== 'string') node.code = projectFileCode(p, node.key) || appTypeCode('empty');
    });
    const additions = [];
    p.files.filter(node => node.type === 'file').forEach(node => {
        let prefix = '';
        treePathDir(node.path).split('/').filter(Boolean).forEach(part => {
            prefix = prefix ? `${prefix}/${part}` : part;
            if (!paths.has(prefix) && !additions.some(a => a.path === prefix)) {
                paths.add(prefix);
                additions.push({ key: `folder:${prefix}`, type: 'folder', path: prefix, name: part, icon: 'fa-folder', accent: 'text-indigo-400' });
            }
        });
    });
    p.files.push(...additions);
    if (!Array.isArray(p.expandedFolders)) p.expandedFolders = p.files.filter(node => node.type === 'folder').map(node => node.path);
    sortProjectNodes(p.files);
    return p.files;
}

function projectFiles(p) {
    const type = p.appType || p.template || 'fullstack';
    const features = p.features || {};
    const files = [];
    const seen = new Set();
    const createdAt = p.createdAt || new Date().toISOString();
    const addFolder = (path, icon, accent) => {
        if (seen.has(`folder:${path}`)) return;
        seen.add(`folder:${path}`);
        files.push({ key: `folder:${path}`, type: 'folder', path, name: treePathName(path), icon: icon || 'fa-folder', accent: accent || 'text-indigo-400' });
    };
    const add = (key, path, icon, accent, code) => {
        if (seen.has(key)) return;
        seen.add(key);
        files.push({ key, type: 'file', path, label: path, name: treePathName(path), icon, accent, code: typeof code === 'string' ? code : projectFileCode(p, key), status: 'created', createdAt });
    };
    if (type === 'fullstack') {
        fullStackSpec(p).forEach(node => {
            if (node.type === 'folder') addFolder(node.path, node.icon, node.accent);
            else add(node.key, node.path, node.icon, node.accent, node.code);
        });
        sortProjectNodes(files);
        return files;
    }
    addFolder('src', 'fa-folder-open', 'text-indigo-400');
    addFolder('config', 'fa-folder', 'text-slate-400');
    if (features.tests) addFolder('tests', 'fa-folder', 'text-sky-400');
    add('main', type === 'cli' ? 'src/cli.lumex' : 'src/main.lumex', 'fa-file-code', 'text-indigo-400');
    if (type === 'game') add('game', 'src/game_loop.lumex', 'fa-gamepad', 'text-fuchsia-400');
    if (features.ui || ['frontend', 'fullstack', 'game'].includes(type)) add('fullui', 'src/all_ui_components.lumex', 'fa-layer-group', 'text-violet-400');
    if ((features.db && p.databaseEngine !== 'none') || ['backend', 'fullstack'].includes(type)) add('backend', 'src/backend_orm.lumex', 'fa-database', 'text-emerald-400');
    if (features.ai) add('ai', 'src/ai_rag_tensor.lumex', 'fa-brain', 'text-amber-400');
    if (features.security) add('crypto', 'src/security_crypto.lumex', 'fa-shield-halved', 'text-rose-400');
    if (features.tests) add('tests', 'tests/smoke_test.lumex', 'fa-check', 'text-sky-400');
    add('manifest', 'config/lumex.toml', 'fa-sliders', 'text-slate-400');
    sortProjectNodes(files);
    return files;
}

function renderProjectFiles(p) {
    const pane = document.getElementById('paneFiles');
    if (!pane) return;
    const nodes = ensureProjectNodes(p);
    const expanded = new Set(Array.isArray(p.expandedFolders) ? p.expandedFolders : []);
    const active = document.getElementById('activeFileName').innerText;
    const childrenOf = parent => nodes.filter(node => treePathDir(node.path) === parent);
    const renderNode = (node, depth) => {
        const pad = 6 + depth * 12;
        if (node.type === 'folder') {
            const children = childrenOf(node.path);
            const isOpen = expanded.has(node.path);
                                return `<div><div role="treeitem" data-tree-key="${node.key}" aria-expanded="${isOpen}" title="${escapeHtml(node.path || node.name)}" style="padding-left:${pad}px" onclick="toggleTreeNode('${node.key}')" oncontextmenu="showTreeContextMenu(event,'${node.key}')" class="tree-row tree-folder-row pr-2 rounded-md text-slate-300 cursor-pointer">
<i class="fa-solid fa-chevron-${children.length && isOpen ? 'down' : 'right'} tree-chevron text-[8px] text-slate-500"></i><i class="fa-solid fa-folder${isOpen ? '-open' : ''} ${node.accent}"></i><span class="ml-1 truncate text-[11px]">${escapeHtml(node.name)}</span><span class="tree-count ml-auto">${children.length}</span></div>${isOpen ? `<div class="tree-children" role="group">${children.map(child => renderNode(child, depth + 1)).join('')}</div>` : ''}</div>`;
        }
        const isActive = active.includes(node.path);
        const bytes = typeof node.code === 'string' ? `${node.code.length} B` : '—';
        const fileKind = node.name.includes('.') ? node.name.split('.').pop().toUpperCase() : 'FILE';
                        return `<div role="treeitem" data-tree-key="${node.key}" aria-selected="${isActive}" title="${escapeHtml(node.path)}" style="padding-left:${pad + 12}px" onclick="openProjectFile('${node.key}')" oncontextmenu="showTreeContextMenu(event,'${node.key}')" class="tree-row pr-2 rounded-md text-slate-300 cursor-pointer ${isActive ? 'active' : ''}">
<i class="fa-solid ${node.icon} ${node.accent}"></i><span class="ml-1 truncate text-[11px]">${escapeHtml(node.name)}</span><span class="tree-file-kind ml-auto">${escapeHtml(fileKind)}</span></div>`;
    };
    const tree = childrenOf('').map(node => renderNode(node, 0)).join('');
    const engine = p.databaseEngine && p.databaseEngine !== 'none' ? (DB_ENGINE_LABELS[p.databaseEngine] || p.databaseEngine) : 'no database';
    const platformCount = Array.isArray(p.platforms) ? p.platforms.length : 0;
    const fileCount = nodes.filter(node => node.type === 'file').length;
    pane.innerHTML = `<div class="tree-project-heading">
            <i class="fa-solid fa-cube tree-project-icon"></i>
            <div class="min-w-0 flex-1">
                <div class="tree-project-name truncate">${escapeHtml(p.name)}</div>
                <div class="tree-project-meta truncate">${escapeHtml(p.package || '')}</div>
            </div>
            <span class="tree-count">${fileCount}</span>
        </div>
        <div class="tree-root-row"><span>Files</span><span class="tree-root-actions"><button title="Open local folder" onclick="openLocalProject()"><i class="fa-solid fa-folder-open"></i></button><button title="Reconnect local folder" onclick="reconnectLocalFolder()"><i class="fa-solid fa-plug-circle-check"></i></button><button title="Delete project from workspace" onclick="deleteCurrentProject()"><i class="fa-solid fa-trash"></i></button><button title="Collapse all folders" onclick="setAllTreeNodesExpanded(false)"><i class="fa-solid fa-chevron-up"></i></button><button title="Expand all folders" onclick="setAllTreeNodesExpanded(true)"><i class="fa-solid fa-chevron-down"></i></button><span class="w-px h-3 bg-slate-700"></span><button title="New file" onclick="treeCreateAtRoot('file')">
<i class="fa-solid fa-file-plus"></i></button><button title="New folder" onclick="treeCreateAtRoot('folder')"><i class="fa-solid fa-folder-plus"></i></button></span></div>
        <div class="px-2 pb-2 text-[9px] text-slate-500">${escapeHtml(p.appType || p.template || 'app')} · ${escapeHtml(p.target || '')} · ${platformCount} platforms · ${escapeHtml(engine)}</div>
        <div role="tree" oncontextmenu="showTreeContextMenu(event,'__tree_root__')" class="min-h-16">${tree}</div>`;
}

function openProjectFile(key) {
    if (!currentProject) return loadSnippet(key);
    const type = currentProject.appType || currentProject.template || 'fullstack';
    const file = ensureProjectNodes(currentProject).find(node => node.key === key && node.type === 'file');
    if (!file) return;
    const fallback = key === 'tests' ? testsSnippet()
        : (key === 'main' ? appTypeCode(type)
        : (key === 'cli' ? appTypeCode('cli')
        : (key === 'game' ? appTypeCode('game') : (codeSnippets[key] || ''))));
    document.getElementById('codeEditor').value = typeof file.code === 'string' ? file.code : fallback;
    window.lumexResetEditorHistory?.();
    activeFileKey = file.key;
    document.getElementById('activeFileName').innerText = `${currentProject.name}/${file.path}`;
    renderProjectFiles(currentProject);
    logToConsole(`[Project] Opened ${file.path} in ${currentProject.name}.`);
}

function toggleTreeNode(key) {
    if (!currentProject) return;
    const node = ensureProjectNodes(currentProject).find(n => n.key === key && n.type === 'folder');
    if (!node) return;
    if (!Array.isArray(currentProject.expandedFolders)) currentProject.expandedFolders = [];
    const index = currentProject.expandedFolders.indexOf(node.path);
    if (index >= 0) currentProject.expandedFolders.splice(index, 1);
    else currentProject.expandedFolders.push(node.path);
    renderProjectFiles(currentProject);
    persistWorkspace();
}

function hideTreeContextMenu() {
    const menu = document.getElementById('treeContextMenu');
    if (menu) menu.classList.remove('open');
}

function updateTreeContextMenu(node) {
    const menu = document.getElementById('treeContextMenu');
    if (!menu) return;
    menu.querySelectorAll('[data-tree-action]').forEach(button => { button.hidden = false; });
    const root = !node || node.key === '__tree_root__';
    const file = Boolean(node && node.type === 'file');
    const hide = action => {
        const button = menu.querySelector(`[data-tree-action="${action}"]`);
        if (button) button.hidden = true;
    };
    if (root) {
        ['open', 'reveal', 'copyAbsolutePath', 'copyRelativePath', 'copy', 'paste', 'duplicate', 'rename', 'move', 'delete'].forEach(hide);
    } else if (file) {
        ['newFile', 'newFolder'].forEach(hide);
    }
    if (!treeClipboard) hide('paste');
    const absoluteButton = menu.querySelector('[data-tree-action="copyAbsolutePath"]');
    if (absoluteButton) absoluteButton.disabled = !treeAbsolutePath(node);
}

function showTreeContextMenu(event, key) {
    event.preventDefault();
    event.stopPropagation();
    treeContextKey = key || '__tree_root__';
    const menu = document.getElementById('treeContextMenu');
    if (!menu) return;
    updateTreeContextMenu(findTreeNode(treeContextKey));
    menu.style.left = `${Math.min(event.clientX, window.innerWidth - 220)}px`;
    menu.style.top = `${Math.min(event.clientY, window.innerHeight - 440)}px`;
    menu.classList.add('open');
}

function findTreeNode(key) {
    if (key && String(key).startsWith('default:')) {
        const id = String(key).slice(8);
        const node = DEFAULT_TREE_NODES[id];
        return node ? { key, ...node } : null;
    }
    if (!currentProject) return null;
    if (key === '__tree_root__') return { key, type: 'folder', path: '', name: currentProject.name };
    return ensureProjectNodes(currentProject).find(node => node.key === key) || null;
}

function ensureDefaultProjectForTree() {
    if (currentProject) return;
    currentProject = {
        name: 'Lumex Sample',
        files: Object.entries(DEFAULT_TREE_NODES).filter(([, node]) => node.type === 'file').map(([id, node]) => ({
            key: `file:${node.path}`,
            type: 'file',
            path: node.path,
            label: node.path,
            name: node.name,
            icon: node.icon,
            accent: 'text-indigo-400',
            code: codeSnippets[id] || '',
            status: 'sample'
        })),
        expandedFolders: ['src']
    };
    if (String(treeContextKey).startsWith('default:')) {
        const mapped = DEFAULT_TREE_NODES[String(treeContextKey).slice(8)];
        if (mapped) treeContextKey = mapped.type === 'folder' ? `folder:${mapped.path}` : `file:${mapped.path}`;
    }
    renderProjectFiles(currentProject);
}

function treeUniquePath(path) {
    const nodes = ensureProjectNodes(currentProject);
    if (!nodes.some(node => node.path === path)) return path;
    const dir = treePathDir(path);
    const name = treePathName(path);
    const dot = name.lastIndexOf('.');
    const base = dot > 0 ? name.slice(0, dot) : name;
    const ext = dot > 0 ? name.slice(dot) : '';
    let index = 1;
    let candidate = '';
    do {
        candidate = `${dir ? dir + '/' : ''}${base}_${index}${ext}`;
        index += 1;
    } while (nodes.some(node => node.path === candidate));
    return candidate;
}

function syncActiveFilePath(oldPath, newPath) {
    const el = document.getElementById('activeFileName');
    if (el && el.innerText.includes(oldPath)) el.innerText = el.innerText.split(oldPath).join(newPath);
}

function syncExpandedPaths(oldPath, newPath) {
    if (!Array.isArray(currentProject.expandedFolders)) return;
    currentProject.expandedFolders = currentProject.expandedFolders.map(path => path === oldPath || path.startsWith(`${oldPath}/`) ? newPath + path.slice(oldPath.length) : path);
}

function treeCreateAtRoot(kind) {
    treeContextKey = '__tree_root__';
    treeContextAction(kind === 'folder' ? 'newFolder' : 'newFile');
}

async function treeCreateNode(kind) {
    const target = findTreeNode(treeContextKey);
    if (!target || !currentProject) return;
    const parent = target.type === 'folder' ? target.path : treePathDir(target.path);
    const raw = await idePrompt(kind === 'file' ? 'New file' : 'New folder', kind === 'file' ? 'New file name (camelCase.lumex, snake_case.lumex, or name.lumex)' : 'New folder name (camelCase, snake_case, or name)', kind === 'file' ? 'newFile.lumex' : 'newFolder', kind === 'file' ? 'component.lumex' : 'components');
    if (!raw) return;
    let name = String(raw).trim().replace(/\\/g, '/').split('/').filter(Boolean).pop() || '';
    if (!name) return;
    const issue = kind === 'file' ? validateLumexFileName(name) : validateLumexFolderName(name);
    if (issue) {
        const message = `${issue} Suggested: ${suggestLumexPathSegment(name)}`;
        setSaveStatus(message);
        logToConsole(`[Explorer] ${message}`);
        return;
    }
    if (kind === 'file' && !name.includes('.')) name += '.lumex';
    const path = treeUniquePath(parent ? `${parent}/${name}` : name);
    const node = kind === 'file'
        ? { key: `file:${path}`, type: 'file', path, label: path, name, icon: 'fa-file-code', accent: 'text-indigo-400', code: path.startsWith('tests/') ? testsSnippet() : appTypeCode('empty'), status: 'created', createdAt: timestamp() }
        : { key: `folder:${path}`, type: 'folder', path, name, icon: 'fa-folder', accent: 'text-indigo-400' };
    currentProject.files.push(node);
    if (parent && Array.isArray(currentProject.expandedFolders) && !currentProject.expandedFolders.includes(parent)) currentProject.expandedFolders.push(parent);
    sortProjectNodes(currentProject.files);
    renderProjectFiles(currentProject);
    persistWorkspace();
    if (kind === 'file') openProjectFile(node.key);
    logToConsole(`[Explorer] Created ${kind} ${path} in ${currentProject.name}.`);
}

async function treeRenameNode() {
    const node = findTreeNode(treeContextKey);
    if (!node || !currentProject || node.key === '__tree_root__') return;
    const raw = await idePrompt('Rename', 'Rename to (camelCase, snake_case, or lowercase single word)', node.name, node.name);
    if (!raw) return;
    let name = String(raw).trim().replace(/\\/g, '/').split('/').filter(Boolean).pop() || '';
    if (!name) return;
    const issue = node.type === 'file' ? validateLumexFileName(name) : validateLumexFolderName(name);
    if (issue) {
        const message = `${issue} Suggested: ${suggestLumexPathSegment(name)}`;
        setSaveStatus(message);
        logToConsole(`[Explorer] ${message}`);
        return;
    }
    if (node.type === 'file' && !name.includes('.')) name += '.lumex';
    const parent = treePathDir(node.path);
    const newPath = parent ? `${parent}/${name}` : name;
    if (newPath === node.path) return;
    if (currentProject.files.some(n => n !== node && n.path === newPath)) {
        setSaveStatus('Name already exists');
        return;
    }
    const oldPath = node.path;
    currentProject.files.forEach(n => {
        if (n.path === oldPath || n.path.startsWith(`${oldPath}/`)) {
            n.path = newPath + n.path.slice(oldPath.length);
            n.label = n.path;
        }
    });
    node.name = name;
    node.key = node.type === 'folder' ? `folder:${newPath}` : `file:${newPath}`;
    syncExpandedPaths(oldPath, newPath);
    syncActiveFilePath(oldPath, newPath);
    syncLocalHandlePaths(oldPath, newPath);
    sortProjectNodes(currentProject.files);
    renderProjectFiles(currentProject);
    persistWorkspace();
    logToConsole(`[Explorer] Renamed ${oldPath} to ${newPath}.`);
}

async function treeMoveNode() {
    const node = findTreeNode(treeContextKey);
    if (!node || !currentProject || node.key === '__tree_root__') return;
    const raw = await idePrompt('Move', 'Move to folder (blank for project root)', treePathDir(node.path) || '', 'src');
    if (raw === null) return;
    const destination = raw.trim().replace(/^\/+|\/+$/g, '').replace(/[^A-Za-z0-9_\/-]+/g, '_');
    const issue = validateLumexProjectPath(destination, 'folder');
    if (issue) {
        setSaveStatus(issue);
        logToConsole(`[Explorer] ${issue}`);
        return;
    }
    if (destination && !currentProject.files.some(n => n.type === 'folder' && n.path === destination)) {
        setSaveStatus('Destination folder not found');
        return;
    }
    if (destination === node.path || destination.startsWith(`${node.path}/`)) {
        setSaveStatus('Cannot move a folder into itself');
        return;
    }
    const oldPath = node.path;
    const newPath = destination ? `${destination}/${node.name}` : node.name;
    if (newPath === oldPath) return;
    if (currentProject.files.some(n => n !== node && n.path === newPath)) {
        setSaveStatus('Destination already exists');
        return;
    }
    currentProject.files.forEach(n => {
        if (n.path === oldPath || n.path.startsWith(`${oldPath}/`)) {
            n.path = newPath + n.path.slice(oldPath.length);
            n.label = n.path;
        }
    });
    node.key = node.type === 'folder' ? `folder:${newPath}` : `file:${newPath}`;
    if (!Array.isArray(currentProject.expandedFolders)) currentProject.expandedFolders = [];
    if (destination && !currentProject.expandedFolders.includes(destination)) currentProject.expandedFolders.push(destination);
    syncExpandedPaths(oldPath, newPath);
    syncActiveFilePath(oldPath, newPath);
    syncLocalHandlePaths(oldPath, newPath);
    sortProjectNodes(currentProject.files);
    renderProjectFiles(currentProject);
    persistWorkspace();
    logToConsole(`[Explorer] Moved ${oldPath} to ${newPath}.`);
}

async function treeDeleteNode() {
    const node = findTreeNode(treeContextKey);
    if (!node || !currentProject || node.key === '__tree_root__') return;
    const oldPath = node.path;
    const message = localFileHandles.has(oldPath) || localParentHandles.has(oldPath)
        ? `Delete ${node.type} '${oldPath}' from the workspace and local disk?`
        : `Delete ${node.type} '${oldPath}' from the workspace?`;
    if (!await ideConfirm('Delete from workspace', message, 'Delete', true)) return;
    const removed = currentProject.files.filter(n => n.path === oldPath || n.path.startsWith(`${oldPath}/`));
    currentProject.files = currentProject.files.filter(n => !removed.includes(n));
    if (Array.isArray(currentProject.expandedFolders)) currentProject.expandedFolders = currentProject.expandedFolders.filter(path => path !== oldPath && !path.startsWith(`${oldPath}/`));
    await deleteLocalEntries(oldPath, node);
    const activeEl = document.getElementById('activeFileName');
    const wasActive = activeEl && activeEl.innerText.includes(oldPath);
    const firstFile = currentProject.files.find(n => n.type === 'file');
    if (wasActive) {
        if (firstFile) openProjectFile(firstFile.key);
        else {
            document.getElementById('codeEditor').value = '';
            activeFileKey = null;
            activeEl.innerText = `${currentProject.name}/`;
        }
    }
    renderProjectFiles(currentProject);
    persistWorkspace();
    logToConsole(`[Explorer] Deleted ${removed.length} node(s) from ${oldPath}.`);
}

function treeClipboardSnapshot() {
    const node = findTreeNode(treeContextKey);
    if (!node || !currentProject || node.key === '__tree_root__') return null;
    const prefix = `${node.path}/`;
    const children = ensureProjectNodes(currentProject).filter(item => item.path.startsWith(prefix)).map(item => ({ ...item }));
    return { node: { ...node }, children, parent: treePathDir(node.path) };
}

async function writeTreeClipboardText(value) {
    try {
        if (navigator.clipboard?.writeText) await navigator.clipboard.writeText(value);
    } catch (e) {
        logToConsole(`[Explorer] Clipboard unavailable: ${e.message}`);
    }
}

async function treeCopyNode() {
    const snapshot = treeClipboardSnapshot();
    if (!snapshot) return;
    treeClipboard = snapshot;
    await writeTreeClipboardText(snapshot.node.path);
    logToConsole(`[Explorer] Copied ${snapshot.node.path} (${snapshot.children.length} child node(s)).`);
}

function treePasteTarget() {
    const node = findTreeNode(treeContextKey);
    if (!node) return '';
    if (node.key === '__tree_root__' || node.type === 'folder') return node.path;
    return treePathDir(node.path);
}

async function treePasteNode(targetOverride) {
    if (!treeClipboard || !currentProject) {
        setSaveStatus('Nothing to paste');
        return;
    }
    const parent = typeof targetOverride === 'string' ? targetOverride : treePasteTarget();
    if (parent === treeClipboard.node.path || parent.startsWith(`${treeClipboard.node.path}/`)) {
        setSaveStatus('Cannot paste a folder into itself');
        return;
    }
    const initialPath = parent ? `${parent}/${treePathName(treeClipboard.node.path)}` : treePathName(treeClipboard.node.path);
    const newRootPath = treeUniquePath(initialPath);
    const pathMap = new Map([[treeClipboard.node.path, newRootPath]]);
    treeClipboard.children.forEach(child => {
        pathMap.set(child.path, `${newRootPath}/${child.path.slice(treeClipboard.node.path.length + 1)}`);
    });
    const clones = [treeClipboard.node, ...treeClipboard.children].map(source => {
        const path = pathMap.get(source.path);
        const clone = { ...source, path, key: source.type === 'folder' ? `folder:${path}` : `file:${path}`, label: path, createdAt: timestamp() };
        if (source.type === 'file') clone.code = typeof source.code === 'string' ? source.code : '';
        return clone;
    });
    currentProject.files.push(...clones);
    if (!Array.isArray(currentProject.expandedFolders)) currentProject.expandedFolders = [];
    if (parent && !currentProject.expandedFolders.includes(parent)) currentProject.expandedFolders.push(parent);
    clones.filter(node => node.type === 'folder').forEach(node => {
        if (!currentProject.expandedFolders.includes(node.path)) currentProject.expandedFolders.push(node.path);
    });
    sortProjectNodes(currentProject.files);
    renderProjectFiles(currentProject);
    persistWorkspace();
    logToConsole(`[Explorer] Pasted ${clones.length} node(s) into ${parent || currentProject.name}.`);
}

async function treeDuplicateNode() {
    const snapshot = treeClipboardSnapshot();
    if (!snapshot) return;
    treeClipboard = snapshot;
    await treePasteNode(snapshot.parent);
}

function treeWorkspaceRootPath() {
    const raw = currentProject?.sourcePath || currentProject?.cloudPath || currentProject?.folderPath || currentProject?.rootPath || currentProject?.workspacePath || '';
    const normalized = String(raw).trim().replace(/\\/g, '/').replace(/\/+$/, '');
    return /^[a-zA-Z]:/.test(normalized) ? normalized.replace(/\//g, '\\') : normalized;
}

function treeRelativePath(node) {
    if (!node) return '';
    if (node.key === '__tree_root__') return '.';
    return String(node.path || '').replace(/\\/g, '/');
}

function treeAbsolutePath(node) {
    const relative = treeRelativePath(node);
    if (/^(?:[a-zA-Z]:[\\/]|\/)/.test(relative)) return relative;
    const root = treeWorkspaceRootPath();
    if (!root) return '';
    if (relative === '.') return root;
    const separator = /^[a-zA-Z]:[\\/]/.test(root) ? '\\' : '/';
    return `${root}${separator}${relative.split('/').join(separator)}`;
}

async function treeCopyAbsolutePath() {
    const absolute = treeAbsolutePath(findTreeNode(treeContextKey));
    if (!absolute) {
        setSaveStatus('No absolute path available');
        logToConsole('[Explorer] Absolute path unavailable for this project.');
        return;
    }
    await writeTreeClipboardText(absolute);
    logToConsole(`[Explorer] Copied absolute path ${absolute}.`);
}

async function treeCopyRelativePath() {
    const relative = treeRelativePath(findTreeNode(treeContextKey));
    if (!relative) return;
    await writeTreeClipboardText(relative);
    logToConsole(`[Explorer] Copied relative path ${relative}.`);
}

async function treeCopyPath() {
    return treeCopyRelativePath();
}

function treeRevealActiveFile() {
    if (!currentProject) return;
    const active = document.getElementById('activeFileName')?.innerText || '';
    const match = ensureProjectNodes(currentProject).find(node => node.type === 'file' && active.includes(node.path));
    if (!match) {
        setSaveStatus('No active file to reveal');
        return;
    }
    if (!Array.isArray(currentProject.expandedFolders)) currentProject.expandedFolders = [];
    const parts = match.path.split('/');
    for (let i = 1; i < parts.length; i += 1) {
        const folder = parts.slice(0, i).join('/');
        if (!currentProject.expandedFolders.includes(folder)) currentProject.expandedFolders.push(folder);
    }
    treeContextKey = match.key;
    renderProjectFiles(currentProject);
    const row = [...document.querySelectorAll('#paneFiles [data-tree-key]')].find(element => element.dataset.treeKey === match.key);
    row?.scrollIntoView({ block: 'center' });
    persistWorkspace();
    logToConsole(`[Explorer] Revealed ${match.path}.`);
}

function treeRefresh() {
    if (!currentProject) return;
    renderProjectFiles(currentProject);
    persistWorkspace();
    logToConsole(`[Explorer] Refreshed ${currentProject.name}.`);
}

function treeContextAction(action) {
    hideTreeContextMenu();
    if (!currentProject && String(treeContextKey).startsWith('default:')) ensureDefaultProjectForTree();
    if (!currentProject) return;
    if (action === 'newFile' || action === 'newFolder') return treeCreateNode(action === 'newFile' ? 'file' : 'folder');
    const node = findTreeNode(treeContextKey);
    if (!node) return;
    if (action === 'open') {
        if (node.type === 'file') openProjectFile(node.key);
        else if (node.key !== '__tree_root__') toggleTreeNode(node.key);
    } else if (action === 'copyAbsolutePath') treeCopyAbsolutePath();
    else if (action === 'copyRelativePath' || action === 'copyPath') treeCopyPath();
    else if (action === 'copy') treeCopyNode();
    else if (action === 'paste') treePasteNode();
    else if (action === 'duplicate') treeDuplicateNode();
    else if (action === 'reveal') treeRevealActiveFile();
    else if (action === 'rename') treeRenameNode();
    else if (action === 'move') treeMoveNode();
    else if (action === 'delete') treeDeleteNode();
    else if (action === 'collapseAll') setAllTreeNodesExpanded(false);
    else if (action === 'expandAll') setAllTreeNodesExpanded(true);
    else if (action === 'refresh') treeRefresh();
}

function localFileIcon(path) {
    if (/\.(lumex|rs|js|jsx|ts|tsx|css|html)$/i.test(path)) return 'fa-file-code';
    if (/\.(png|jpe?g|gif|webp|svg)$/i.test(path)) return 'fa-image';
    if (/\.md$|\.txt$/i.test(path)) return 'fa-file-lines';
    if (/\.(toml|json|ya?ml|env)$/i.test(path)) return 'fa-sliders';
    if (/\.sql$/i.test(path)) return 'fa-database';
    return 'fa-file';
}

function isLocalTextFile(file) {
    const name = file.name || '';
    if (name.startsWith('.')) return true;
    if (!name.includes('.')) return true;
    if (/\.(png|jpe?g|gif|webp|ico|bmp|pdf|zip|7z|gz|tar|woff2?|ttf|eot|otf|mp3|mp4|wav|webm|exe|dll|so|dylib|bin|wasm|class|jar|apk|aab|db|sqlite|lumexdb)$/i.test(name)) return false;
    return true;
}

async function readLocalFileText(file, path) {
    if (!isLocalTextFile(file)) return `[binary file · ${Math.max(1, Math.round(file.size / 1024))} KB]`;
    try {
        return await file.text();
    } catch (e) {
        return '';
    }
}

function localProjectMeta(name) {
    return {
        name: name || 'local_project',
        author: 'Local workspace',
        description: `Imported from local folder ${name || 'local_project'}.`,
        appType: 'local',
        template: 'local',
        target: 'universal',
        sdk: 'local',
        package: 'local.project',
        platforms: ['Local'],
        databaseEngine: dbState.engine || 'sqlite',
        databaseName: dbState.name || 'app_data',
        features: { ui: true, db: true, ai: false, security: false, tests: false, autoSave: true, hotReload: true },
        createdAt: new Date().toISOString(),
        source: 'local'
    };
}

function idbRequest(request) {
    return new Promise((resolve, reject) => {
        request.onsuccess = () => resolve(request.result);
        request.onerror = () => reject(request.error);
    });
}

function openHandleDb() {
    return new Promise((resolve, reject) => {
        if (!('indexedDB' in window)) {
            reject(new Error('IndexedDB is unavailable'));
            return;
        }
        const request = indexedDB.open('lumex-local-handles', 1);
        request.onupgradeneeded = () => {
            if (!request.result.objectStoreNames.contains('roots')) request.result.createObjectStore('roots');
        };
        request.onsuccess = () => resolve(request.result);
        request.onerror = () => reject(request.error);
    });
}

async function saveLocalDirHandle(handle) {
    try {
        const db = await openHandleDb();
        const tx = db.transaction('roots', 'readwrite');
        tx.objectStore('roots').put(handle, 'project');
        await new Promise((resolve, reject) => {
            tx.oncomplete = resolve;
            tx.onerror = () => reject(tx.error);
        });
        db.close();
    } catch (e) {
        logToConsole(`[Explorer] Folder handle could not be persisted: ${e.message}`);
    }
}

async function loadLocalDirHandle() {
    try {
        const db = await openHandleDb();
        const handle = await idbRequest(db.transaction('roots', 'readonly').objectStore('roots').get('project'));
        db.close();
        return handle || null;
    } catch (e) {
        return null;
    }
}

async function clearLocalDirHandle() {
    try {
        const db = await openHandleDb();
        const tx = db.transaction('roots', 'readwrite');
        tx.objectStore('roots').delete('project');
        await new Promise((resolve, reject) => {
            tx.oncomplete = resolve;
            tx.onerror = () => reject(tx.error);
        });
        db.close();
    } catch (e) {
        logToConsole(`[Explorer] Saved folder handle was not cleared: ${e.message}`);
    }
}

async function ensureLocalPermission(handle, write, prompt) {
    const options = { mode: write ? 'readwrite' : 'read' };
    try {
        if (handle.queryPermission && await handle.queryPermission(options) === 'granted') return true;
        if (prompt && handle.requestPermission && await handle.requestPermission(options) === 'granted') return true;
    } catch (e) {
        return false;
    }
    return false;
}

async function* localDirectoryEntries(handle) {
    if (typeof handle.entries === 'function') {
        for await (const entry of handle.entries()) yield entry;
        return;
    }
    const reader = handle.createReader();
    while (true) {
        const batch = await new Promise((resolve, reject) => reader.readEntries(resolve, reject));
        if (!batch.length) break;
        for (const entry of batch) yield [entry.name, entry];
    }
}

async function projectFromDirectoryHandle(dir) {
    const nodes = [];
    const skipped = new Set(['node_modules', 'target', '.git', '.next', 'dist', 'build', '__pycache__', '.venv']);
    localFileHandles = new Map();
    localParentHandles = new Map();
    const addFolder = (path) => {
        if (!path || nodes.some(node => node.type === 'folder' && node.path === path)) return;
        nodes.push({ key: `folder:${path}`, type: 'folder', path, name: treePathName(path), icon: 'fa-folder', accent: 'text-indigo-400' });
    };
    const walk = async (handle, prefix) => {
        for await (const [name, child] of localDirectoryEntries(handle)) {
            if (skipped.has(name)) continue;
            const path = prefix ? `${prefix}/${name}` : name;
            if (child.kind === 'directory') {
                localParentHandles.set(path, child);
                addFolder(path);
                await walk(child, path);
            } else if (child.kind === 'file') {
                const parent = prefix ? nodes.find(node => node.type === 'folder' && node.path === prefix) : null;
                if (parent) parent.icon = 'fa-folder-open';
                localFileHandles.set(path, child);
                localParentHandles.set(path, handle);
                const file = await child.getFile();
                const code = await readLocalFileText(file, path);
                nodes.push({ key: `file:${path}`, type: 'file', path, label: path, name, icon: localFileIcon(path), accent: 'text-indigo-400', code, status: 'local', createdAt: timestamp() });
            }
        }
    };
    await walk(dir, '');
    sortProjectNodes(nodes);
    return { ...localProjectMeta(dir.name || 'local_project'), files: nodes, expandedFolders: nodes.filter(node => node.type === 'folder').map(node => node.path) };
}

function applyLocalProject(project, sourceLabel) {
    currentProject = project;
    restoreWorkspaceSet(project);
    persistWorkspace();
    closeProjectWizard();
    const leftDock = document.getElementById('dockLeft');
    if (leftDock && leftDock.classList.contains('collapsed')) toggleDock('dockLeft');
    switchSidebarTab('files');
    setSaveStatus(`Opened ${sourceLabel}`);
    logToConsole(`[Explorer] Opened local folder ${project.name} with ${project.files.filter(node => node.type === 'file').length} file(s).`);
    logToConsole(localDirHandle ? '[Explorer] Local disk writing is enabled; edits save back to the source folder.' : '[Explorer] Browser fallback loaded files read-only.');
}

async function openLocalProject() {
    if (typeof window.showDirectoryPicker !== 'function') {
        document.getElementById('localFolderInput').click();
        setSaveStatus('Choose a folder');
        return;
    }
    try {
        const handle = await window.showDirectoryPicker({ mode: 'readwrite' });
        if (!await ensureLocalPermission(handle, true, true)) {
            setSaveStatus('Folder permission denied');
            return;
        }
        localDirHandle = handle;
        await saveLocalDirHandle(handle);
        setSaveStatus('Reading local folder...');
        const project = await projectFromDirectoryHandle(handle);
        applyLocalProject(project, handle.name);
    } catch (e) {
        if (e.name !== 'AbortError') {
            setSaveStatus('Folder open failed');
            logToConsole(`[Explorer] Local folder open failed: ${e.message}`);
        }
    }
}

async function reconnectLocalFolder() {
    const handle = await loadLocalDirHandle();
    if (!handle) {
        setSaveStatus('No saved local folder');
        return;
    }
    if (!await ensureLocalPermission(handle, true, true)) {
        setSaveStatus('Folder permission denied');
        return;
    }
    localDirHandle = handle;
    setSaveStatus('Reconnecting folder...');
    const project = await projectFromDirectoryHandle(handle);
    applyLocalProject(project, `${handle.name} (reconnected)`);
}

async function handleLocalFolderInput(event) {
    const input = event.target;
    const files = Array.from(input.files || []);
    if (!files.length) return;
    const rootName = (files[0].webkitRelativePath || files[0].name).split('/')[0] || 'local_project';
    localDirHandle = null;
    localFileHandles = new Map();
    localParentHandles = new Map();
    const nodes = [];
    const addFolder = (path) => {
        if (!path || nodes.some(node => node.type === 'folder' && node.path === path)) return;
        nodes.push({ key: `folder:${path}`, type: 'folder', path, name: treePathName(path), icon: 'fa-folder', accent: 'text-indigo-400' });
    };
    for (const file of files) {
        const parts = (file.webkitRelativePath || file.name).split('/');
        const path = parts.slice(1).join('/') || file.name;
        let prefix = '';
        for (const part of parts.slice(1, -1)) {
            prefix = prefix ? `${prefix}/${part}` : part;
            addFolder(prefix);
        }
        const parent = nodes.find(node => node.type === 'folder' && node.path === treePathDir(path));
        if (parent) parent.icon = 'fa-folder-open';
        const code = await readLocalFileText(file, path);
        nodes.push({ key: `file:${path}`, type: 'file', path, label: path, name: treePathName(path), icon: localFileIcon(path), accent: 'text-indigo-400', code, status: 'local', createdAt: timestamp() });
    }
    sortProjectNodes(nodes);
    const project = { ...localProjectMeta(rootName), files: nodes, expandedFolders: nodes.filter(node => node.type === 'folder').map(node => node.path) };
    applyLocalProject(project, `${rootName} (read-only)`);
    input.value = '';
}

function remapLocalHandleMap(map, oldPath, newPath) {
    const changes = [];
    map.forEach((value, path) => {
        if (path === oldPath || path.startsWith(`${oldPath}/`)) changes.push([path, newPath + path.slice(oldPath.length), value]);
    });
    changes.forEach(([from, to, value]) => {
        map.delete(from);
        map.set(to, value);
    });
}

function syncLocalHandlePaths(oldPath, newPath) {
    remapLocalHandleMap(localFileHandles, oldPath, newPath);
    remapLocalHandleMap(localParentHandles, oldPath, newPath);
}

async function deleteLocalEntries(oldPath, node) {
    const parent = localParentHandles.get(oldPath);
    if (parent && typeof parent.removeEntry === 'function') {
        try {
            await parent.removeEntry(node.name, { recursive: node.type === 'folder' });
            logToConsole(`[Explorer] Removed ${oldPath} from local disk.`);
        } catch (e) {
            logToConsole(`[Explorer] Local disk delete failed for ${oldPath}: ${e.message}`);
        }
    }
    for (const map of [localFileHandles, localParentHandles]) {
        for (const path of Array.from(map.keys())) {
            if (path === oldPath || path.startsWith(`${oldPath}/`)) map.delete(path);
        }
    }
}

async function saveActiveLocalFile() {
    if (!currentProject || !activeFileKey) return;
    const node = currentProject.files.find(n => n.type === 'file' && n.key === activeFileKey);
    const path = node && node.path;
    const handle = path && localFileHandles.get(path);
    if (!handle || typeof handle.createWritable !== 'function') return;
    try {
        if (!await ensureLocalPermission(handle, true, false)) return;
        const writable = await handle.createWritable();
        await writable.write(document.getElementById('codeEditor').value);
        await writable.close();
    } catch (e) {
        setSaveStatus('Disk save failed');
        logToConsole(`[Explorer] Disk save failed for ${path}: ${e.message}`);
    }
}

async function deleteCurrentProject() {
    const name = currentProject ? currentProject.name : 'project';
    if (!currentProject && !localDirHandle) {
        setSaveStatus('No project loaded');
        return;
    }
    if (!await ideConfirm('Delete project', `Delete project '${name}' from Lumex Studio? Local files on disk are not removed.`, 'Delete', true)) return;
    currentProject = null;
    localDirHandle = null;
    localFileHandles = new Map();
    localParentHandles = new Map();
    activeFileKey = null;
    try {
        localStorage.removeItem(PROJECT_KEY);
        localStorage.removeItem(WORKSPACE_KEY);
    } catch (e) {
        logToConsole(`[Explorer] Workspace clear failed: ${e.message}`);
    }
    await clearLocalDirHandle();
    document.getElementById('codeEditor').value = '';
    document.getElementById('activeFileName').innerText = 'No project';
    document.getElementById('paneFiles').innerHTML = `<div class="tree-project-heading"><i class="fa-solid fa-cube tree-project-icon"></i><div class="min-w-0 flex-1"><div class="tree-project-name">No project</div><div class="tree-project-meta">Lumex workspace · empty</div></div></div><div class="tree-root-row"><span>Explorer</span><span class="tree-root-actions"><button title="Open local folder" onclick="openLocalProject()"><i class="fa-solid fa-folder-open"></i></button><button title="New project" onclick="openProjectWizard()"><i class="fa-solid fa-file-circle-plus"></i></button></span></div><div class="px-2 py-6 text-[10px] text-slate-500 leading-relaxed">Open a local folder or create a project to see files here.</div>`;
    renderDbManager();
    setSaveStatus('Project deleted');
    logToConsole(`[Explorer] Deleted project '${name}' from the workspace.`);
}

function delay(ms) {
    return new Promise(resolve => setTimeout(resolve, ms));
}

async function createProject() {
    const p = collectProjectDraft();
    p.files = projectFiles(p);
    ensureProjectNodes(p);
    p.expandedFolders = p.files.filter(node => node.type === 'folder').map(node => node.path);
    currentProject = p;
    dbState.name = p.databaseName;
    dbState.engine = p.databaseEngine;
    restoreWorkspaceSet(p);
    persistWorkspace();
    closeProjectWizard();
    const leftDock = document.getElementById('dockLeft');
    if (leftDock && leftDock.classList.contains('collapsed')) toggleDock('dockLeft');
    switchSidebarTab('files');
    initializeProject(p);
    try {
        if (p.storage === 'local') await writeProjectToStorage(p);
        else await saveProjectToCloud(p);
        persistWorkspace();
    } catch (error) {
        setSaveStatus('Project storage failed');
        await ideAlert('Project storage failed', error.message, true);
    }
}

function restoreWorkspaceSet(p) {
    const nodes = ensureProjectNodes(p);
    const first = nodes.find(node => node.type === 'file' && node.key === 'main') || nodes.find(node => node.type === 'file' && /(^|\/)main\.lumex$/i.test(node.path || '')) || nodes.find(node => node.type === 'file');
    document.getElementById('codeEditor').value = first && typeof first.code === 'string' ? first.code : projectTemplateCode(p);
    window.lumexResetEditorHistory?.();
    activeFileKey = first ? first.key : null;
    document.getElementById('activeFileName').innerText = `${p.name}/${first ? first.path : 'src/main.lumex'}`;
    document.getElementById('targetSelect').value = p.target;
    renderProjectFiles(p);
    renderDbManager();
}

async function initializeProject(p) {
    const engine = p.databaseEngine !== 'none' ? (DB_ENGINE_LABELS[p.databaseEngine] || p.databaseEngine) : null;
    const features = p.features || {};
    const files = ensureProjectNodes(p).filter(node => node.type === 'file');
    files.forEach(f => { f.status = 'created'; f.createdAt = timestamp(); });
    renderProjectFiles(p);
    persistWorkspace();
    const platformNames = {
        'Android': 'android',
        'iOS': 'ios',
        'Windows': 'windows',
        'Linux': 'linux',
        'macOS': 'macos',
        'Web (WASM)': 'web',
        'Embedded/IoT': 'embedded',
        'HarmonyOS': 'harmonyos',
        'others': 'others'
    };
    const selectedTargets = p.platforms.map(platform => platformNames[platform]).filter(Boolean);
    const primaryTarget = selectedTargets[0] || 'windows';
    const commands = p.appType === 'fullstack' ? [
        `lumex init ${p.name} --template fullstack-multiplatform`,
        `lumex target add ${selectedTargets.join(' ')}`,
        `cd ${p.name}`,
        engine ? `lumex db init --engine ${p.databaseEngine} --name ${p.databaseName}` : null,
        `lumex check --strict-modular`,
        `lumex sim --target ${primaryTarget} --fps 240 --hot-reload --profiler`,
        `lumex build --target ${primaryTarget} --min-size --out build/${primaryTarget}/`
    ].filter(Boolean) : [
        `lumex init ${p.name} --type ${p.appType} --sdk ${p.sdk}`,
        `lumex target add ${p.platforms.join(' ')}`,
        engine ? `lumex db init --engine ${p.databaseEngine} --name ${p.databaseName}` : null,
        features.ui ? `lumex ui scaffold --fps 240` : null,
        features.ai ? `lumex ai scaffold --rag` : null,
        features.security ? `lumex security init --guards all` : null,
        features.tests ? `lumex test init` : null
    ].filter(Boolean);
    setSaveStatus('Scaffolding files...');
    logToConsole(`[Init] Running app initialization for ${p.name}...`);
    for (const command of commands) {
        logToConsole(`[Init] $ ${command}`);
        await delay(110);
    }
    logToConsole(`[Init] Scaffolded ${files.length} file(s): ${files.map(f => f.path).join(', ')}.`);
    logToConsole(`[Init] Auto-save enabled; hot reload is always on.`);
    const leftDock = document.getElementById('dockLeft');
    if (leftDock && leftDock.classList.contains('collapsed')) toggleDock('dockLeft');
    switchSidebarTab('files');
    if (['frontend', 'fullstack', 'game'].includes(p.appType)) {
        if (typeof renderLessonEmulatorPreview === 'function') renderLessonEmulatorPreview(document.getElementById('codeEditor').value, null);
        if (document.getElementById('deviceProfileSelect')) loadDeviceProfile(document.getElementById('deviceProfileSelect').value || 'android_phone');
    }
    if (p.appType !== 'empty') {
        try {
            const res = await fetch('/api/compile', {
                method: 'POST',
                headers: { 'Content-Type': 'application/json' },
                body: JSON.stringify({ code: document.getElementById('codeEditor').value, target: p.target })
            });
            const data = await res.json();
            (data.diagnostics || []).forEach(d => logToConsole(`[Init Diagnostic] ${d}`));
            if (data.success === false) {
                logToConsole(`[Init] First build failed for '${p.name}'.`);
            } else {
                const output = data.output_binary_size_bytes > 0
                    ? `${data.output_binary_size_bytes} byte binary`
                    : 'core interpreter validation';
                logToConsole(`[Init] First build completed · AST ${data.ast_nodes} · ${output}.`);
                if (data.execution_output) logToConsole(`[Init Output]\n${data.execution_output}`);
            }
        } catch (e) {
            logToConsole(`[Init] First build skipped: ${e.message}`);
        }
    }
    setSaveStatus(`Initialized ${timestamp()}`);
    logToConsole(`[Init] App '${p.name}' is ready · ${p.appType} · ${p.platforms.length} platform(s) · ${engine || 'no database'} · ${files.length} files.`);
}

function openDatabaseManager() {
    renderDbManager();
    document.getElementById('databaseModal').classList.add('open');
}

function closeDatabaseManager() {
    document.getElementById('databaseModal').classList.remove('open');
}

function selectedDbTable() {
    return dbState.tables.find(t => t.name === dbState.selected) || dbState.tables[0];
}

function renderDbManager() {
    const select = document.getElementById('dbConnectionSelect');
    if (!select) return;
    if (!DB_ENGINE_LABELS[dbState.engine]) dbState.engine = 'sqlite';
    const engine = dbState.engine;
    const engineSelect = document.getElementById('dbEngineSelect');
    if (engineSelect) {
        engineSelect.innerHTML = Object.entries(DB_ENGINE_LABELS).map(([value, label]) => `<option value="${value}">${escapeHtml(label)}</option>`).join('');
        engineSelect.value = engine;
    }
    const engineList = document.getElementById('dbEngineList');
    if (engineList) {
        engineList.innerHTML = Object.entries(DB_ENGINE_LABELS).map(([value, label]) => `<button type="button" onclick="dbSetEngine('${value}')" class="px-2 py-1 rounded border text-left text-[9px] ${value === engine ? 'bg-sky-700 border-sky-500 text-white' : 'bg-slate-900 border-slate-800 text-slate-400 hover:border-slate-600 hover:text-slate-200'}">${escapeHtml(label)}</button>`).join('');
    }
    const localOption = select.querySelector('option[value="local"]');
    if (localOption) localOption.textContent = `local · ${dbState.name} (${DB_ENGINE_LABELS[engine]})`;
    select.value = dbState.connection || 'local';
    document.getElementById('dbTableList').innerHTML = dbState.tables.map(t => `<div class="db-table-item ${t.name === dbState.selected ? 'active' : ''}" onclick="selectDbTable('${escapeHtml(t.name)}')"><i class="fa-solid fa-table mr-2 text-sky-400"></i>${escapeHtml(t.name)}<span class="float-right text-[9px] text-slate-600">${t.rows.length}</span></div>`).join('');
    const table = selectedDbTable();
    document.getElementById('dbStats').innerText = `${DB_ENGINE_LABELS[engine]} · ${dbState.tables.length} tables · ${table.rows.length} rows`;
    document.getElementById('dbSchemaInfo').innerHTML = `<strong class="text-slate-300">${escapeHtml(table.name)}</strong><br>${table.columns.map(c => `<span class="symbol-chip">${escapeHtml(c)}</span>`).join('')}`;
    if (!document.getElementById('dbQueryEditor').value) document.getElementById('dbQueryEditor').value = `SELECT * FROM ${table.name};`;
    renderDbResults(table.columns, table.rows);
}

function renderDbResults(columns, rows) {
    const el = document.getElementById('dbResults');
    if (!el) return;
    const head = columns.map(c => `<th>${escapeHtml(c)}</th>`).join('');
    const body = rows.map(r => `<tr>${r.map(v => `<td>${escapeHtml(String(v))}</td>`).join('')}</tr>`).join('');
    el.innerHTML = `<table><thead><tr>${head}</tr></thead><tbody>${body || `<tr><td colspan="${Math.max(1, columns.length)}" class="text-slate-600">No rows returned.</td></tr>`}</tbody></table>`;
}

function setDbStatus(text) {
    const el = document.getElementById('dbStatus');
    if (el) el.textContent = text;
}

function dbSetEngine(engine) {
    if (!DB_ENGINE_LABELS[engine]) return;
    dbState.engine = engine;
    setDbStatus(engine === 'none' ? 'no database' : `connected · ${engine}`);
    renderDbManager();
    persistWorkspace();
    logToConsole(`[Database] Engine set to ${DB_ENGINE_LABELS[engine]}.`);
}

function dbConnect() {
    dbState.connection = document.getElementById('dbConnectionSelect').value;
    setDbStatus(`connected · ${dbState.connection}`);
    persistWorkspace();
    logToConsole(`[Database] Connected to ${dbState.connection} · ${dbState.name} (${DB_ENGINE_LABELS[dbState.engine] || dbState.engine}).`);
}

function selectDbTable(name) {
    dbState.selected = name;
    document.getElementById('dbQueryEditor').value = `SELECT * FROM ${name};`;
    renderDbManager();
    persistWorkspace();
}

async function dbNewTable() {
    const raw = await idePrompt('New table', 'New table name', 'new_table', 'table_name');
    if (!raw) return;
    const name = raw.trim().toLowerCase().replace(/[^a-z0-9_]+/g, '_');
    if (dbState.tables.some(t => t.name === name)) {
        setDbStatus('table exists');
        return;
    }
    dbState.tables.push({ name, columns: ['id', 'name', 'created_at'], rows: [] });
    dbState.selected = name;
    document.getElementById('dbQueryEditor').value = `SELECT * FROM ${name};`;
    renderDbManager();
    persistWorkspace();
    logToConsole(`[Database] Created table ${name}.`);
}

function dbSeed() {
    const table = selectedDbTable();
    const nextId = table.rows.length + 1;
    const row = table.columns.map((c, i) => {
        if (/id$/i.test(c)) return nextId;
        if (/name|code|email|kind|status/i.test(c)) return `${table.name}_${nextId}`;
        if (/us|time|amount/i.test(c)) return 100 + nextId;
        return `value_${nextId + i}`;
    });
    table.rows.push(row);
    renderDbManager();
    persistWorkspace();
    setDbStatus('seeded');
    logToConsole(`[Database] Seeded one row into ${table.name}.`);
}

function dbRunQuery() {
    const query = document.getElementById('dbQueryEditor').value.trim();
    const match = query.match(/^select\s+(.+?)\s+from\s+([a-z0-9_]+)/i);
    if (!match) {
        setDbStatus('unsupported query');
        renderDbResults(['error'], [['Use SELECT <columns|*> FROM <table>;']]);
        return;
    }
    const table = dbState.tables.find(t => t.name === match[2].toLowerCase());
    if (!table) {
        setDbStatus('table not found');
        renderDbResults(['error'], [[`No table named ${match[2]}`]]);
        return;
    }
    const wanted = match[1].trim();
    const columns = wanted === '*' ? table.columns : wanted.split(',').map(s => s.trim()).filter(c => table.columns.includes(c));
    if (!columns.length) {
        setDbStatus('unknown columns');
        renderDbResults(['error'], [['Requested columns are not in this table.']]);
        return;
    }
    const indexes = columns.map(c => table.columns.indexOf(c));
    renderDbResults(columns, table.rows.map(r => indexes.map(i => r[i])));
    setDbStatus(`${columns.length} cols · ${table.rows.length} rows`);
    logToConsole(`[Database] Query executed on ${table.name}.`);
}

function dbBackup() {
    const blob = new Blob([JSON.stringify(dbState, null, 2)], { type: 'application/json' });
    const link = document.createElement('a');
    link.href = URL.createObjectURL(blob);
    link.download = `${dbState.name}.backup.json`;
    link.click();
    URL.revokeObjectURL(link.href);
    setDbStatus('backup downloaded');
    logToConsole(`[Database] Exported backup for ${dbState.name}.`);
}

function pascalCase(value) {
    return value.split(/[^a-z0-9]+/i).filter(Boolean).map(s => s.charAt(0).toUpperCase() + s.slice(1)).join('') || 'Record';
}

function columnType(name, value) {
    if (/id$/i.test(name)) return 'lx_u64';
    if (typeof value === 'number') return /us|frame/i.test(name) ? 'lx_u32' : 'lx_i64';
    return 'lx_str';
}

function dbInsertOrm() {
    const table = selectedDbTable();
    const fields = table.columns.map(c => `    ${c}: ${columnType(c, table.rows[0] ? table.rows[0][table.columns.indexOf(c)] : '')}`).join('\n');
    const code = `class ${pascalCase(table.name)} {\n${fields}\n}`;
    document.getElementById('codeEditor').value = code;
    document.getElementById('activeFileName').innerText = `${currentProject ? currentProject.name : 'workspace'}/src/models/${table.name}.lumex`;
    closeDatabaseManager();
    logToConsole(`[Database] Inserted ORM model for ${table.name} into the editor.`);
}

document.addEventListener('DOMContentLoaded', () => {
    const menu = document.getElementById('treeContextMenu');
    document.addEventListener('mousedown', event => {
        if (menu && !menu.contains(event.target)) {
            hideTreeContextMenu();
            treeContextKey = '__tree_root__';
        }
    });
    const filesPane = document.getElementById('paneFiles');
    filesPane?.addEventListener('contextmenu', event => {
        const row = event.target.closest('[data-tree-key], [data-default-file], .tree-row');
        if (!row) return;
        const key = row.dataset.treeKey
            || (row.dataset.defaultFile ? `default:${row.dataset.defaultFile}` : '')
            || (row.classList.contains('tree-folder-row') ? 'default:src' : '__tree_root__');
        showTreeContextMenu(event, key);
    });
    document.addEventListener('keydown', event => {
        const typing = /INPUT|TEXTAREA/.test(event.target.tagName) || event.target.id === 'codeEditor' || event.target.isContentEditable;
        if (event.key === 'Escape') hideTreeContextMenu();
        if (typing) return;
        const key = event.key.toLowerCase();
        const mod = event.ctrlKey || event.metaKey;
        if (event.altKey && key === 'n') {
            event.preventDefault();
            treeCreateAtRoot(event.shiftKey ? 'folder' : 'file');
        } else if (mod && key === 'c' && treeContextKey !== '__tree_root__') {
            event.preventDefault();
            treeCopyNode();
        } else if (mod && key === 'v') {
            event.preventDefault();
            treePasteNode();
        } else if (event.key === 'F2' && treeContextKey !== '__tree_root__') {
            event.preventDefault();
            treeContextAction('rename');
        } else if ((event.key === 'Delete' || event.key === 'Backspace') && treeContextKey !== '__tree_root__') {
            event.preventDefault();
            treeContextAction('delete');
        }
    });
});

window.addEventListener('DOMContentLoaded', restoreWorkspace);
