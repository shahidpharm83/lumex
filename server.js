const express = require('express');
const cors = require('cors');
const path = require('path');
const http = require('http');
const fs = require('fs');

const app = express();
app.use(cors());
app.use(express.json());

const NL = String.fromCharCode(10);
const BS = String.fromCharCode(92);
const LSP_LIBRARY_SYMBOLS = new Set([
    'lx_sha256', 'lx_hmac_sha256', 'lx_aes_encrypt', 'lx_aes_decrypt',
    'lx_abs', 'lx_pow', 'lx_sqrt', 'lx_sin', 'lx_cos', 'lx_clamp',
    'lx_log_info', 'lx_log_warn', 'lx_log_error', 'lx_audit_emit',
    'lx_list_len', 'lx_list_get', 'lx_list_set', 'lx_list_push',
    'lx_list_pop', 'lx_list_map', 'lx_list_filter', 'lx_list_reduce',
    'lx_vec_index_add', 'lx_vec_index_search', 'lx_ai_embed', 'lx_cosine_sim',
    'lx_tensor_new', 'lx_model_load', 'lx_model_infer', 'lx_softmax', 'lx_argmax',
    'lx_db_query', 'lx_db_tx', 'lx_orm_insert', 'lx_tx_commit', 'lx_tx_rollback',
    'lx_http_get', 'lx_http_post', 'lx_ws_connect', 'lx_json_parse', 'lx_json_stringify',
    'lx_spawn', 'lx_await', 'lx_chan_new', 'lx_worker_pool', 'lx_lex_string',
    'lx_parse_tokens', 'lx_type_and_borrow_check', 'lx_dce_pass', 'lx_emit_llvm_mlir',
    'lx_lsp_hover', 'lx_lsp_completions', 'lx_lsp_diagnostics', 'lx_fs_read',
    'lx_fs_write', 'lx_path_is_safe', 'lx_utc_now', 'lx_uuid_new', 'lx_rand_u64'
]);
const GIV_RE = new RegExp('(^|[^A-Za-z0-9_])giv(?![A-Za-z0-9_])');

function lspPosition(starts, offset) {
    let line = 1;
    while (line < starts.length && starts[line] <= offset) line++;
    return { line, column: offset - starts[line - 1] };
}

function lspScanBlock(source, braceStart) {
    let depth = 0;
    let inString = false;
    let inComment = false;
    for (let i = braceStart; i < source.length; i++) {
        const ch = source[i];
        const next = source[i + 1];
        if (inComment) {
            if (ch === NL) inComment = false;
            continue;
        }
        if (inString) {
            if (ch === BS) { i++; continue; }
            if (ch === '"') inString = false;
            continue;
        }
        if (ch === '/' && next === '/') { inComment = true; i++; continue; }
        if (ch === '"') { inString = true; continue; }
        if (ch === '{') depth++;
        else if (ch === '}') {
            depth--;
            if (depth === 0) return { bodyStart: braceStart + 1, bodyEnd: i, end: i + 1 };
        }
    }
    return { bodyStart: braceStart + 1, bodyEnd: source.length, end: source.length };
}

function lspDefaultValue(type) {
    if (/str|string/i.test(type)) return '""';
    if (/bit|bool/i.test(type)) return 'false';
    if (/list|vec|slice|map/i.test(type)) return '[]';
    return '0';
}

