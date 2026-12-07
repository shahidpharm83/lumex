let activeWorkbenchTab = 'code';
let sdkSymbolCache = null;
let sdkSymbolPromise = null;
let widgetLabReady = false;
let widgetLabSpec = null;
let widgetLabLessonId = '';
let widgetPropertyState = {};
let widgetEventState = {};
let widgetColorTokens = [];
let widgetIconOptions = [];

const UI_FRAMEWORK_LEVEL = 11;
const UI_LESSON_WIDGETS = {
    c11_01: 'Container',
    c11_02: 'Scaffold',
    c11_03: 'CustomPaint',
    c11_04: 'Column',
    c11_05: 'Scaffold',
    c11_06: 'TextField',
    c11_07: 'Text',
    c11_08: 'AlertDialog',
    c11_09: 'GestureDetector',
    c11_10: 'NavigationBar',
    c11_11: 'Theme',
    c11_12: 'Icon'
};

function isUiFrameworkLesson(lesson = activeLesson) {
    return Number(lesson?.level) === UI_FRAMEWORK_LEVEL;
}

function widgetNameForLesson(lesson = activeLesson) {
    if (!isUiFrameworkLesson(lesson)) return '';
    if (UI_LESSON_WIDGETS[lesson?.id]) return UI_LESSON_WIDGETS[lesson.id];
    const title = String(lesson?.titles?.en || lesson?.titles?.[currentLang] || '');
    if (/icon/i.test(title)) return 'Icon';
    if (/color|theme/i.test(title)) return 'Theme';
    if (/gesture|animation/i.test(title)) return 'GestureDetector';
    if (/dialog|overlay|feedback/i.test(title)) return 'AlertDialog';
    if (/form|input|selection/i.test(title)) return 'TextField';
    if (/shader|canvas|painter/i.test(title)) return 'CustomPaint';
    if (/tui|spatial/i.test(title)) return 'NavigationBar';
    if (/navigation|shell/i.test(title)) return 'Scaffold';
    if (/layout|structural/i.test(title)) return 'Column';
    if (/display|typography|media/i.test(title)) return 'Text';
    return 'Container';
}

function updateWorkbenchTabVisibility() {
    const allowed = isUiFrameworkLesson(activeLesson);
    const button = lessonDom('workbenchTabWidgets') || document.querySelector('[data-workbench-tab="widgets"]');
    if (button) button.hidden = !allowed;
}

function switchWorkbenchTab(tab) {
    let key = ['code', 'functions', 'widgets', 'backend'].includes(tab) ? tab : 'code';
    if (key === 'widgets' && !isUiFrameworkLesson(activeLesson)) key = 'code';
    activeWorkbenchTab = key;
    saveTutorialState({ workbenchTab: key });
    updateWorkbenchTabVisibility();
    document.querySelectorAll('[data-workbench-tab]').forEach(button => {
        button.classList.toggle('active', button.dataset.workbenchTab === key);
    });
    ['code', 'functions', 'widgets', 'backend'].forEach(name => {
        document.getElementById(`lessonWorkbench${name.charAt(0).toUpperCase()}${name.slice(1)}`)?.classList.toggle('active', name === key);
    });
    if (key === 'functions') prepareFunctionLab();
    if (key === 'widgets') prepareWidgetLab();
    if (key === 'backend') void prepareBackendLab();
}

let activeStepIndex = 0;
let focusedLab = { tab: 'code', topic: '', hint: '', endpoint: '/api/health', symbol: '', widget: '', color: '', icon: '' };

function labForStep(lesson, index) {
    const step = String(lesson?.steps?.[index] || '');
    if (isUiFrameworkLesson(lesson)) {
        const widget = widgetNameForLesson(lesson);
        return { tab: 'widgets', topic: 'Lumex UI framework lab', hint: `This step is about “${step}”. The ${widget} widget is loaded with its full property and event contract; change any control, then compile to see the real Lumex output.`, widget, color: 'Colors.indigo', icon: 'Icons.home' };
    }
    if (/backend|server|api|http|rest|database|db|sql|orm|transaction|cache|websocket|security|crypto|encrypt|hmac|path|auth|ai|ml|rag|vector|tensor|token|model|platform|iot|mqtt|cloud|ci|deploy|phone|web app|desktop app|application|many targets|inventor|purpose|all-in-one|code once|run everywhere|android|ios|macos|windows|linux|harmonyos|embedded iot|web3|operating system|game engine|games|ar\/vr/i.test(step)) {
        return { tab: 'backend', topic: 'Backend lab', hint: `This step is about “${step}”. Use the live Rust backend cards and send a request to check the real server response.`, endpoint: /symbol|language|sdk/i.test(step) ? '/api/sdk/catalog' : '/api/health' };
    }
    if (/function|symbol|built-in|builtin|print|message|terminal|string|text|list|map|type|integer|float|bool|variable|binding|let|var|state|guard|return|closure|recurs|math|convert|test|assert|modern|syntax|indentation|fewer code lines|fastest|speed/i.test(step)) {
        return { tab: 'functions', topic: 'Function lab', hint: `This step is about “${step}”. Pick a matching SDK symbol, change its arguments, and run the live preview.`, symbol: step.split(/[^A-Za-z_]/).find(word => word.length > 3) || 'str_len' };
    }
    return { tab: 'code', topic: 'Code lab', hint: `This step is about “${step}”. The matching source is loaded in the playground; edit one line and press Compile.`, endpoint: '/api/health' };
}

function alignLabToStep(index) {
    if (!activeLesson) return;
    const number = Math.max(0, Math.min((activeLesson.steps || []).length - 1, Number(index) || 0));
    activeStepIndex = number;
    const lab = labForStep(activeLesson, number);
    focusedLab = { ...focusedLab, ...lab };
    setLessonText('lessonLabTopic', `Step ${number + 1} · ${lab.topic}`);
    setLessonText('lessonLabHint', lab.hint);
    switchWorkbenchTab(lab.tab);
    if (lab.tab === 'functions') {
        void ensureSdkSymbols().then(symbols => {
            const match = symbols.find(symbol => String(symbol.name || '').toLowerCase() === String(lab.symbol || '').toLowerCase())
                || symbols.find(symbol => String(symbol.name || '').toLowerCase().includes(String(lab.symbol || '').toLowerCase()))
                || symbols.find(symbol => /str_len|^str$|list_len/.test(String(symbol.name || '')));
            const picker = lessonDom('lessonFunctionPicker');
            if (picker && match) {
                const search = lessonDom('lessonFunctionSearch');
                if (search && !search.value.toLowerCase().includes(String(lab.symbol || '').toLowerCase())) {
                    search.value = match.name;
                    filterFunctionSymbols();
                }
                if ([...picker.options].some(option => option.value === match.name)) picker.value = match.name;
                const args = lessonDom('lessonFunctionArgs');
                if (args && (!args.value || args.value === defaultArgsForSignature(match.signature))) args.value = /str_/.test(match.name) ? '"Hello Lumex"' : /list_/.test(match.name) ? '[1,2,3]' : defaultArgsForSignature(match.signature);
                updateFunctionPreview();
            }
        });
    }
    if (lab.tab === 'widgets') {
        void Promise.resolve(prepareWidgetLab()).then(() => applyLessonWidget(lab.widget));
    }
}

function openFocusedLab() {
    switchWorkbenchTab(focusedLab.tab || 'code');
    setPlaygroundStatus(`${focusedLab.topic || 'Lab'} opened for step ${activeStepIndex + 1}`);
}

function takeFocusedExam() {
    if (!activeLesson) return;
    openStepQuiz(activeStepIndex);
    setPlaygroundStatus(`Step ${activeStepIndex + 1} exam opened in the left tutorial panel`);
    document.querySelector(`[data-learn-step="${activeStepIndex}"]`)?.scrollIntoView({ block: 'center', behavior: 'smooth' });
}

const BACKEND_METHODS = { '/api/compile': 'POST', '/api/test': 'POST' };

function updateBackendBody() {
    const endpoint = lessonDom('lessonBackendEndpoint')?.value || '/api/health';
    setLessonText('lessonBackendMethod', BACKEND_METHODS[endpoint] || 'GET');
    const output = lessonDom('lessonBackendOutput');
    if (output) output.textContent = `${BACKEND_METHODS[endpoint] || 'GET'} ${endpoint}\nReady to send.`;
}