function analyzeLumexDiagnostics(source) {
    const code = String(source || '').split(String.fromCharCode(13) + NL).join(NL);
    const lines = code.split(NL);
    const starts = [0];
    for (let i = 0; i < code.length; i++) if (code[i] === NL) starts.push(i + 1);
    const diagnostics = [];
    const seen = new Set();
    const push = item => {
        const key = `${item.line}:${item.message}`;
        if (seen.has(key)) return;
        seen.add(key);
        diagnostics.push(item);
    };

    const importRanges = [];
    const imported = new Set();
    const importRe = new RegExp('(^|[^A-Za-z0-9_])pullx[ ]*([{])([^}]*)([}])[ ]*from[ ]*"[^"]+"', 'g');
    let match;
    while ((match = importRe.exec(code))) {
        importRanges.push([match.index, match.index + match[0].length]);
        match[3].split(',').map(name => name.trim()).filter(Boolean).forEach(name => imported.add(name));
    }
    const insideImport = offset => importRanges.some(range => offset >= range[0] && offset < range[1]);

    const declarations = new Map();
    lines.forEach((line, lineIndex) => {
        const re = new RegExp('(^|[^A-Za-z0-9_])fixv[ ]+([A-Za-z_][A-Za-z0-9_]*)[ ]*(?::[ ]*[A-Za-z0-9_<>, ]+?)?[ ]*=', 'g');
        let declaration;
        while ((declaration = re.exec(line))) {
            declarations.set(declaration[2], {
                line: lineIndex,
                offset: starts[lineIndex] + declaration.index + declaration[1].length,
                name: declaration[2]
            });
        }
    });
    declarations.forEach((declaration, name) => {
        const assignRe = new RegExp('(^|[^=!<>])' + name + '[ ]*=(?!=)', 'g');
        lines.forEach((line, lineIndex) => {
            if (lineIndex === declaration.line) return;
            let assignment;
            while ((assignment = assignRe.exec(line))) {
                const offset = starts[lineIndex] + assignment.index + assignment[1].length;
                const position = lspPosition(starts, offset);
                push({
                    severity: 'error',
                    message: `Cannot assign to immutable binding '${name}' declared with fixv`,
                    line: position.line,
                    column: position.column,
                    fixes: [{ kind: 'fixv-to-mutv', title: `Convert 'fixv ${name}' to 'mutv ${name}'`, declaration: declaration.offset }]
                });
            }
        });
    });

    const builtinRe = new RegExp('(^|[^A-Za-z0-9_])(lx_[a-z0-9_]+)(?![A-Za-z0-9_])', 'g');
    while ((match = builtinRe.exec(code))) {
        const symbol = match[2];
        const offset = match.index + match[1].length;
        if (!LSP_LIBRARY_SYMBOLS.has(symbol) || imported.has(symbol) || insideImport(offset)) continue;
        const position = lspPosition(starts, offset);
        push({
            severity: 'error',
            message: `Unresolved symbol '${symbol}' in current scope`,
            line: position.line,
            column: position.column,
            fixes: [{ kind: 'add-pullx', title: `Add pullx { ${symbol} } from "lumex:std"`, symbol }]
        });
    }

    const fnRe = new RegExp('(^|[^A-Za-z0-9_])fnx[ ]+([A-Za-z_][A-Za-z0-9_]*)[ ]*[(][^)]*[)][ ]*:[ ]*([A-Za-z0-9_<>, ]+?)[ ]*([{])', 'g');
    while ((match = fnRe.exec(code))) {
        const type = match[3].trim();
        if (type === 'void') continue;
        const braceStart = match.index + match[0].length - 1;
        const block = lspScanBlock(code, braceStart);
        const body = code.slice(block.bodyStart, block.bodyEnd);
        if (GIV_RE.test(body)) continue;
        const position = lspPosition(starts, match.index + match[1].length);
        push({
            severity: 'error',
            message: `Function expecting return value may exit without 'giv'`,
            line: position.line,
            column: position.column,
            fixes: [{ kind: 'insert-giv', title: `Insert 'giv ${lspDefaultValue(type)}' before closing '}'`, value: lspDefaultValue(type) }]
        });
    }

    let inString = false;
    let inComment = false;
    let braceDepth = 0;
    let parenDepth = 0;
    let lastQuote = 0;
    for (let i = 0; i < code.length; i++) {
        const ch = code[i];
        const next = code[i + 1];
        if (inComment) {
            if (ch === NL) inComment = false;
            continue;
        }
        if (inString) {
            if (ch === BS) { i++; continue; }
            if (ch === '"') inString = false;
            lastQuote = i;
            continue;
        }
        if (ch === '/' && next === '/') { inComment = true; i++; continue; }
        if (ch === '"') { inString = true; lastQuote = i; continue; }
        if (ch === '{') braceDepth++;
        else if (ch === '}') {
            if (braceDepth === 0) {
                const position = lspPosition(starts, i);
                push({
                    severity: 'error',
                    message: `Syntax error: unexpected '}'`,
                    line: position.line,
                    column: position.column,
                    fixes: [{ kind: 'remove-range', title: 'Remove unexpected delimiter', start: i, end: i + 1 }]
                });
            } else braceDepth--;
        } else if (ch === '(') parenDepth++;
        else if (ch === ')') {
            if (parenDepth === 0) {
                const position = lspPosition(starts, i);
                push({
                    severity: 'error',
                    message: `Syntax error: unexpected ')'`,
                    line: position.line,
                    column: position.column,
                    fixes: [{ kind: 'remove-range', title: 'Remove unexpected delimiter', start: i, end: i + 1 }]
                });
            } else parenDepth--;
        }
    }
    if (inString) {
        const position = lspPosition(starts, lastQuote);
        push({
            severity: 'error',
            message: 'Syntax error: expected closing string delimiter',
            line: position.line,
            column: position.column,
            fixes: [{ kind: 'auto-close', title: 'Auto-close delimiter', text: '"' }]
        });
    }
    if (braceDepth > 0) {
        const position = lspPosition(starts, code.length);
        push({
            severity: 'error',
            message: `Syntax error: expected '}'`,
            line: position.line,
            column: position.column,
            fixes: [{ kind: 'auto-close', title: 'Auto-close delimiter', text: '}' }]
        });
    }
    if (parenDepth > 0) {
        const position = lspPosition(starts, code.length);
        push({
            severity: 'error',
            message: `Syntax error: expected ')'`,
            line: position.line,
            column: position.column,
            fixes: [{ kind: 'auto-close', title: 'Auto-close delimiter', text: ')' }]
        });
    }

    return diagnostics.sort((a, b) => a.line - b.line || a.column - b.column);
}

app.get('/api/health', (req, res) => {
    res.json({
        status: "healthy",
        engine: "Lumex Rust-Engineered SDK v0.1.0",
        frame_budget_us: 4166,
        supported_symbols: 600,
        targets: ["iOS", "Android", "Linux", "Windows", "macOS", "Web (WASM)", "Embedded/IoT", "HarmonyOS", "others"]
    });
});

app.get('/api/version', (req, res) => {
    try {
        const pkg = JSON.parse(fs.readFileSync(path.join(__dirname, 'package.json'), 'utf8'));
        res.json({ success: true, version: pkg.version, name: pkg.name });
    } catch (error) {
        res.json({ success: false, version: '0.0.0', name: 'lumex-sdk' });
    }
});

app.get('/api/workspace/browse', (req, res) => {
    const rawPath = String(req.query.path || '.').trim() || '.';
    const target = path.resolve(process.cwd(), rawPath);
    const skipped = new Set(['node_modules', 'target', '.git', '.next', 'dist', 'build', '__pycache__', '.venv']);
    try {
        if (!fs.statSync(target).isDirectory()) throw new Error('Path is not a directory');
        const entries = fs.readdirSync(target, { withFileTypes: true })
            .filter(entry => entry.isDirectory() && !skipped.has(entry.name) && !entry.name.startsWith('.'))
            .sort((a, b) => a.name.localeCompare(b.name))
            .map(entry => ({ name: entry.name, path: path.join(target, entry.name) }));
        const parent = path.dirname(target);
        res.json({ success: true, path: target, parent: parent === target ? null : parent, entries });
    } catch (error) {
        res.status(400).json({ success: false, error: error.message });
    }
});

app.post('/api/workspace/open-folder', (req, res) => {
    const rawPath = String(req.body?.path || '.').trim() || '.';
    const target = path.resolve(process.cwd(), rawPath);
    const textFile = /\.(lumex|rs|txt|md|json|toml|js|jsx|ts|tsx|css|scss|html|htm|xml|sql|py|go|java|kt|kts|swift|c|h|cc|cpp|hpp|cs|rb|php|sh|bash|ps1|yml|yaml|env|gitignore|lock|csv|svg)$/i;
    const skipped = new Set(['node_modules', 'target', '.git', '.next', 'dist', 'build', '__pycache__', '.venv']);
    const nodes = [];
    let fileCount = 0;
    try {
        if (!fs.statSync(target).isDirectory()) throw new Error('Path is not a directory');
        const walk = (directory, prefix) => {
            for (const entry of fs.readdirSync(directory, { withFileTypes: true })) {
                if (fileCount >= 800) return;
                if (skipped.has(entry.name) || entry.name.startsWith('.')) continue;
                const relative = prefix ? `${prefix}/${entry.name}` : entry.name;
                const absolute = path.join(directory, entry.name);
                if (entry.isDirectory()) {
                    nodes.push({ key: `folder:${relative}`, type: 'folder', path: relative, name: entry.name, icon: 'fa-folder', accent: 'text-indigo-400' });
                    walk(absolute, relative);
                } else if (entry.isFile()) {
                    fileCount++;
                    const size = fs.statSync(absolute).size;
                    const code = size <= 512000 && textFile.test(entry.name) ? fs.readFileSync(absolute, 'utf8') : `[binary file · ${Math.max(1, Math.round(size / 1024))} KB]`;
                    nodes.push({ key: `file:${relative}`, type: 'file', path: relative, label: relative, name: entry.name, icon: 'fa-file-code', accent: 'text-indigo-400', code, status: 'local', createdAt: new Date().toISOString() });
                }
            }
        };
        walk(target, '');
        nodes.sort((a, b) => (a.type === b.type ? a.path.localeCompare(b.path) : a.type === 'folder' ? -1 : 1));
        res.json({ success: true, name: path.basename(target), path: target, files: nodes, expandedFolders: nodes.filter(node => node.type === 'folder').map(node => node.path) });
    } catch (error) {
        res.status(400).json({ success: false, error: error.message });
    }
});

app.post('/api/workspace/create-project', (req, res) => {
    const rawPath = String(req.body?.path || '.').trim() || '.';
    const name = String(req.body?.name || 'lumex_project').trim().replace(/[^a-zA-Z0-9_.-]+/g, '_');
    const files = Array.isArray(req.body?.files) ? req.body.files : [];
    const parent = path.resolve(process.cwd(), rawPath);
    const target = path.join(parent, name);
    try {
        if (!fs.statSync(parent).isDirectory()) throw new Error('Parent folder does not exist');
        fs.mkdirSync(target, { recursive: true });
        let written = 0;
        for (const file of files) {
            const relative = path.normalize(String(file?.path || '')).replace(/^([/\\]|\.\.[/\\])+/, '');
            if (!relative || path.isAbsolute(relative) || relative.startsWith('..')) continue;
            const destination = path.join(target, relative);
            fs.mkdirSync(path.dirname(destination), { recursive: true });
            fs.writeFileSync(destination, String(file?.code || ''), 'utf8');
            written++;
        }
        res.json({ success: true, name, path: target, written });
    } catch (error) {
        res.status(400).json({ success: false, error: error.message });
    }
});

app.post('/api/cloud/projects', (req, res) => {
    const name = String(req.body?.name || '').trim().toLowerCase().replace(/[^a-z0-9_-]+/g, '_');
    if (!name) {
        res.status(400).json({ success: false, error: 'Project name required' });
        return;
    }
    try {
        const directory = path.join(__dirname, 'data');
        fs.mkdirSync(directory, { recursive: true });
        const storePath = path.join(directory, 'cloud-projects.json');
        const store = fs.existsSync(storePath) ? JSON.parse(fs.readFileSync(storePath, 'utf8')) : {};
        store[name] = { ...req.body, name, savedAt: new Date().toISOString() };
        fs.writeFileSync(storePath, JSON.stringify(store, null, 2), 'utf8');
        res.json({ success: true, name, path: storePath, savedAt: store[name].savedAt });
    } catch (error) {
        res.status(500).json({ success: false, error: error.message });
    }
});

app.get('/api/cloud/projects/:name', (req, res) => {
    try {
        const storePath = path.join(__dirname, 'data', 'cloud-projects.json');
        const store = fs.existsSync(storePath) ? JSON.parse(fs.readFileSync(storePath, 'utf8')) : {};
        const project = store[String(req.params.name || '').toLowerCase()];
        if (!project) {
            res.status(404).json({ success: false, error: 'Cloud project not found' });
            return;
        }
        res.json({ success: true, project });
    } catch (error) {
        res.status(500).json({ success: false, error: error.message });
    }
});