function backendRequestBody(endpoint) {
    if (endpoint === '/api/compile' || endpoint === '/api/test') {
        return { code: playgroundCode(), target: lessonDom('targetSelect')?.value || 'Web (WASM)' };
    }
    return null;
}

function formatBackendPreview(data) {
    if (typeof data === 'string') return data.slice(0, 12000);
    if (data && Array.isArray(data.symbols)) return JSON.stringify({ ...data, symbols: data.symbols.slice(0, 30) }, null, 2) + `\n\n… ${data.symbols.length - 30} more symbols available in /api/sdk/catalog`;
    if (data && Array.isArray(data.widgets)) return JSON.stringify({ ...data, widgets: data.widgets.slice(0, 24) }, null, 2) + `\n\n… ${data.widgets.length - 24} more widgets available in /api/ui/widgets`;
    return JSON.stringify(data, null, 2);
}

async function refreshBackendStatus() {
    const cards = lessonDom('lessonBackendCards');
    if (!cards) return;
    try {
        const [healthResponse, versionResponse] = await Promise.all([
            fetch('/api/health').then(response => response.ok ? response.json() : null),
            fetch('/api/version').then(response => response.ok ? response.json() : null)
        ]);
        if (!healthResponse) throw new Error('Backend did not return health data');
        const items = [
            ['Status', healthResponse.status || 'unknown', healthResponse.status === 'healthy' ? 'good' : 'bad'],
            ['Engine', healthResponse.engine || 'Lumex SDK'],
            ['Symbols', String(healthResponse.supported_symbols ?? '—')],
            ['Frame budget', `${healthResponse.frame_budget_us ?? '—'} µs`],
            ['SDK version', versionResponse?.version || '—'],
            ['Runtime', window.lumexRuntime || 'browser']
        ];
        cards.innerHTML = items.map(([label, value, tone]) => `<div class="lesson-backend-card ${tone || ''}"><span>${escapeHtml(label)}</span><strong>${escapeHtml(value)}</strong></div>`).join('');
        setPlaygroundStatus(`Backend healthy · ${healthResponse.supported_symbols ?? '—'} symbols · ${healthResponse.frame_budget_us ?? '—'}µs frame budget`);
    } catch (error) {
        cards.innerHTML = `<div class="lesson-backend-card bad"><span>Status</span><strong>${escapeHtml(error.message)}</strong></div>`;
        setPlaygroundStatus('Backend status unavailable');
    }
}

async function prepareBackendLab() {
    const select = lessonDom('lessonBackendEndpoint');
    if (select && focusedLab.endpoint && [...select.options].some(option => option.value === focusedLab.endpoint)) select.value = focusedLab.endpoint;
    updateBackendBody();
    await refreshBackendStatus();
}

async function runBackendRequest() {
    const endpoint = lessonDom('lessonBackendEndpoint')?.value || '/api/health';
    const method = BACKEND_METHODS[endpoint] || 'GET';
    const output = lessonDom('lessonBackendOutput');
    if (output) output.textContent = `${method} ${endpoint}\nSending request…`;
    try {
        const body = backendRequestBody(endpoint);
        const response = await fetch(endpoint, {
            method,
            headers: body ? { 'Content-Type': 'application/json' } : undefined,
            body: body ? JSON.stringify(body) : undefined
        });
        const text = await response.text();
        let data = text;
        try { data = JSON.parse(text); } catch { }
        if (output) output.textContent = `${method} ${endpoint} · HTTP ${response.status}\n\n${formatBackendPreview(data)}`;
        setPlaygroundStatus(`${endpoint} responded with HTTP ${response.status}`);
    } catch (error) {
        if (output) output.textContent = `${method} ${endpoint}\nRequest failed: ${error.message}`;
        setPlaygroundStatus(`${endpoint} request failed`);
    }
}

function openBackendInTerminal() {
    const output = lessonDom('lessonBackendOutput')?.textContent || 'No backend response yet.';
    logToConsole(`[Backend Lab]\n${output}`);
}

const FALLBACK_FUNCTIONS = [
    { name: 'str', signature: 'fn str(value: any) -> String', purpose: 'Convert a value to text' },
    { name: 'Int', signature: 'fn Int(value: any) -> Int', purpose: 'Convert a value to a signed 32-bit integer' },
    { name: 'str_len', signature: 'fn str_len(value: String) -> usize', purpose: 'Count characters in text' },
    { name: 'str_contains', signature: 'fn str_contains(value: String, needle: String) -> Bool', purpose: 'Check whether text contains a substring' },
    { name: 'str_upper', signature: 'fn str_upper(value: String) -> String', purpose: 'Uppercase text' },
    { name: 'math_add', signature: 'fn math_add(left: Int, right: Int) -> Int', purpose: 'Add two integers' },
    { name: 'list_len', signature: 'fn list_len(value: List<T>) -> usize', purpose: 'Count list items' }
];

async function ensureSdkSymbols() {
    if (Array.isArray(sdkSymbolCache) && sdkSymbolCache.length) return sdkSymbolCache;
    if (sdkSymbolPromise) return sdkSymbolPromise;
    sdkSymbolPromise = fetch('/api/sdk/catalog')
        .then(response => response.ok ? response.json() : null)
        .then(payload => {
            const symbols = payload && Array.isArray(payload.symbols) ? payload.symbols : FALLBACK_FUNCTIONS;
            sdkSymbolCache = symbols;
            return symbols;
        })
        .catch(() => {
            sdkSymbolCache = FALLBACK_FUNCTIONS;
            return sdkSymbolCache;
        })
        .finally(() => { sdkSymbolPromise = null; });
    return sdkSymbolPromise;
}

function callableSdkSymbols() {
    const symbols = Array.isArray(sdkSymbolCache) && sdkSymbolCache.length ? sdkSymbolCache : FALLBACK_FUNCTIONS;
    return symbols.filter(symbol => /\([^)]*\)/.test(String(symbol.signature || '')));
}

function preferredFunctionSymbol(lesson) {
    const id = String(lesson?.id || '');
    if (id.includes('data_types')) return 'str';
    if (id.includes('variables')) return 'Int';
    if (id.includes('functions') || id.includes('closures')) return 'str_contains';
    if (id.includes('colors')) return 'str_upper';
    if (id.includes('icons')) return 'str_len';
    return 'str_upper';
}

function defaultArgsForSignature(signature) {
    const inner = (String(signature || '').match(/\(([^)]*)\)/) || [])[1] || '';
    return inner.split(',').map(part => {
        if (/str|string|text|name|path/i.test(part)) return '"Lumex"';
        if (/bool/.test(part)) return 'true';
        if (/Float|float/i.test(part)) return '3.5';
        if (/Int|int/i.test(part)) return '42';
        return '1';
    }).join(', ');
}

function filterFunctionSymbols() {
    const picker = document.getElementById('lessonFunctionPicker');
    if (!picker) return;
    const symbols = Array.isArray(window.__lessonFunctionSymbols) ? window.__lessonFunctionSymbols : [];
    const query = String(document.getElementById('lessonFunctionSearch')?.value || '').trim().toLowerCase();
    const matches = query ? symbols.filter(symbol => String(symbol.name || '').toLowerCase().includes(query) || String(symbol.purpose || '').toLowerCase().includes(query)) : symbols;
    picker.innerHTML = matches.map(symbol => `<option value="${escapeHtml(symbol.name)}">${escapeHtml(symbol.name)} — ${escapeHtml(symbol.purpose || 'SDK function')}</option>`).join('');
    if (query && matches.length) picker.value = matches[0].name;
}

async function prepareFunctionLab() {
    const picker = document.getElementById('lessonFunctionPicker');
    if (!picker) return;
    await ensureSdkSymbols();
    const callables = callableSdkSymbols().slice().sort((a, b) => String(a.name).localeCompare(String(b.name)));
    window.__lessonFunctionSymbols = callables;
    const current = picker.value || preferredFunctionSymbol(activeLesson);
    filterFunctionSymbols();
    const preferred = callables.find(symbol => symbol.name === current) || callables[0];
    if (!preferred) return;
    if ([...picker.options].some(option => option.value === preferred.name)) picker.value = preferred.name;
    const argsInput = lessonDom('lessonFunctionArgs');
    if (argsInput) argsInput.value = defaultArgsForSignature(preferred.signature);
    updateFunctionPreview();
}