function fallbackNativeUiTheme(target) {
    const themes = {
        Android: ['android', 'material3', 'stack', 'mobile', 'Material 3 / Android', '#a5b4fc'],
        iOS: ['ios', 'cupertino', 'stack', 'mobile', 'UIKit / iOS', '#38bdf8'],
        HarmonyOS: ['harmonyos', 'arkui', 'stack', 'mobile', 'ArkUI / HarmonyOS', '#22d3ee'],
        Windows: ['windows', 'fluent', 'split-pane', 'desktop', 'WinUI / Windows', '#60a5fa'],
        macOS: ['macos', 'appkit', 'split-pane', 'desktop', 'AppKit / macOS', '#c084fc'],
        Linux: ['linux', 'gtk', 'split-pane', 'desktop', 'GTK / Linux', '#fbbf24'],
        'Web (WASM)': ['web', 'chromium', 'browser', 'web', 'Chromium / Web', '#f97316'],
        'Embedded/IoT': ['embedded', 'embedded', 'terminal', 'embedded', 'Zero-GC / Embedded', '#4ade80']
    };
    const [platform, family, layout, density, engine, accent] = themes[target] || ['custom', 'lumex', 'stack', 'mobile', 'Lumex Native Runtime', '#818cf8'];
    return {
        version: 'lumex-ui-theme/1',
        source: 'lumex-node-server-fallback',
        target,
        platform,
        family,
        layout,
        density,
        engine,
        tokens: { accent, surface: '#0f172a', background: '#020617', text: '#e2e8f0', muted: '#94a3b8', border: '#334155', radius: '12px', font: 'Inter, system-ui, sans-serif' },
        capabilities: { status_bar: true, window_controls: density === 'desktop' || density === 'web', touch: density === 'mobile', pointer: density !== 'mobile' }
    };
}

app.post('/api/compile', (req, res) => {
    const compileUrl = process.env.LUMEX_RUST_COMPILE_URL || 'http://127.0.0.1:8081/api/compile';
    fetch(compileUrl, {
        method: 'POST',
        headers: { 'Content-Type': 'application/json' },
        body: JSON.stringify(req.body)
    }).then(async response => {
        const payload = await response.json();
        if (!payload.native_ui_theme) payload.native_ui_theme = fallbackNativeUiTheme(req.body && req.body.target);
        res.status(response.status).json(payload);
    }).catch(error => {
        res.status(503).json({
            success: false,
            ast_nodes: 0,
            output_binary_size_bytes: 0,
            diagnostics: [`Rust compiler backend unavailable: ${error.message}`],
            generated_ir: '',
            execution_output: '',
            native_ui_theme: fallbackNativeUiTheme(req.body && req.body.target)
        });
    });
});

app.post('/api/lsp/diagnostics', (req, res) => {
    const code = req.body && typeof req.body.code === 'string' ? req.body.code : '';
    const diagnostics = analyzeLumexDiagnostics(code);
    res.json({
        success: true,
        language: 'lumex',
        lsp_version: '0.1.0',
        count: diagnostics.length,
        diagnostics,
        quick_fix_count: diagnostics.reduce((total, diagnostic) => total + diagnostic.fixes.length, 0)
    });
});

app.post('/api/agent', (req, res) => {
    const { prompt, language } = req.body;
    const p = (prompt || "").toLowerCase();
    const lang = language || 'en';

    let reply = "";
    let code = "";
    let symbols = [];

    if (p.includes("ui") || p.includes("screen") || p.includes("component") || p.includes("ইউআই")) {
        reply = lang === 'bn' 
            ? "এখানে ২৪০Hz রেসপন্সিভ ইউআই স্ক্রিন এবং রিয়্যাক্টিভ স্টোর কোড দেওয়া হলো:"
            : "Here is a complete 240Hz responsive UI screen and reactive store example in Lumex (.lumex):";
        code = `pubx lx_store AppStore {
    lx_keep_state mutv title: lx_str = "Lumex Enterprise App"
    lx_keep_state mutv counter: lx_u32 = 0

    pubx fnx increment() : void {
        counter = counter + 1
        lx_mark_dirty("counter_label")
    }
}

pubx lx_ui_screen DashboardScreen(fps_cap: 240) {
    lx_view_root(fps_cap: 240) {
        lx_panel(pad: 16.0) {
            lx_stack_col(gap: 12.0) {
                lx_stack_row(gap: 10.0) {
                    lx_label(AppStore.title, size: 20.0)
                    lx_badge("240Hz VSync")
                }
                lx_divider(thickness: 1.0)
                lx_card(pad: 14.0) {
                    lx_stack_col(gap: 10.0) {
                        lx_label("Count: " + lx_str(AppStore.counter), size: 16.0)
                        lx_btn("Increment Counter", on_tap: () => {
                            AppStore.increment()
                        })
                    }
                }
            }
        }
    }
}`;
        symbols = ["lx_store", "lx_ui_screen", "lx_view_root", "lx_panel", "lx_stack_col", "lx_btn", "lx_mark_dirty"];
    } else if (p.includes("rag") || p.includes("ai") || p.includes("vector") || p.includes("এআই")) {
        reply = lang === 'bn'
            ? "এখানে লোকাল এআই, ভেক্টর সার্চ এবং RAG কুয়েরি করার Lumex কোড দেওয়া হলো:"
            : "Here is a built-in AI, embedding vector search, and RAG retrieval function in Lumex (.lumex):";
        code = `pubx fnx retrieve_rag_context(
    chunks: lx_list<lx_str>,
    chunk_vecs: lx_list<lx_list<lx_f32>>,
    query_vec: lx_list<lx_f32>,
    top_k: lx_u32
) : lx_list<lx_str> {
    fixv v_idx = lx_vec_index_add(0, "rag_store", chunk_vecs)
    fixv hits = lx_vec_index_search(v_idx, query_vec, top_k)
    mutv context_list: lx_list<lx_str> = []
    mutv i: lx_u32 = 0
    while i < lx_list_len(hits) {
        fixv hit_id: lx_u32 = lx_list_get(hits, i)
        if hit_id < lx_list_len(chunks) {
            lx_list_push(context_list, lx_list_get(chunks, hit_id))
        }
        i = i + 1
    }
    giv context_list
}`;
        symbols = ["lx_vec_index_add", "lx_vec_index_search", "lx_list_push", "lx_cosine_sim"];
    } else {
        reply = lang === 'bn'
            ? "আপনার রিকোয়েস্ট অনুযায়ী স্ট্যান্ডার্ড Lumex ব্যাকএন্ড ও ট্রানজেকশন ফাংশন প্রস্তুত:"
            : "Here is your requested Lumex backend ORM and transaction function (.lumex):";
        code = `pubx lx_model ItemRecord {
    id: lx_u64 @pk @auto
    name: lx_str @index
    qty: lx_i32
}

pubx fnx create_item_tx(db: lx_i64, name: string, qty: lx_i32) : lx_bitflag {
    if lx_str_len(name) == 0 || qty < 0 {
        giv false
    }
    lx_db_tx(db, (tx) => {
        fixv rec = ItemRecord { id: 0, name: name, qty: qty }
        lx_orm_insert(tx, rec)
        lx_tx_commit(tx)
    })
    giv true
}`;
        symbols = ["lx_db_tx", "lx_orm_insert", "lx_tx_commit", "lx_str_len"];
    }

    res.json({ reply, suggested_code: code, symbols_used: symbols });
});

const SDK_REFERENCE_CATALOGUE = [
        { category: "Core Runtime, Memory & Diagnostics", range: "1–20", sample_symbols: "lx_alloc, lx_free, lx_realloc, lx_mem_zero, lx_mem_copy, lx_mem_usage" },
        { category: "String, Text & Byte / Buffer Operations", range: "21–40", sample_symbols: "lx_str_len, lx_str_trim, lx_str_upper, lx_str_lower" },
        { category: "Collections, Maps & Data Structures", range: "41–60", sample_symbols: "lx_list_new, lx_list_push, lx_list_pop, lx_list_get" },
        { category: "Concurrency, Sync, Channels & Timers", range: "61–80", sample_symbols: "lx_spawn, lx_await, lx_ui_commit, lx_worker_pool" },
        { category: "Database, ORM, Pool & Migrations", range: "81–100", sample_symbols: "lx_db_connect, lx_db_close, lx_db_ping, lx_db_tx" },
        { category: "Networking, HTTP, WebSocket & API", range: "101–120", sample_symbols: "lx_http_get, lx_http_post, lx_http_put, lx_http_patch" },
        { category: "Filesystem, Storage & Serialization", range: "121–140", sample_symbols: "lx_fs_read_text, lx_fs_write_text, lx_fs_append_text" },
        { category: "UI Layout, Widgets, Input & 240Hz Animation", range: "141–160", sample_symbols: "lx_view_root, lx_stack_col, lx_stack_row, lx_split_row" },
        { category: "Security, Crypto, Auth & Validation", range: "161–180", sample_symbols: "lx_sha256, lx_hmac_sha256, lx_rand_bytes, lx_rand_u32" },
        { category: "Math, GPU / Compute & SDK / CLI Helpers", range: "181–200", sample_symbols: "lx_abs, lx_min, lx_max, lx_clamp" },
        { category: "Date, Time, Calendar & Scheduling", range: "201–220", sample_symbols: "lx_now_unix_sec, lx_now_unix_ms, lx_date_today_iso" },
        { category: "Device, Sensors, OS & Platform Capabilities", range: "221–240", sample_symbols: "lx_platform_name, lx_platform_init, lx_os_version" },
        { category: "State, Reactive Signals & Store Utilities", range: "241–260", sample_symbols: "lx_signal_new, lx_signal_get, lx_signal_set" },
        { category: "Advanced ORM, Query Builders & Schema Tools", range: "261–280", sample_symbols: "lx_q_filter, lx_q_filter_if, lx_q_order_by" },
        { category: "Web API, Routing, Middleware & Server Runtime", range: "281–300", sample_symbols: "lx_router_new, lx_route_get, lx_route_post" },
        { category: "UI Styling, Typography, Accessibility & Gestures", range: "301–320", sample_symbols: "lx_color_hex, lx_color_rgba, lx_radius_set" },
        { category: "Audio, Media, Image & Camera / Stream", range: "321–340", sample_symbols: "lx_img_decode, lx_img_size, lx_img_resize" },
        { category: "AI / ML, Tensor, Vector & Numerics", range: "341–360", sample_symbols: "lx_tensor_zeros, lx_tensor_ones, lx_tensor_shape" },
        { category: "Compiler, AST, Parser & LSP Internals", range: "361–380", sample_symbols: "lx_lex_file, lx_lex_string, lx_parse_tokens" },
        { category: "Testing, Benchmarking, Telemetry & Packaging", range: "381–400", sample_symbols: "lx_test_case, lx_expect_eq, lx_expect_true" },
        { category: "Bitwise, Numeric & Linear Algebra Helpers", range: "401–420", sample_symbols: "lx_bit_and, lx_bit_or, lx_bit_xor" },
        { category: "Cache, Queue, PubSub & Messaging", range: "421–440", sample_symbols: "lx_cache_new, lx_cache_put, lx_cache_get" },
        { category: "Offline Sync, Conflict Resolution & Storage", range: "441–460", sample_symbols: "lx_sync_queue_push, lx_sync_queue_peek" },
        { category: "Validation, Schema, Parsing & Formatting", range: "461–480", sample_symbols: "lx_is_email, lx_is_url, lx_is_uuid" },
        { category: "UI Navigation, Forms, Tables & Dialogs", range: "481–500", sample_symbols: "lx_nav_push, lx_nav_pop, lx_nav_replace" },
        { category: "Graphics, Shaders, 240Hz Pipeline & Compositor", range: "501–520", sample_symbols: "lx_shader_compile, lx_shader_bind" },
        { category: "Auth, RBAC, Session & Audit Security", range: "521–540", sample_symbols: "lx_session_create, lx_session_get" },
        { category: "Micro / Embedded / IoT & Resource-Constrained Mode", range: "541–560", sample_symbols: "lx_gpio_mode, lx_gpio_write" },
        { category: "i18n, Localization, Search & Indexing", range: "561–580", sample_symbols: "lx_i18n_load, lx_i18n_set_locale" },
        { category: "IDE, Project Scaffolding, Plugin & Release Tools", range: "581–600", sample_symbols: "lx_ide_init, lx_project_scaffold" },
        // Domain 9 — Flutter-Parity, Math, Microservices, Game Engine
        { category: "Flutter-Parity Widgets & AGI-Adaptive UI", range: "601–640", sample_symbols: "lx_widget_tree, lx_compose_view, lx_adaptive_layout, lx_agi_theme_engine, lx_slot_widget, lx_scaffold, lx_app_bar, lx_bottom_nav, lx_drawer, lx_floating_action_btn" },
        { category: "Calculus, Physics & Chemistry Primitives", range: "641–680", sample_symbols: "lx_derivative, lx_integral, lx_fourier, lx_matrix_mul, lx_chem_formula, lx_laplace, lx_gradient, lx_divergence, lx_curl, lx_eigen_values" },
        { category: "Microservices, DB Engine & Service Mesh", range: "681–720", sample_symbols: "lx_service_register, lx_load_balance, lx_circuit_breaker, lx_db_shard, lx_service_discover, lx_health_probe, lx_rate_limit, lx_retry_policy, lx_bulkhead, lx_sidecar_attach" },
        { category: "2D/3D ECS Game Engine Primitives", range: "721–760", sample_symbols: "lx_entity_new, lx_component_add, lx_system_run, lx_scene_load, lx_physics_step, lx_collision_check, lx_rigidbody_add, lx_sprite_render, lx_camera_follow, lx_particle_emit" },
        // Domain 10 — OS Kernel, Quantum, Blockchain, AR/VR
        { category: "OS Kernel & Memory Management Primitives", range: "761–800", sample_symbols: "lx_mmap, lx_mprotect, lx_futex_wait, lx_page_alloc, lx_irq_mask, lx_tlb_flush, lx_sys_call, lx_vma_split, lx_slab_alloc, lx_kthread_spawn" },
        { category: "Quantum Computing & QPU Primitives", range: "801–840", sample_symbols: "lx_qubit_alloc, lx_gate_hadamard, lx_gate_cx, lx_measure, lx_statevector, lx_gate_rz, lx_gate_rx, lx_gate_ccx, lx_qft_apply, lx_grover_oracle" },
        { category: "Blockchain, ZKP & Cryptographic Proofs", range: "841–880", sample_symbols: "lx_zkp_prove, lx_zkp_verify, lx_merkle_root, lx_tx_sign, lx_consensus_pbft, lx_block_mine, lx_tx_broadcast, lx_smart_contract_deploy, lx_abi_encode, lx_evm_call" },
        { category: "AR/VR, Spatial Computing & XR Primitives", range: "881–920", sample_symbols: "lx_ar_anchor, lx_vr_headset_pose, lx_xr_raycast, lx_spatial_mesh, lx_hand_track, lx_eye_gaze, lx_room_map, lx_hologram_place, lx_6dof_pose, lx_passthrough_enable" },
        // Domain 11 — Neural Networks, Robotics, Distributed Consensus
        { category: "Neural Network & AutoML Primitives", range: "921–960", sample_symbols: "lx_nn_layer_dense, lx_nn_layer_conv, lx_nn_backprop, lx_automl_search, lx_nn_layer_lstm, lx_nn_layer_attention, lx_loss_cross_entropy, lx_optimizer_adam, lx_lr_scheduler, lx_model_export_onnx" },
        { category: "Robotics, Motion Planning & Sensor Fusion", range: "961–1000", sample_symbols: "lx_robot_joint_set, lx_path_plan_a_star, lx_sensor_fuse_kalman, lx_imu_read, lx_lidar_scan, lx_slam_update, lx_pid_control, lx_robot_gripper, lx_trajectory_spline, lx_odometry_reset" },
        { category: "Distributed Consensus & CRDT Operations", range: "1001–1040", sample_symbols: "lx_crdt_gcounter, lx_crdt_pncounter, lx_raft_propose, lx_gossip_broadcast, lx_crdt_orset, lx_crdt_lwwreg, lx_paxos_accept, lx_vector_clock, lx_causal_merge, lx_conflict_resolve" },
        // Domain 12 — Formal Verification, Compiler IR, Edge Storage, Bioinformatics
        { category: "Formal Verification & Proof Assistants", range: "1041–1080", sample_symbols: "lx_proof_assert, lx_spec_invariant, lx_model_check, lx_smt_solve, lx_bmc_unroll, lx_horn_clause, lx_hoare_triple, lx_bisimulation, lx_refinement_map, lx_temporal_check" },
        { category: "Compiler IR, JIT & Dynamic Code Gen", range: "1081–1120", sample_symbols: "lx_ir_function, lx_ir_basic_block, lx_jit_compile, lx_patch_code, lx_ir_phi_node, lx_ir_alloca, lx_ir_store, lx_ir_load, lx_jit_execute, lx_ssa_construct" },
        { category: "Planetary-Scale Storage & Edge Computing", range: "1121–1160", sample_symbols: "lx_edge_cache_put, lx_cdn_purge, lx_global_lock, lx_replica_sync, lx_geo_shard, lx_edge_fn_deploy, lx_object_store_put, lx_object_store_get, lx_tiered_storage, lx_warm_cache" },
        { category: "Bioinformatics & Genomics Processing", range: "1161–1200", sample_symbols: "lx_dna_align, lx_genome_index, lx_variant_call, lx_protein_fold_predict, lx_fastq_parse, lx_bam_read, lx_vcf_filter, lx_blast_search, lx_phylo_tree, lx_rna_seq_normalize" }
];