function splitLessonArgs(text) {
    const parts = [];
    let current = '';
    let quote = '';
    let depth = 0;
    for (const character of String(text || '')) {
        if (quote) {
            current += character;
            if (character === quote) quote = '';
            continue;
        }
        if (character === '"' || character === "'") {
            quote = character;
            current += character;
            continue;
        }
        if ('([{'.includes(character)) depth++;
        if (')]}'.includes(character)) depth--;
        if (character === ',' && depth === 0) {
            parts.push(current.trim());
            current = '';
            continue;
        }
        current += character;
    }
    if (current.trim()) parts.push(current.trim());
    return parts;
}

function parseLessonValue(raw) {
    const value = String(raw ?? '').trim();
    if (!value) return '';
    if (/^\[[\s\S]*\]$/.test(value)) return splitLessonArgs(value.slice(1, -1)).map(parseLessonValue);
    if (/^("[\s\S]*"|'[\s\S]*')$/.test(value)) return value.slice(1, -1);
    if (value === 'true') return true;
    if (value === 'false') return false;
    if (value === 'null' || value === 'none') return null;
    if (/^-?\d+(?:\.\d+)?$/.test(value)) return Number(value);
    return value;
}

function formatLessonResult(value) {
    if (typeof value === 'string') return `"${value.replace(/"/g, '\\"')}"`;
    return JSON.stringify(value);
}

function previewFunctionResult(name, args) {
    const rawKey = String(name || '').toLowerCase();
    const key = rawKey.startsWith('lx_') ? rawKey.slice(3) : rawKey;
    const a = args[0];
    const b = args[1];
    const c = args[2];
    const asText = value => String(value ?? '');
    const asNumber = value => Number(value) || 0;
    const asList = value => Array.isArray(value) ? value : [value];
    const done = value => ({ value, note: '' });
    if (['str', 'string', 'to_str'].includes(key)) return done(asText(a));
    if (['Int', 'Int', 'Int', 'Int', 'usize', 'int'].includes(key)) return done(Math.trunc(asNumber(a)));
    if (['Float', 'Float', 'float'].includes(key)) return done(asNumber(a));
    if (key === 'bool') return done(Boolean(a));
    if (['str_len', 'len', 'string_len'].includes(key)) return done(asText(a).length);
    if (key === 'list_len') return done(asList(a).length);
    if (['str_upper', 'to_upper'].includes(key)) return done(asText(a).toUpperCase());
    if (['str_lower', 'to_lower'].includes(key)) return done(asText(a).toLowerCase());
    if (['str_trim', 'trim'].includes(key)) return done(asText(a).trim());
    if (['str_contains', 'contains'].includes(key)) return done(asText(a).includes(asText(b)));
    if (key === 'str_starts_with') return done(asText(a).startsWith(asText(b)));
    if (key === 'str_ends_with') return done(asText(a).endsWith(asText(b)));
    if (key === 'str_split') return done(asText(a).split(asText(b || ' ')));
    if (key === 'str_replace') return done(asText(a).split(asText(b)).join(asText(c)));
    if (key === 'str_join') return done(asList(a).join(asText(b || ', ')));
    if (['math_add', 'add'].includes(key)) return done(asNumber(a) + asNumber(b));
    if (['math_sub', 'sub'].includes(key)) return done(asNumber(a) - asNumber(b));
    if (['math_mul', 'mul'].includes(key)) return done(asNumber(a) * asNumber(b));
    if (['math_div', 'div'].includes(key)) return asNumber(b) === 0 ? { value: 'error: division by zero', note: 'Local preview detected a zero divisor.' } : done(asNumber(a) / asNumber(b));
    if (key === 'math_abs') return done(Math.abs(asNumber(a)));
    if (key === 'math_min') return done(Math.min(asNumber(a), asNumber(b)));
    if (key === 'math_max') return done(Math.max(asNumber(a), asNumber(b)));
    if (key === 'math_pow') return done(Math.pow(asNumber(a), asNumber(b)));
    if (key === 'math_sqrt') return done(Math.sqrt(asNumber(a)));
    if (key === 'math_floor') return done(Math.floor(asNumber(a)));
    if (key === 'math_ceil') return done(Math.ceil(asNumber(a)));
    if (key === 'math_round') return done(Math.round(asNumber(a)));
    if (key === 'list_get') return done(asList(a)[Math.trunc(asNumber(b))] ?? null);
    if (key === 'list_first') return done(asList(a)[0] ?? null);
    if (key === 'list_last') return done(asList(a)[asList(a).length - 1] ?? null);
    if (key === 'list_contains') return done(asList(a).includes(b));
    if (key === 'sum') return done(asList(a).reduce((total, item) => total + asNumber(item), 0));
    if (key === 'avg') {
        const list = asList(a);
        return done(list.length ? list.reduce((total, item) => total + asNumber(item), 0) / list.length : 0);
    }
    return { value: `${name}(${args.map(formatLessonResult).join(', ')})`, note: 'Local preview shows the call shape; use Compile for real SDK execution.' };
}

function selectedSdkSymbol() {
    const name = document.getElementById('lessonFunctionPicker')?.value || '';
    return callableSdkSymbols().find(symbol => symbol.name === name) || null;
}

function updateFunctionPreview() {
    const output = document.getElementById('lessonFunctionOutput');
    if (!output) return;
    const symbol = selectedSdkSymbol();
    const argsText = document.getElementById('lessonFunctionArgs')?.value || '';
    if (!symbol) {
        output.classList.add('error');
        output.textContent = 'No callable SDK symbol selected.';
        return;
    }
    const args = splitLessonArgs(argsText).map(parseLessonValue);
    const preview = previewFunctionResult(symbol.name, args);
    output.classList.toggle('error', String(preview.value).startsWith('error:'));
    output.textContent = `${symbol.name}(${argsText})\n${symbol.signature || ''}\n\n→ ${formatLessonResult(preview.value)}\n\n${preview.note || 'Live local preview updated.'}\n${symbol.purpose || ''}`;
}

function runFunctionPreview() {
    updateFunctionPreview();
    const output = document.getElementById('lessonFunctionOutput');
    if (output) logToConsole(`[Function Playground] ${output.textContent.split('\n')[0]}`);
}

function verifyFunctionSignature() {
    const output = document.getElementById('lessonFunctionOutput');
    const symbol = selectedSdkSymbol();
    if (!output || !symbol) return;
    const args = splitLessonArgs(lessonDom('lessonFunctionArgs')?.value || '');
    const inner = (String(symbol.signature || '').match(/\(([^)]*)\)/) || [])[1] || '';
    const expected = inner.trim() ? inner.split(',').length : 0;
    const valid = args.length === expected;
    output.classList.toggle('error', !valid);
    output.textContent = `${valid ? 'Signature OK' : 'Signature mismatch'}\n\n${symbol.name}\nExpected arguments: ${expected}\nProvided arguments: ${args.length}\n\n${symbol.signature || ''}`;
}

function insertFunctionCall() {
    const symbol = selectedSdkSymbol();
    const area = document.getElementById('lessonPlayground');
    if (!symbol || !area) return;
    const args = lessonDom('lessonFunctionArgs')?.value || '';
    area.value = `${area.value.trimEnd()}\n\nlet previewResult = ${symbol.name}(${args})\n`;
    playgroundSource = area.value;
    updateLessonLineCount(area.value);
    switchWorkbenchTab('code');
    setPlaygroundStatus('Function call inserted');
    logToConsole(`[Function Playground] Inserted ${symbol.name}(${args}) into the editable playground.`);
}

const WIDGET_LAB_PRESETS = ['Button', 'TextField', 'Card', 'ListView', 'AppBar', 'Icon', 'Checkbox', 'Slider', 'ProgressIndicator', 'Chip', 'Badge', 'NavigationBar'];

function widgetControlSlug(name) {
    return String(name || '').replace(/[^A-Za-z0-9_]/g, '_');
}

function widgetAttr(value) {
    return String(value ?? '').replace(/&/g, '&amp;').replace(/</g, '&lt;').replace(/>/g, '&gt;').replace(/"/g, '&quot;');
}

function widgetCatalogWidgets() {
    return Array.isArray(window.LUMEX_WIDGET_CATALOG?.widgets) ? window.LUMEX_WIDGET_CATALOG.widgets : [];
}

function widgetOptionMarkup(widget) {
    return `<option value="${widgetAttr(widget.name)}">${escapeHtml(widget.name)} · ${escapeHtml(widget.family || widget.library || 'widget')}</option>`;
}

function filterLessonWidgetCatalog() {
    const picker = lessonDom('lessonWidgetCatalogPicker');
    if (!picker) return;
    const query = String(lessonDom('lessonWidgetCatalogSearch')?.value || '').trim().toLowerCase();
    const widgets = widgetCatalogWidgets().filter(widget => !query || String(widget.name).toLowerCase().includes(query) || String(widget.family || '').toLowerCase().includes(query) || String(widget.library || '').toLowerCase().includes(query));
    picker.innerHTML = widgets.map(widgetOptionMarkup).join('');
    if (widgets.length && !widgets.some(widget => widget.name === selectedWidgetSpec()?.name)) picker.value = widgets[0].name;
}

function selectLessonWidget(name) {
    if (!name) return;
    if (focusedLab) focusedLab.widget = name;
    applyLessonWidget(name);
}

function buildWidgetCatalogOptions() {
    const catalog = window.LUMEX_WIDGET_CATALOG || {};
    const colors = [];
    (catalog.materialColors?.colors || []).forEach(color => colors.push(`Colors.${color.name}`));
    (catalog.materialColors?.swatches || []).forEach(swatch => {
        colors.push(`Colors.${swatch.name}`);
        swatch.shades.forEach(shade => colors.push(`Colors.${shade.name}`));
    });
    widgetColorTokens = [...new Set(colors)];
    if (!widgetColorTokens.includes('Colors.indigo')) widgetColorTokens.unshift('Colors.indigo');
    widgetIconOptions = (catalog.materialIcons?.icons || []).map(icon => icon.lumexConstant).filter(Boolean);
    window.__lessonWidgetIcons = catalog.materialIcons?.icons || [];
}

function widgetDefaultValue(property) {
    const name = String(property?.name || '');
    const type = String(property?.valueType || '');
    if (property?.defaultValue !== null && property?.defaultValue !== undefined) return String(property.defaultValue);
    if (type === 'color') return 'Colors.indigo';
    if (type === 'bool') return property?.required ? 'true' : 'false';
    if (/icon/i.test(name)) return 'Icons.home';
    if (/^(Int|Float|duration)$/.test(type)) return /value|count|itemExtent/.test(name) ? '68' : '0';
    if (type === 'widgetList') return 'Text';
    if (type === 'widget') return /child|avatar|leading|trailing|label/.test(name) ? 'Icon' : 'Text';
    if (/align/i.test(name)) return 'center';
    if (/direction/i.test(name)) return 'horizontal';
    if (/title|label|text|data|hint/i.test(name)) return 'Hello Lumex';
    return 'default';
}

function widgetEnumChoices(property) {
    const values = Array.isArray(property?.enumValues) ? property.enumValues.map(String).filter(Boolean) : [];
    if (values.length) return values;
    const name = String(property?.name || '');
    if (/align/i.test(name)) return ['start', 'center', 'end', 'left', 'right', 'justify'];
    if (/direction/i.test(name)) return ['horizontal', 'vertical'];
    if (/mainAxisAlignment/i.test(name)) return ['start', 'center', 'end', 'spaceBetween', 'spaceAround', 'spaceEvenly'];
    if (/crossAxisAlignment/i.test(name)) return ['start', 'center', 'end', 'stretch', 'baseline'];
    if (/physics/i.test(name)) return ['always', 'never', 'clamped'];
    if (/behavior/i.test(name)) return ['always', 'deferUntilFrameEnd', 'onDragHandle'];
    return ['default', 'primary', 'secondary', 'compact', 'regular'];
}

function widgetEventExpression(name, choice) {
    const event = String(name || '');
    if (!choice) return 'null';
    const lumexName = event.replace(/([a-z0-9])([A-Z])/g, '$1_$2').replace(/^on[A-Z]/, match => `on_${match[2].toLowerCase()}`).replace(/([A-Z])/g, character => `_${character.toLowerCase()}`).replace(/_+/g, '_').toLowerCase();
    const escaped = event.replace(/"/g, '\\"');
    if (choice === 'payload') return `(value) => { print("${escaped} " + value) }`;
    return `() => { print("${escaped} fired") }`;
}

function widgetControlMarkup(kind, entry) {
    const name = String(entry.name || '');
    const slug = widgetControlSlug(name);
    const type = String(entry.valueType || '');
    const label = escapeHtml(name);
    const attr = `data-widget-${kind}="${widgetAttr(slug)}" data-widget-name="${widgetAttr(name)}"`;
    let control = '';
    if (kind === 'event') {
        const selected = widgetEventState[name] || (entry.required ? 'log' : '');
        control = `<select ${attr}><option value=""${selected === '' ? ' selected' : ''}>null · disabled</option><option value="log"${selected === 'log' ? ' selected' : ''}>${escapeHtml(widgetEventExpression(name, 'log'))}</option><option value="payload"${selected === 'payload' ? ' selected' : ''}>${escapeHtml(widgetEventExpression(name, 'payload'))}</option></select>`;
    } else if (type === 'color') {
        const value = widgetDefaultValue(entry);
        control = `<select ${attr}>${widgetColorTokens.map(token => `<option value="${widgetAttr(token)}"${token === value ? ' selected' : ''}>${escapeHtml(token)}</option>`).join('')}</select>`;
    } else if (type === 'bool') {
        const value = widgetDefaultValue(entry) === 'true';
        control = `<select ${attr}><option value="true"${value ? ' selected' : ''}>true</option><option value="false"${!value ? ' selected' : ''}>false</option></select>`;
    } else if (type === 'number' || /^(Int|Float|duration)$/.test(type)) {
        control = `<input ${attr} type="number" step="any" value="${widgetAttr(widgetDefaultValue(entry))}">`;
    } else if (/icon/i.test(name)) {
        const value = widgetDefaultValue(entry);
        control = `<select ${attr}>${widgetIconOptions.map(icon => `<option value="${widgetAttr(icon)}"${icon === value ? ' selected' : ''}>${escapeHtml(icon)}</option>`).join('')}</select>`;
    } else if (type === 'enum') {
        const value = widgetDefaultValue(entry);
        control = `<select ${attr}>${widgetEnumChoices(entry).map(choice => `<option value="${widgetAttr(choice)}"${choice === value ? ' selected' : ''}>${escapeHtml(choice)}</option>`).join('')}</select>`;
    } else {
        control = `<input ${attr} type="text" value="${widgetAttr(widgetDefaultValue(entry))}">`;
    }
    return `<div><label>${label}${entry.required ? ' *' : ''}</label>${control}</div>`;
}

function renderWidgetControls(spec) {
    const title = lessonDom('lessonWidgetTitle');
    const notice = lessonDom('lessonWidgetNotice');
    const propertyHost = lessonDom('lessonWidgetProperties');
    const eventHost = lessonDom('lessonWidgetEvents');
    if (!propertyHost || !eventHost) return;
    const name = String(spec?.lumexCall || spec?.name || 'Widget');
    if (title) title.textContent = `UI widget lab · ${name}`;
    if (notice) notice.textContent = String(spec?.description || `The ${name} widget is loaded from the Lumex UI catalog.`);
    const properties = Array.isArray(spec?.properties) ? spec.properties : [];
    const events = Array.isArray(spec?.events) ? spec.events : [];
    propertyHost.innerHTML = properties.length ? properties.map(property => widgetControlMarkup('property', property)).join('') : '<span class="text-slate-500 text-xs">This widget has no configurable properties.</span>';
    eventHost.innerHTML = events.length ? events.map(event => widgetControlMarkup('event', event)).join('') : '<span class="text-slate-500 text-xs">This widget has no events.</span>';
    propertyHost.querySelectorAll('[data-widget-property]').forEach(control => {
        const handler = () => {
            widgetPropertyState[control.dataset.widgetName] = control.value;
            widgetSourceDirty = false;
            updateWidgetPreview();
        };
        control.addEventListener('input', handler);
        control.addEventListener('change', handler);
    });
    eventHost.querySelectorAll('[data-widget-event]').forEach(control => {
        control.addEventListener('change', () => {
            widgetEventState[control.dataset.widgetName] = control.value;
            widgetSourceDirty = false;
            updateWidgetPreview();
        });
    });
}

function collectWidgetControls() {
    const properties = {};
    const events = {};
    document.querySelectorAll('#lessonWidgetProperties [data-widget-property]').forEach(control => {
        properties[control.dataset.widgetName] = control.value;
    });
    document.querySelectorAll('#lessonWidgetEvents [data-widget-event]').forEach(control => {
        events[control.dataset.widgetName] = control.value;
    });
    return { properties, events };
}

function applyLessonWidget(name) {
    const spec = widgetCatalogWidgets().find(widget => widget.name === name || widget.lumexCall === name);
    if (!spec) return;
    const lessonKey = `${activeLesson?.id || ''}:${spec.name}`;
    widgetLabSpec = spec;
    if (widgetLabLessonId !== lessonKey) {
        widgetPropertyState = {};
        widgetEventState = {};
        (spec.properties || []).forEach(property => { widgetPropertyState[property.name] = widgetDefaultValue(property); });
        (spec.events || []).forEach(event => { widgetEventState[event.name] = 'log'; });
        widgetLabLessonId = lessonKey;
        renderWidgetControls(spec);
    }
    const picker = lessonDom('lessonWidgetPicker');
    const catalogPicker = lessonDom('lessonWidgetCatalogPicker');
    const color = lessonDom('lessonWidgetColor');
    const icon = lessonDom('lessonWidgetIcon');
    if (picker) picker.value = spec.name;
    if (catalogPicker) catalogPicker.value = spec.name;
    if (color) color.value = 'Colors.indigo';
    if (icon) icon.value = 'Icons.home';
    widgetSourceDirty = false;
    updateWidgetPreview();
}

async function prepareWidgetLab() {
    if (!widgetLabReady) {
        buildWidgetCatalogOptions();
        const widgets = widgetCatalogWidgets();
        const ordered = WIDGET_LAB_PRESETS.map(name => widgets.find(widget => widget.name === name || widget.lumexCall === name)).filter(Boolean);
        widgets.forEach(widget => { if (!ordered.includes(widget)) ordered.push(widget); });
        const picker = lessonDom('lessonWidgetPicker');
        const catalogPicker = lessonDom('lessonWidgetCatalogPicker');
        const colorPicker = lessonDom('lessonWidgetColor');
        const backgroundPicker = lessonDom('lessonWidgetBackground');
        const optionMarkup = ordered.map(widgetOptionMarkup).join('');
        if (picker) picker.innerHTML = optionMarkup;
        if (catalogPicker) catalogPicker.innerHTML = optionMarkup;
        if (colorPicker) colorPicker.innerHTML = widgetColorTokens.map(token => `<option value="${widgetAttr(token)}"${token === 'Colors.indigo' ? ' selected' : ''}>${escapeHtml(token)}</option>`).join('');
        if (backgroundPicker) backgroundPicker.innerHTML = `<option value="none">Default surface</option>` + widgetColorTokens.map(token => `<option value="${widgetAttr(token)}">${escapeHtml(token)}</option>`).join('');
        filterWidgetIcons();
        const iconPicker = lessonDom('lessonWidgetIcon');
        if (iconPicker) iconPicker.value = 'Icons.home';
        widgetLabReady = true;
    }
    applyLessonWidget(widgetNameForLesson(activeLesson) || focusedLab.widget || 'Button');
}

function filterWidgetIcons() {
    const iconPicker = document.getElementById('lessonWidgetIcon');
    if (!iconPicker) return;
    const icons = Array.isArray(window.__lessonWidgetIcons) ? window.__lessonWidgetIcons : [];
    const query = String(document.getElementById('lessonWidgetIconSearch')?.value || '').trim().toLowerCase();
    const matches = query ? icons.filter(icon => String(icon.lumexConstant || '').toLowerCase().includes(query) || String(icon.iconName || '').toLowerCase().includes(query)) : icons;
    iconPicker.innerHTML = `<option value="">No icon</option>` + matches.map(icon => `<option value="${widgetAttr(icon.lumexConstant)}">${escapeHtml(icon.lumexConstant)}</option>`).join('');
    if (query && matches.length) iconPicker.value = matches[0].lumexConstant;
}

function widgetColorCss(value) {
    const token = String(value || '');
    if (token.startsWith('#')) return token;
    const catalog = window.LUMEX_WIDGET_CATALOG || {};
    const key = token.replace(/^Colors\./, '');
    for (const color of catalog.materialColors?.colors || []) if (color.name === key || color.lumexConstant === token) return color.hex;
    for (const swatch of catalog.materialColors?.swatches || []) {
        if (swatch.name === key || swatch.lumexConstant === token) return swatch.baseHex;
        const shade = swatch.shades.find(item => item.name === key || item.lumexConstant === token);
        if (shade) return shade.hex;
    }
    return '#6366f1';
}

function widgetFamilyName(name, spec) {
    if (/^(AppBar|NavigationBar|Tabs|TabBar|Drawer|BottomAppBar|NavRail)/.test(name)) return 'navigation';
    if (/Button|Btn/.test(name)) return 'button';
    if (/TextField|Input|Picker|SearchBar/.test(name)) return 'input';
    if (/Checkbox|Switch/.test(name)) return 'checkbox';
    if (/Slider/.test(name)) return 'slider';
    if (/Icon$/.test(name)) return 'icon';
    if (/Progress/.test(name)) return 'progress';
    if (/ListView|GridView|ListTile|DataTable/.test(name)) return 'list';
    if (/Dialog|AlertDialog|BottomSheet/.test(name)) return 'dialog';
    if (/Chip|FilterChip|ChoiceChip|ActionChip|InputChip/.test(name)) return 'chip';
    if (/Badge/.test(name)) return 'badge';
    if (/GestureDetector|InkWell|MouseRegion/.test(name)) return 'gesture';
    if (/CustomPaint|ShaderMask|Canvas|ImageFilter/.test(name)) return 'canvas';
    if (/Theme|ThemeData/.test(name)) return 'theme';
    if (/^(Text|RichText|SelectableText|DefaultTextStyle)$/.test(name)) return 'text';
    if (/^(Column|Row|Wrap|Flex|Stack|Container|Padding|Align|Center|SizedBox)$/.test(name)) return 'layout';
    if (/^(Scaffold|CupertinoPageScaffold|CupertinoTabScaffold)$/.test(name)) return 'scaffold';
    return String(spec?.family || spec?.category || 'display').toLowerCase();
}

let widgetSourceDirty = false;
let widgetCompileTimer = null;

function widgetPreviewOptions() {
    const collected = collectWidgetControls();
    const properties = Object.keys(widgetPropertyState).length ? widgetPropertyState : collected.properties;
    const events = Object.keys(widgetEventState).length ? widgetEventState : collected.events;
    const pickerName = widgetLabSpec?.name || lessonDom('lessonWidgetPicker')?.value || 'Button';
    const spec = widgetCatalogWidgets().find(widget => widget.name === pickerName || widget.lumexCall === pickerName) || widgetLabSpec || widgetCatalogWidgets()[0];
    const name = String(spec?.name || pickerName || 'Button');
    const textValue = ['data', 'text', 'label', 'title', 'name'].map(key => properties[key]).find(value => String(value || '').trim() && value !== 'default');
    const label = String(textValue || lessonDom('lessonWidgetLabel')?.value || 'Hello Lumex');
    const colorToken = ['color', 'activeColor', 'backgroundColor', 'foregroundColor', 'accentColor', 'selectedColor', 'indicatorColor'].map(key => properties[key]).find(value => /^Colors\./.test(String(value || ''))) || lessonDom('lessonWidgetColor')?.value || 'Colors.indigo';
    const backgroundToken = ['background', 'surfaceColor', 'cardColor', 'canvasColor'].map(key => properties[key]).find(value => /^Colors\./.test(String(value || ''))) || lessonDom('lessonWidgetBackground')?.value || 'none';
    const iconConstant = properties.icon || lessonDom('lessonWidgetIcon')?.value || '';
    const numberValue = (keys, fallback) => {
        for (const key of keys) {
            if (properties[key] !== undefined && Number.isFinite(Number(properties[key]))) return Number(properties[key]);
        }
        return fallback;
    };
    const align = properties.alignment || properties.textAlign || properties.align || lessonDom('lessonWidgetAlign')?.value || 'center';
    const disabled = properties.disabled === 'true' || properties.disabled === true || Boolean(lessonDom('lessonWidgetDisabled')?.checked);
    return {
        name,
        spec,
        label,
        colorToken,
        color: widgetColorCss(colorToken),
        backgroundToken,
        background: backgroundToken === 'none' ? '' : widgetColorCss(backgroundToken),
        iconConstant,
        size: lessonDom('lessonWidgetSize')?.value || 'md',
        radius: numberValue(['borderRadius', 'radius'], Number(lessonDom('lessonWidgetRadius')?.value || 18)),
        padding: numberValue(['padding'], Number(lessonDom('lessonWidgetPadding')?.value || 16)),
        font: numberValue(['fontSize', 'font'], Number(lessonDom('lessonWidgetFont')?.value || 14)),
        elevation: numberValue(['elevation'], Number(lessonDom('lessonWidgetElevation')?.value || 14)),
        align,
        disabled,
        properties,
        events,
        family: widgetFamilyName(name, spec)
    };
}

function widgetLiteral(value) {
    const text = String(value ?? '');
    if (/^(Colors|Icons)\.[A-Za-z0-9_.]+$/.test(text) || /^(true|false|-?\d+(\.\d+)?)$/.test(text)) return text;
    return `"${text.replace(/\\/g, '\\\\').replace(/"/g, '\\"')}"`;
}

function lumexEventName(name) {
    return String(name || '')
        .replace(/([a-z0-9])([A-Z])/g, '$1_$2')
        .replace(/([A-Z])/g, character => `_${character.toLowerCase()}`)
        .replace(/_+/g, '_')
        .replace(/^_/, '')
        .toLowerCase();
}

function generatedWidgetSource(options) {
    const rawCall = String(options.spec?.lumexCall || options.name || 'Button');
    const call = rawCall.replace(/[^A-Za-z0-9_]/g, '') || 'Button';
    const safeLabel = String(options.label || 'Hello Lumex').replace(/\\/g, '\\\\').replace(/"/g, '\\"');
    const argument = options.family === 'icon' ? widgetLiteral(options.iconConstant || 'Icons.home') : `"${safeLabel}"`;
    const properties = Object.entries(options.properties || {});
    const events = Object.entries(options.events || {});
    return [
        'fn main() -> Void {',
        `    // ${call} with all properties and events:`,
        `    // ${call}(`,
        ...properties.map(([name, value]) => `    //     ${name}: ${widgetLiteral(value)}`),
        ...events.map(([name, choice]) => `    //     ${lumexEventName(name)}: ${widgetEventExpression(name, choice)}`),
        '    // )',
        `    ${call}(${argument})`,
        '}'
    ].join('\n');
}

function resetWidgetSource() {
    const area = lessonDom('lessonWidgetSource');
    if (!area) return;
    const options = widgetPreviewOptions();
    area.value = generatedWidgetSource(options);
    widgetSourceDirty = false;
    updateWidgetPreview();
}

function parseWidgetDescriptors(output) {
    return [...String(output || '').matchAll(/<([A-Za-z_][\w:.-]*)([^>]*?)\/?\s*>/g)]
        .filter(match => !match[1].startsWith('/'))
        .map(match => {
            const attributes = {};
            for (const attr of match[2].matchAll(/([\w:-]+)\s*=\s*"([^"]*)"/g)) attributes[attr[1]] = attr[2];
            return { tag: match[1], attrs: attributes };
        });
}

function createWidgetElement(tag, className, text) {
    const element = document.createElement(tag);
    if (className) element.className = className;
    if (text !== undefined) element.textContent = String(text);
    return element;
}

function styleWidgetElement(element, options, useBackground) {
    if (!element) return element;
    const properties = options.properties || {};
    element.style.borderRadius = `${options.radius}px`;
    element.style.padding = `${options.padding}px`;
    element.style.fontSize = `${options.font}px`;
    element.style.boxShadow = options.elevation ? `0 ${Math.ceil(options.elevation / 2)}px ${options.elevation}px rgba(0,0,0,0.35)` : 'none';
    element.style.borderColor = String(properties.borderColor || properties.color || options.color || '').startsWith('Colors.') ? widgetColorCss(properties.borderColor || properties.color || options.color) : '';
    const foreground = properties.foregroundColor || properties.textColor || properties.contentColor;
    if (/^Colors\./.test(String(foreground || ''))) element.style.color = widgetColorCss(foreground);
    const textAlign = properties.textAlign || properties.alignment || properties.align;
    if (['start', 'left', 'center', 'right', 'end', 'justify'].includes(String(textAlign))) element.style.textAlign = textAlign === 'start' ? 'left' : textAlign === 'end' ? 'right' : textAlign;
    if (properties.fontWeight) element.style.fontWeight = String(properties.fontWeight);
    if (properties.opacity !== undefined && Number.isFinite(Number(properties.opacity))) element.style.opacity = String(Number(properties.opacity));
    const width = Number(properties.width);
    const height = Number(properties.height);
    if (Number.isFinite(width) && width > 0) element.style.width = `${width}px`;
    if (Number.isFinite(height) && height > 0) element.style.height = `${height}px`;
    if (options.disabled) {
        element.style.opacity = '0.45';
        if ('disabled' in element) element.disabled = true;
    }
    if (useBackground && options.background) element.style.backgroundColor = options.background;
    return element;
}

function emitWidgetEvent(options, eventName, detail = '') {
    const events = options.events || {};
    const key = Object.keys(events).find(name => lumexEventName(name) === eventName || String(name).toLowerCase() === String(eventName).toLowerCase());
    if (!key || !events[key]) return;
    const expression = widgetEventExpression(key, events[key]);
    setPlaygroundStatus(`${lumexEventName(key)} → ${expression}`);
    const output = lessonDom('lessonWidgetCompilerOutput');
    if (output) output.textContent = `${lumexEventName(key)}(${detail})\n${expression}`;
}

function renderWidgetNode(descriptor, options) {
    const wrapper = createWidgetElement('div', 'widget-render-row');
    wrapper.dataset.lumexWidget = descriptor.tag;
    wrapper.dataset.lumexCompiled = 'true';
    wrapper.style.justifyContent = options.align === 'start' ? 'flex-start' : options.align === 'end' ? 'flex-end' : 'center';
    const spec = widgetCatalogWidgets().find(widget => widget.name === descriptor.tag || widget.lumexCall === descriptor.tag) || options.spec;
    const family = widgetFamilyName(descriptor.tag, spec);
    const label = descriptor.attrs.label || options.label;
    const padding = options.size === 'sm' ? 'px-3 py-2 text-[10px]' : options.size === 'lg' ? 'px-6 py-3 text-sm' : 'px-4 py-2.5 text-xs';
    const iconValue = ['icon', 'iconData', 'leadingIcon', 'trailingIcon'].map(key => options.properties?.[key]).find(value => /^Icons\./.test(String(value || ''))) || options.iconConstant;
    if (iconValue && family !== 'icon') wrapper.appendChild(createWidgetElement('span', 'widget-icon-badge', iconValue));
    if (family === 'button') {
        const button = styleWidgetElement(createWidgetElement('button', `rounded-xl ${padding} font-bold text-white shadow-lg transition transform hover:-translate-y-0.5`, label), options, true);
        button.type = 'button';
        button.style.backgroundColor = options.background || options.color;
        button.disabled = options.disabled;
        button.addEventListener('click', () => {
            emitWidgetEvent(options, 'on_tap', 'tap');
            button.textContent = `${label} tapped`;
            setTimeout(() => { button.textContent = label; }, 700);
        });
        wrapper.appendChild(button);
    } else if (family === 'input') {
        const input = styleWidgetElement(createWidgetElement('input', `w-full rounded-xl ${padding} border border-slate-600 bg-slate-950 text-slate-100 outline-none focus:border-indigo-400`), options, true);
        input.type = 'text';
        input.value = label;
        input.placeholder = label;
        input.disabled = options.disabled;
        input.addEventListener('change', () => emitWidgetEvent(options, 'on_changed', input.value));
        input.addEventListener('input', () => emitWidgetEvent(options, 'on_changed', input.value));
        wrapper.appendChild(input);
    } else if (family === 'checkbox') {
        const check = styleWidgetElement(createWidgetElement('label', `inline-flex items-center gap-2 rounded-xl ${padding} border border-slate-700 bg-slate-950 text-slate-200 cursor-pointer`), options, true);
        const input = createWidgetElement('input');
        input.type = 'checkbox';
        input.checked = !options.disabled;
        input.disabled = options.disabled;
        input.style.accentColor = options.color;
        input.addEventListener('change', () => emitWidgetEvent(options, 'on_changed', String(input.checked)));
        check.append(input, createWidgetElement('span', '', label));
        wrapper.appendChild(check);
    } else if (family === 'slider') {
        const sliderWrap = styleWidgetElement(createWidgetElement('div', 'w-full max-w-xs'), options, false);
        const readout = createWidgetElement('div', 'flex justify-between text-[9px] text-slate-400 mb-1', label);
        const value = createWidgetElement('span', 'text-indigo-300 font-bold', String(options.properties?.value || '68'));
        readout.appendChild(value);
        const input = createWidgetElement('input', 'w-full');
        input.type = 'range';
        input.value = String(options.properties?.value || '68');
        input.disabled = options.disabled;
        input.style.accentColor = options.color;
        input.addEventListener('input', () => {
            value.textContent = input.value;
            emitWidgetEvent(options, 'on_changed', input.value);
        });
        sliderWrap.append(readout, input);
        wrapper.appendChild(sliderWrap);
    } else if (family === 'progress') {
        const progressWrap = styleWidgetElement(createWidgetElement('div', 'w-full max-w-xs'), options, false);
        progressWrap.appendChild(createWidgetElement('div', 'text-[10px] text-slate-300 mb-2', label));
        const track = createWidgetElement('div', 'h-3 rounded-full bg-slate-800 overflow-hidden border border-slate-700');
        const fill = createWidgetElement('div', 'h-full rounded-full transition-all');
        fill.style.width = options.disabled ? '18%' : '68%';
        fill.style.backgroundColor = options.color;
        track.appendChild(fill);
        progressWrap.appendChild(track);
        wrapper.appendChild(progressWrap);
    } else if (family === 'icon') {
        const icon = (window.LUMEX_WIDGET_CATALOG?.materialIcons?.icons || []).find(item => item.lumexConstant === options.iconConstant);
        const glyph = createWidgetElement('span', icon && icon.style !== 'filled' ? `lumex-material-icon lumex-material-icon-${icon.style}` : 'lumex-material-icon', icon?.iconName || String(options.iconConstant || label).replace(/^Icons\./, ''));
        glyph.style.color = options.color;
        glyph.style.fontSize = `${options.font * (options.size === 'lg' ? 2.6 : options.size === 'sm' ? 1.5 : 2)}px`;
        glyph.title = String(options.iconConstant || label);
        wrapper.appendChild(glyph);
    } else if (family === 'text') {
        const text = styleWidgetElement(createWidgetElement('div', `w-full max-w-sm rounded-xl ${padding} font-semibold text-slate-100`, label), options, true);
        text.style.borderLeft = `3px solid ${options.color}`;
        wrapper.appendChild(text);
    } else if (family === 'theme') {
        const swatches = widgetColorTokens.length ? widgetColorTokens.slice(0, 16) : ['Colors.indigo', 'Colors.red', 'Colors.green', 'Colors.amber'];
        const grid = createWidgetElement('div', 'grid grid-cols-4 gap-2 w-full max-w-sm');
        swatches.forEach(token => {
            const swatch = createWidgetElement('button', 'h-10 rounded-lg border border-slate-700', '');
            swatch.type = 'button';
            swatch.title = token;
            swatch.style.backgroundColor = widgetColorCss(token);
            swatch.addEventListener('click', () => emitWidgetEvent(options, 'on_tap', token));
            grid.appendChild(swatch);
        });
        wrapper.appendChild(grid);
    } else if (family === 'canvas') {
        const canvas = styleWidgetElement(createWidgetElement('div', `w-full max-w-sm h-28 rounded-xl ${padding} border border-slate-700 text-slate-100 font-bold`), options, false);
        canvas.style.background = `linear-gradient(135deg, ${options.color}, ${options.background || '#020617'})`;
        canvas.textContent = label;
        wrapper.appendChild(canvas);
    } else if (family === 'gesture') {
        const gesture = styleWidgetElement(createWidgetElement('button', `w-full max-w-sm rounded-xl ${padding} border text-slate-100 font-bold`, label), options, true);
        gesture.type = 'button';
        gesture.style.borderColor = options.color;
        gesture.addEventListener('click', () => emitWidgetEvent(options, 'on_tap', 'gesture'));
        wrapper.appendChild(gesture);
    } else if (family === 'dialog') {
        const dialog = styleWidgetElement(createWidgetElement('div', `w-full max-w-sm rounded-xl ${padding} border bg-slate-950/95 text-slate-100 shadow-2xl`), options, true);
        dialog.style.borderColor = options.color;
        dialog.appendChild(createWidgetElement('div', 'text-xs font-bold mb-2', label));
        const actions = createWidgetElement('div', 'flex gap-2');
        ['Cancel', 'Confirm'].forEach(action => {
            const button = createWidgetElement('button', 'flex-1 rounded-lg border border-slate-700 px-3 py-1.5 text-[10px]', action);
            button.type = 'button';
            button.addEventListener('click', () => emitWidgetEvent(options, 'on_tap', action));
            actions.appendChild(button);
        });
        dialog.appendChild(actions);
        wrapper.appendChild(dialog);
    } else if (family === 'chip' || family === 'badge') {
        const chip = styleWidgetElement(createWidgetElement('button', `inline-flex items-center rounded-full ${padding} font-bold text-slate-950`, label), options, true);
        chip.type = 'button';
        chip.style.backgroundColor = options.background || options.color;
        chip.addEventListener('click', () => emitWidgetEvent(options, 'on_tap', label));
        wrapper.appendChild(chip);
    } else if (family === 'scaffold') {
        const screen = createWidgetElement('div', 'w-full max-w-sm rounded-xl border border-slate-700 bg-slate-950/90 overflow-hidden');
        const bar = createWidgetElement('div', 'flex items-center justify-between px-4 py-2.5 text-xs font-bold text-indigo-100', label);
        bar.style.backgroundColor = options.color;
        const body = styleWidgetElement(createWidgetElement('div', `min-h-16 ${padding} text-[10px] text-slate-300`, `${descriptor.tag} body`), options, false);
        screen.append(bar, body);
        screen.addEventListener('click', () => emitWidgetEvent(options, 'on_tap', 'screen'));
        wrapper.appendChild(screen);
    } else if (family === 'navigation' || family === 'tab') {
        const bar = createWidgetElement('div', 'w-full rounded-xl border border-slate-700 bg-slate-950/90 overflow-hidden');
        const head = createWidgetElement('div', 'flex items-center justify-between gap-3 px-4 py-2.5 border-b border-slate-800');
        head.appendChild(createWidgetElement('span', 'text-xs font-bold text-indigo-200', label));
        head.appendChild(createWidgetElement('span', 'text-[9px] text-slate-500', descriptor.tag));
        const tabs = createWidgetElement('div', 'flex gap-3 px-4 py-2 text-[10px] text-slate-400');
        ['Home', 'Search', 'Profile'].forEach((item, index) => {
            const tab = createWidgetElement('button', index === 0 ? 'font-bold' : '', item);
            tab.type = 'button';
            if (index === 0) tab.style.color = options.color;
            tab.addEventListener('click', () => emitWidgetEvent(options, 'on_destination_selected', String(index)));
            tabs.appendChild(tab);
        });
        bar.append(head, tabs);
        wrapper.appendChild(bar);
    } else if (family === 'list') {
        const list = createWidgetElement('div', 'w-full max-w-sm rounded-xl border border-slate-700 bg-slate-950/80 divide-y divide-slate-800 overflow-hidden');
        String(label).split(',').slice(0, 4).forEach((item, index) => {
            const row = createWidgetElement('div', 'flex items-center gap-3 px-4 py-2.5 text-xs text-slate-200');
            const dot = createWidgetElement('span', 'w-2 h-2 rounded-full');
            dot.style.backgroundColor = options.color;
            row.append(dot, createWidgetElement('span', '', item.trim() || `${descriptor.tag} item ${index + 1}`));
            row.addEventListener('click', () => emitWidgetEvent(options, 'on_tap', String(index)));
            list.appendChild(row);
        });
        wrapper.appendChild(list);
    } else if (family === 'layout') {
        const box = styleWidgetElement(createWidgetElement('div', `w-full max-w-sm rounded-xl ${padding} border border-dashed text-slate-100`), options, true);
        box.style.borderColor = options.color;
        box.appendChild(createWidgetElement('div', 'text-xs font-bold', label));
        box.appendChild(createWidgetElement('div', 'text-[9px] text-slate-400 mt-1', descriptor.tag));
        box.addEventListener('click', () => emitWidgetEvent(options, 'on_tap', 'layout'));
        wrapper.appendChild(box);
    } else {
        const card = styleWidgetElement(createWidgetElement('div', `w-full max-w-sm rounded-xl ${padding} border bg-slate-950/85 text-slate-100 shadow-lg`), options, true);
        card.style.borderColor = options.color;
        card.appendChild(createWidgetElement('div', 'text-xs font-bold', label));
        card.appendChild(createWidgetElement('div', 'text-[9px] text-slate-500 mt-1', `${descriptor.tag} · ${spec?.library || 'lumex'} · ${spec?.parent || 'root'}`));
        card.addEventListener('click', () => emitWidgetEvent(options, 'on_tap', descriptor.tag));
        wrapper.appendChild(card);
    }
    return wrapper;
}

function renderWidgetState(options) {
    const host = lessonDom('lessonWidgetState');
    if (!host) return;
    const properties = Object.entries(options.properties || {});
    const events = Object.entries(options.events || {});
    const propertyGroup = createWidgetElement('div', 'widget-state-group');
    properties.forEach(([name, value]) => {
        const chip = createWidgetElement('span', 'widget-state-chip');
        chip.append(createWidgetElement('b', '', name), createWidgetElement('span', '', String(value ?? '')));
        propertyGroup.appendChild(chip);
    });
    const eventGroup = createWidgetElement('div', 'widget-state-group');
    events.forEach(([name, choice]) => {
        const chip = createWidgetElement('button', 'widget-state-chip event');
        chip.type = 'button';
        const eventName = lumexEventName(name);
        chip.dataset.lumexEvent = eventName;
        chip.append(createWidgetElement('b', '', eventName), createWidgetElement('span', '', widgetEventExpression(name, choice) || 'null'));
        chip.addEventListener('click', () => emitWidgetEvent(options, eventName, name));
        eventGroup.appendChild(chip);
    });
    host.replaceChildren(
        createWidgetElement('div', 'widget-state-title', 'Live values · change any control above'),
        createWidgetElement('div', 'widget-state-label', `Properties (${properties.length})`),
        propertyGroup,
        createWidgetElement('div', 'widget-state-label', `Events (${events.length}) · click a chip to fire`),
        eventGroup
    );
}

function renderCompiledWidgets(descriptors, options, meta) {
    const stage = lessonDom('lessonWidgetPreview');
    const metaEl = lessonDom('lessonWidgetMeta');
    if (!stage || !metaEl) return;
    const frame = createWidgetElement('div', 'widget-render-frame');
    const status = createWidgetElement('div', 'widget-render-status');
    const left = createWidgetElement('span', meta?.compiled ? 'compiled' : '', meta?.compiled ? 'COMPILED BY LUMEX' : 'LOCAL PREVIEW');
    const right = createWidgetElement('span', '', descriptors.map(item => `<${item.tag} />`).join(' '));
    status.append(left, right);
    const body = createWidgetElement('div', 'widget-render-body');
    descriptors.slice(0, 6).forEach(descriptor => body.appendChild(renderWidgetNode(descriptor, options)));
    if (!descriptors.length) body.appendChild(createWidgetElement('span', 'text-slate-500 text-xs', 'No widget descriptors returned by the compiler.'));
    frame.append(status, body);
    stage.replaceChildren(frame);
    metaEl.innerHTML = [
        `<span>${escapeHtml(options.name)}</span>`,
        `<span>${escapeHtml(options.family)}</span>`,
        `<span>${escapeHtml(options.spec?.library || 'lumex')}</span>`,
        `<span>${escapeHtml(options.size)}</span>`,
        `<span>${escapeHtml(options.backgroundToken)}</span>`,
        `<span>${escapeHtml(`${options.radius}px radius · ${options.padding}px padding · ${options.font}px font`)}</span>`,
        `<span>${escapeHtml(options.disabled ? 'disabled' : 'enabled')}</span>`,
        `<span>${escapeHtml(`${Object.keys(options.properties || {}).length} properties · ${Object.keys(options.events || {}).length} events`)}</span>`,
        `<span>${escapeHtml(meta?.note || 'interactive preview')}</span>`
    ].join('');
    renderWidgetState(options);
}

async function compileWidgetPreview() {
    const area = lessonDom('lessonWidgetSource');
    const output = lessonDom('lessonWidgetCompilerOutput');
    const options = widgetPreviewOptions();
    const code = String(area?.value || '').trim() || generatedWidgetSource(options);
    if (area && !area.value) area.value = code;
    if (output) {
        output.classList.remove('error');
        output.textContent = 'Compiling with the Lumex Rust SDK...';
    }
    const target = lessonDom('targetSelect')?.value || 'native';
    try {
        const response = await fetch('/api/compile', {
            method: 'POST',
            headers: { 'Content-Type': 'application/json' },
            body: JSON.stringify({ code, target })
        });
        const data = await response.json();
        if (data.success === false) throw new Error((data.diagnostics || []).join(' | ') || 'Lumex compile failed');
        const parsed = parseWidgetDescriptors(data.execution_output);
        const descriptors = parsed.length ? parsed : [{ tag: options.name, attrs: {} }];
        const note = parsed.length ? (data.native_codegen_status === 'emitted' ? 'native object emitted' : 'validated + interpreted') : 'validated + local render';
        renderCompiledWidgets(descriptors, options, { compiled: true, note });
        if (output) output.textContent = `${String(data.execution_output || '').trim() || '(no interpreter output)'}\nAST nodes: ${data.ast_nodes || 0} · ${note}`;
        setPlaygroundStatus(`Widget compiled · ${descriptors.length} descriptor(s) rendered`);
    } catch (error) {
        renderCompiledWidgets([{ tag: options.name, attrs: {} }], options, { compiled: false, note: 'compiler unavailable' });
        if (output) {
            output.classList.add('error');
            output.textContent = `Compile failed: ${error.message}`;
        }
        setPlaygroundStatus('Widget compile failed');
    }
}

function updateWidgetPreview() {
    const stage = lessonDom('lessonWidgetPreview');
    const meta = lessonDom('lessonWidgetMeta');
    if (!stage || !meta) return;
    const options = widgetPreviewOptions();
    const area = lessonDom('lessonWidgetSource');
    const contract = lessonDom('lessonWidgetContract');
    const source = generatedWidgetSource(options);
    if (contract) contract.textContent = source;
    if (area && !widgetSourceDirty) area.value = source;
    renderCompiledWidgets([{ tag: options.name || 'Button', attrs: {} }], options, { compiled: false, note: 'waiting for compiler' });
    if (widgetCompileTimer) clearTimeout(widgetCompileTimer);
    widgetCompileTimer = setTimeout(() => { void compileWidgetPreview(); }, 220);
}

function selectedWidgetSpec() {
    const name = widgetLabSpec?.name || document.getElementById('lessonWidgetPicker')?.value || '';
    return widgetCatalogWidgets().find(widget => widget.name === name || widget.lumexCall === name);
}

function insertWidgetCall() {
    const area = document.getElementById('lessonPlayground');
    const spec = selectedWidgetSpec();
    if (!area || !spec) return;
    const source = generatedWidgetSource(widgetPreviewOptions());
    area.value = `${area.value.trimEnd()}\n\n${source}\n`;
    playgroundSource = area.value;
    updateLessonLineCount(area.value);
    switchWorkbenchTab('code');
    setPlaygroundStatus(`${spec.name} widget with all properties and events inserted`);
}

function insertWidgetIconCall() {
    const area = document.getElementById('lessonPlayground');
    const icon = lessonDom('lessonWidgetIcon')?.value;
    if (!area || !icon) return;
    area.value = `${area.value.trimEnd()}\n\nIcon(${icon})\n`;
    playgroundSource = area.value;
    updateLessonLineCount(area.value);
    switchWorkbenchTab('code');
    setPlaygroundStatus('Icon call inserted');
}