app.get('/api/sdk/reference', (req, res) => {
    res.json({
        success: true,
        name: 'Lumex SDK Reference Catalogue',
        count: SDK_REFERENCE_CATALOGUE.length,
        categories: SDK_REFERENCE_CATALOGUE
    });
});

app.get('/api/symbols', (req, res) => {
    res.json(SDK_REFERENCE_CATALOGUE);
});

function tokenizeLumexForAst(source) {
    const tokens = [];
    let i = 0;
    const len = source.length;
    while (i < len) {
        const ch = source[i];
        if (ch === ' ' || ch === '\t' || ch === '\r' || ch === '\n') {
            i++;
            continue;
        }
        if (ch === '/' && source[i + 1] === '/') {
            const start = i;
            i += 2;
            while (i < len && source[i] !== '\n') i++;
            tokens.push({ type: 'comment', value: source.slice(start, i) });
            continue;
        }
        if (ch === '"' || ch === "'") {
            const quote = ch;
            const start = i++;
            while (i < len && source[i] !== quote) {
                if (source[i] === '\\' && i + 1 < len) i++;
                i++;
            }
            if (i < len) i++;
            tokens.push({ type: 'string', value: source.slice(start, i) });
            continue;
        }
        if (/[0-9]/.test(ch)) {
            const start = i;
            while (i < len && /[0-9._xXa-fA-F]/.test(source[i])) i++;
            tokens.push({ type: 'number', value: source.slice(start, i) });
            continue;
        }
        if (/[A-Za-z_]/.test(ch)) {
            const start = i;
            while (i < len && /[A-Za-z0-9_]/.test(source[i])) i++;
            tokens.push({ type: 'ident', value: source.slice(start, i) });
            continue;
        }
        const two = source.slice(i, i + 2);
        if (['==', '!=', '<=', '>=', '&&', '||', '=>', '::', '->', '??', '?.'].includes(two)) {
            tokens.push({ type: 'op', value: two });
            i += 2;
            continue;
        }
        tokens.push({ type: 'punct', value: ch });
        i++;
    }
    return tokens;
}

function buildStructuralAst(tokens) {
    const root = { kind: 'Program', children: [] };
    const stack = [root];
    for (const tok of tokens) {
        if (tok.type === 'comment') continue;
        const top = stack[stack.length - 1];
        if (tok.value === '{' || tok.value === '(' || tok.value === '[') {
            const node = { kind: tok.value === '{' ? 'Block' : tok.value === '(' ? 'Group' : 'Array', children: [] };
            top.children.push(node);
            stack.push(node);
        } else if (tok.value === '}' || tok.value === ')' || tok.value === ']') {
            if (stack.length > 1) stack.pop();
            else top.children.push({ kind: 'Unmatched', value: tok.value });
        } else {
            top.children.push({ kind: tok.type, value: tok.value });
        }
    }
    return root;
}

function assertAstRoundTrip(beforeSource, afterSource) {
    const beforeAst = buildStructuralAst(tokenizeLumexForAst(beforeSource));
    const afterAst = buildStructuralAst(tokenizeLumexForAst(afterSource));
    const beforeJson = JSON.stringify(beforeAst);
    const afterJson = JSON.stringify(afterAst);
    if (beforeJson !== afterJson) {
        throw new Error('Round-trip AST assertion failed: formatted output diverged from original AST');
    }
    return {
        ast_verified: true,
        node_count: beforeJson.length
    };
}

function wrapLineAt80(indentStr, trimmedLine) {
    const maxCol = 80;
    const full = indentStr + trimmedLine;
    if (full.length <= maxCol) return [full];
    if (trimmedLine.startsWith('//')) return [full];

    const contIndent = indentStr + '    ';
    const parts = [];
    let current = indentStr;
    let inStr = null;
    let lastBreakIdx = -1;
    let i = 0;

    // Split safely at top-level commas or binary operators while respecting strings
    let buf = '';
    for (let idx = 0; idx < trimmedLine.length; idx++) {
        const ch = trimmedLine[idx];
        if (inStr) {
            buf += ch;
            if (ch === '\\' && idx + 1 < trimmedLine.length) {
                buf += trimmedLine[++idx];
            } else if (ch === inStr) {
                inStr = null;
            }
            continue;
        }
        if (ch === '"' || ch === "'") {
            inStr = ch;
            buf += ch;
            continue;
        }
        buf += ch;
        const two = trimmedLine.slice(idx, idx + 2);
        const isComma = ch === ',';
        const isOpSpace = ch === ' ' && (
            trimmedLine.slice(Math.max(0, idx - 2), idx + 1).match(/(==|!=|<=|>=|&&|\|\||\+|-|\*|\/|=)\s$/)
        );
        if (isComma || isOpSpace) {
            lastBreakIdx = buf.length;
        }
        if ((current.length + buf.length) > maxCol && lastBreakIdx > 0) {
            const head = buf.slice(0, lastBreakIdx).trimEnd();
            if (head.length > 0) {
                parts.push((parts.length === 0 ? indentStr : contIndent) + head.trimStart());
                buf = buf.slice(lastBreakIdx).trimStart();
                current = contIndent;
                lastBreakIdx = -1;
            }
        }
    }
    if (buf.trim().length > 0) {
        parts.push((parts.length === 0 ? indentStr : contIndent) + buf.trimStart());
    }
    return parts.length > 0 ? parts : [full];
}

function lumexFormat(source) {
    const normalized = String(source || '').replace(/\r\n?/g, '\n');
    const rawLines = normalized.split('\n');
    const outLines = [];
    let indent = 0;

    for (const rawLine of rawLines) {
        const trimmed = rawLine.trim();
        if (!trimmed) {
            if (outLines.length > 0 && outLines[outLines.length - 1] !== '') {
                outLines.push('');
            }
            continue;
        }
        // Count leading closing braces for dedent
        let leadingClose = 0;
        for (const ch of trimmed) {
            if (ch === '}') leadingClose++;
            else break;
        }
        const lineIndent = Math.max(0, indent - leadingClose);
        const indentStr = '    '.repeat(lineIndent);
        const wrapped = wrapLineAt80(indentStr, trimmed);
        outLines.push(...wrapped);

        // Update indent for next line ignoring strings and line comments
        let inStr = null;
        for (let i = 0; i < trimmed.length; i++) {
            const ch = trimmed[i];
            if (inStr) {
                if (ch === '\\' && i + 1 < trimmed.length) i++;
                else if (ch === inStr) inStr = null;
                continue;
            }
            if (ch === '/' && trimmed[i + 1] === '/') break;
            if (ch === '"' || ch === "'") {
                inStr = ch;
                continue;
            }
            if (ch === '{') indent++;
            else if (ch === '}') indent = Math.max(0, indent - 1);
        }
    }

    while (outLines.length > 0 && outLines[outLines.length - 1] === '') {
        outLines.pop();
    }
    const formatted = outLines.join('\n') + (outLines.length ? '\n' : '');
    const astCheck = assertAstRoundTrip(normalized, formatted);
    return { formatted, astCheck };
}

app.post('/api/fmt', (req, res) => {
    try {
        const code = typeof req.body?.code === 'string' ? req.body.code : '';
        const { formatted, astCheck } = lumexFormat(code);
        res.json({
            success: true,
            formatted,
            changed: formatted !== code,
            max_columns: 80,
            ast_verified: astCheck.ast_verified
        });
    } catch (error) {
        res.status(422).json({
            success: false,
            error: error.message
        });
    }
});

async function startServer(options = {}) {
    const config = typeof options === 'number' ? { port: options } : options || {};
    const port = config.port ?? process.env.PORT ?? 8080;
    const cli = process.argv.slice(2);
    const envVite = process.env.LUMEX_VITE === '1' || cli.includes('--vite');
    const useVite = typeof config.vite === 'boolean' ? config.vite : envVite;
    const envHmr = process.env.LUMEX_HMR !== '0' && !cli.includes('--no-hmr');
    const hmrEnabled = typeof config.hmr === 'boolean' ? config.hmr : envHmr;

    const publicDir = path.join(__dirname, 'public');
    const distDir = path.join(__dirname, 'dist-web');
    if (!useVite) app.use(express.static(fs.existsSync(distDir) ? distDir : publicDir));

    const server = http.createServer(app);
    let viteServer = null;
    if (useVite) {
        const { createServer } = await import('vite');
        viteServer = await createServer({
            root: publicDir,
            publicDir: false,
            server: {
                middlewareMode: true,
                hmr: hmrEnabled ? { server } : false
            },
            appType: 'spa'
        });
        app.use(viteServer.middlewares);
    }

    await new Promise((resolve, reject) => {
        server.once('error', reject);
        server.listen(port, () => {
            server.off('error', reject);
            resolve();
        });
    });

    const address = server.address();
    const actualPort = typeof address === 'object' && address ? address.port : port;
    const url = `http://localhost:${actualPort}`;
    console.log(`Lumex SDK ${useVite ? 'Vite dev' : 'production'} server started on ${url}`);
    const close = () => {
        if (viteServer) Promise.resolve(viteServer.close()).catch(() => {});
        return new Promise(resolve => server.close(() => resolve()));
    };
    return { app, server, viteServer, port: actualPort, url, useVite, hmrEnabled, close };
}

if (require.main === module) {
    let runtime = null;
    startServer().then(info => {
        runtime = info;
        const shutdown = () => {
            if (!runtime) return;
            runtime.close().finally(() => process.exit(0));
        };
        process.on('SIGINT', shutdown);
        process.on('SIGTERM', shutdown);
    }).catch(error => {
        console.error(error);
        process.exit(1);
    });
}

module.exports = { app, startServer };
