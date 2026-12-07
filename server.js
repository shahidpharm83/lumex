const express = require('express');
const cors = require('cors');
const path = require('path');
const http = require('http');
const fs = require('fs');
const os = require('os');
const crypto = require('crypto');

function loadEnvFile() {
    const envPath = path.join(__dirname, '.env');
    if (!fs.existsSync(envPath)) return;
    const content = fs.readFileSync(envPath, 'utf8');
    for (const rawLine of content.split(/\r?\n/)) {
        const line = rawLine.trim();
        if (!line || line.startsWith('#')) continue;
        const normalized = line.startsWith('export ') ? line.slice(7).trim() : line;
        const separator = normalized.indexOf('=');
        if (separator <= 0) continue;
        const key = normalized.slice(0, separator).trim();
        if (!/^[A-Za-z_][A-Za-z0-9_]*$/.test(key)) continue;
        if (process.env[key] !== undefined) continue;
        let value = normalized.slice(separator + 1).trim();
        if ((value.startsWith('"') && value.endsWith('"')) || (value.startsWith("'") && value.endsWith("'"))) {
            value = value.slice(1, -1);
        } else {
            value = value.split(/\s+#/)[0].trim();
        }
        process.env[key] = value;
    }
}

loadEnvFile();

const app = express();
let activeServerPort = null;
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
const LSP_KEYWORDS = ['pubx','pullx','fixv','mutv','fnx','giv','if','else','while','for','lx_test','lx_store','lx_ui_screen','lx_model','true','false','void','return'];
const LSP_COMPLETION_LIMIT = 80;
let lspCompletionItemsCache = null;
let lspWidgetCatalogCache = null;
let sdkSymbolCatalogCache = null;
const GIV_RE = new RegExp('(^|[^A-Za-z0-9_])giv(?![A-Za-z0-9_])');

function loadSdkSymbolCatalog() {
    if (sdkSymbolCatalogCache !== null) return sdkSymbolCatalogCache;
    const symbols = [];
    const specPath = path.join(__dirname, 'Lumex_sdk_version_2.txt');
    if (fs.existsSync(specPath)) {
        const lines = fs.readFileSync(specPath, 'utf8').split(/\r?\n/);
        for (let index = 0; index + 3 < lines.length; index++) {
            if (!/^\d{3,4}$/.test(lines[index].trim())) continue;
            const name = lines[index + 1].trim();
            const signature = lines[index + 2].trim();
            const purpose = lines[index + 3].trim();
            if (!/^[A-Za-z_][A-Za-z0-9_]*$/.test(name)) continue;
            symbols.push({ number: lines[index].trim(), name, signature, purpose });
        }
    }
    sdkSymbolCatalogCache = symbols;
    return symbols;
}

function loadLspWidgetCatalog() {
    if (lspWidgetCatalogCache !== null) return lspWidgetCatalogCache;
    const candidates = [
        path.join(__dirname, 'public', 'widget-catalog.json'),
        path.join(__dirname, 'dist-web', 'widget-catalog.json')
    ];
    let catalog = {};
    for (const candidate of candidates) {
        if (!fs.existsSync(candidate)) continue;
        try {
            catalog = JSON.parse(fs.readFileSync(candidate, 'utf8'));
            break;
        } catch (error) {
            continue;
        }
    }
    lspWidgetCatalogCache = catalog;
    return catalog;
}

function buildLspCompletionItems(catalog = loadLspWidgetCatalog()) {
    if (Array.isArray(catalog)) return catalog;
    const items = [];
    const seen = new Set();
    const lspKinds = { Function: 3, Class: 7, Keyword: 14, Constant: 20, Variable: 6 };
    const add = (label, kind, detail, documentation, insertText = label, filterText = label, sortGroup = '5') => {
        const name = String(label || '');
        if (!name || seen.has(name)) return;
        seen.add(name);
        items.push({
            label: name,
            kind,
            lspKind: lspKinds[kind] || 1,
            detail: detail || '',
            documentation: documentation || '',
            insertText: String(insertText || name),
            filterText: String(filterText || name),
            sortText: `${sortGroup}_${name.toLowerCase()}`
        });
    };

    LSP_KEYWORDS.forEach(keyword => add(keyword, 'Keyword', 'Lumex keyword', `Lumex keyword ${keyword}`, keyword, keyword, '0'));

    loadSdkSymbolCatalog().forEach(symbol => add(symbol.name, 'Function', symbol.signature, `${symbol.number} ${symbol.name} — ${symbol.purpose}`, symbol.name, symbol.name, '1'));

    LSP_LIBRARY_SYMBOLS.forEach(symbol => add(symbol, 'Function', 'Lumex library function', `Lumex library function ${symbol}`, symbol, symbol, '1'));

    (catalog.widgets || []).forEach(widget => {
        const name = widget.name || widget.lumexCall || '';
        add(name, 'Class', widget.category ? `Flutter widget • ${widget.category}` : 'Flutter widget', widget.description || `${name} widget`, name, name, '2');
    });

    const icons = catalog.materialIcons || catalog.material_icons || {};
    (icons.icons || []).forEach(icon => {
        const label = icon.lumexConstant || `Icons.${icon.name || icon.iconName || ''}`;
        const detail = `${icon.style || 'filled'} • ${icon.codepointHex || ''}`.trim();
        const filterText = `${label} ${icon.label || ''} ${icon.iconName || ''} ${icon.name || ''}`.trim();
        add(label, 'Constant', detail, icon.label || label, label, filterText, '3');
    });

    const colors = catalog.materialColors || catalog.material_colors || {};
    (colors.colors || []).forEach(color => {
        const label = color.lumexConstant || `Colors.${color.name || ''}`;
        const filterText = `${label} ${color.hex || ''} ${color.name || ''}`.trim();
        add(label, 'Constant', color.hex || '', `${label} ${color.hex || ''}`.trim(), label, filterText, '4');
    });
    (colors.swatches || []).forEach(swatch => {
        const swatchLabel = swatch.lumexConstant || `Colors.${swatch.name || ''}`;
        add(swatchLabel, 'Constant', swatch.baseHex || '', `${swatchLabel} ${swatch.baseHex || ''}`.trim(), swatchLabel, `${swatchLabel} ${swatch.name || ''}`.trim(), '4');
        (swatch.shades || []).forEach(shade => {
            const label = shade.lumexConstant || `Colors.${shade.name || ''}`;
            const alternate = shade.indexExpression || '';
            const filterText = `${label} ${alternate} ${shade.hex || ''} ${shade.name || ''}`.trim();
            add(label, 'Constant', shade.hex || '', `${label} ${shade.hex || ''}`.trim(), label, filterText, '4');
            if (alternate && alternate !== label) add(alternate, 'Constant', shade.hex || '', `${alternate} ${shade.hex || ''}`.trim(), alternate, filterText, '4');
        });
    });

    items.sort((left, right) => left.sortText.localeCompare(right.sortText) || left.label.localeCompare(right.label));
    return items;
}

function getLspCompletionItems() {
    if (lspCompletionItemsCache === null) lspCompletionItemsCache = buildLspCompletionItems();
    return lspCompletionItemsCache;
}

function lspCompletionPrefix(code, line, character) {
    const normalized = String(code || '').split(String.fromCharCode(13) + NL).join(NL);
    const lines = normalized.split(NL);
    const lineIndex = Math.max(0, Math.min(lines.length - 1, (Number(line) || 1) - 1));
    const current = lines[lineIndex] || '';
    const column = Math.max(0, Math.min(current.length, typeof character === 'number' ? character : current.length));
    const before = current.slice(0, column);
    const match = before.match(/[A-Za-z_][A-Za-z0-9_.[\]]*$/);
    return match ? match[0] : '';
}

function filterLspCompletionItems(items, prefix, limit = LSP_COMPLETION_LIMIT) {
    const raw = String(prefix || '');
    const lower = raw.toLowerCase();
    const scope = lower.startsWith('icons.') ? 'icons.' : lower.startsWith('colors.') ? 'colors.' : null;
    const pool = scope ? items.filter(item => item.label.toLowerCase().startsWith(scope)) : items;
    const scored = [];
    for (const item of pool) {
        const label = item.label.toLowerCase();
        const filterText = String(item.filterText || item.label).toLowerCase();
        let score = null;
        if (raw && label.startsWith(lower)) score = 0;
        else if (raw && filterText.startsWith(lower)) score = 1;
        else if (raw && filterText.includes(lower)) score = 2;
        if (score === null) continue;
        scored.push({ item, score });
    }
    scored.sort((left, right) => left.score - right.score || left.item.sortText.localeCompare(right.item.sortText) || left.item.label.localeCompare(right.item.label));
    return {
        items: scored.slice(0, limit).map(entry => entry.item),
        total: scored.length,
        incomplete: scored.length > limit
    };
}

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

// ─── Lumex Widget Compiler ───────────────────────────────────────────────────
function compileLumexWidget(lumexSrc) {
    const W = {
        Button:'btn', Row:'row', Column:'col', Wrap:'wrap', Stack:'stack',
        Card:'card', Container:'container', Box:'col', Spacer:'space',
        Text:'text', Icon:'icon', Divider:'divider', Expanded:'expanded',
        Flexible:'expanded', SizedBox:'container', Padding:'col', Center:'col',
        Align:'col', InkWell:'col', GestureDetector:'col', Scaffold:'col',
        AppBar:'div', NavigationRail:'col', ListView:'col', GridView:'col',
    };
    function tokenReplace(v) { return v.replace(/\$([\w-]+)/g, (_, n) => 'var(--' + n + ')'); }
    function fmtVal(v) {
        v = String(v).trim();
        if (/^\d+(\.\d+)?$/.test(v)) return v;
        if (v === 'true' || v === 'false') return v;
        // Strip surrounding quotes if present, then re-apply after token replacement
        const inner = (v.startsWith('"') && v.endsWith('"')) ? v.slice(1,-1) : v;
        return '"' + tokenReplace(inner) + '"';
    }
    const lines = lumexSrc.split('\n');
    let uiName = null, rootStart = -1;
    for (let i = 0; i < lines.length; i++) {
        const m = lines[i].match(/^ui\s+(\w+)/);
        if (m) { uiName = m[1]; rootStart = i + 1; break; }
    }
    if (!uiName) return null;
    function indOf(l) { const m = l.match(/^(\s*)/); return m ? m[1].length : 0; }
    function parseWidget(i) {
        while (i < lines.length && (!lines[i].trim() || lines[i].trim().startsWith('//'))) i++;
        if (i >= lines.length) return null;
        const line = lines[i], ind = indOf(line), trimmed = line.trim();
        if (!/^[A-Z]/.test(trimmed)) return null;
        const m = trimmed.match(/^([A-Z]\w*)\s*(?:"([^"]*)")?/);
        if (!m) return null;
        const kind = m[1], label = m[2] !== undefined ? m[2] : null;
        const props = {}, children = [];
        i++;
        while (i < lines.length) {
            const l = lines[i], lt = l.trim();
            if (!lt || lt.startsWith('//')) { i++; continue; }
            const lInd = indOf(l);
            if (lInd <= ind) break;
            if (/^[A-Z]/.test(lt) && lInd === ind + 4) {
                const r = parseWidget(i); if (r) { children.push(r.node); i = r.nextI; } else i++;
                continue;
            }
            const pm = lt.match(/^([a-zA-Z][a-zA-Z0-9_-]*):\s*(.*)/);
            if (pm && lInd === ind + 4) { props[pm[1]] = pm[2].trim(); i++; continue; }
            i++;
        }
        return { node: { kind, label, props, children }, nextI: i };
    }
    function compileNode(node, depth) {
        const fn = W[node.kind] || node.kind.toLowerCase();
        const pad = '    ', childPad = pad.repeat(depth + 1);
        if (node.kind === 'Spacer') return pad.repeat(depth) + 'lx.space({})';
        const propMap = {};
        for (const [k, v] of Object.entries(node.props)) {
            if (k === 'widgetId') {
                // Strip surrounding quotes if already present
                const stripped = v.startsWith('"') && v.endsWith('"') ? v.slice(1,-1) : v;
                propMap['id'] = '"' + stripped + '"';
                continue;
            }
            propMap[k] = fmtVal(v);
        }
        const propsStr = '{' + Object.keys(propMap).sort().map(k => k + ':' + propMap[k]).join(',') + '}';
        const labelPart = node.label !== null ? ', "' + node.label + '"' : '';
        if (node.children.length === 0) return pad.repeat(depth) + 'lx.' + fn + '(' + propsStr + labelPart + ')';
        const kids = node.children.map(c => compileNode(c, depth + 1)).join(',\n');
        return pad.repeat(depth) + 'lx.' + fn + '(' + propsStr + labelPart + ', [\n' + kids + '\n' + pad.repeat(depth) + '])';
    }
    const r = parseWidget(rootStart);
    if (!r) return null;
    return 'lx.def("' + uiName + '", () =>\n' + compileNode(r.node, 1) + '\n);\n';
}

function patchAppJsWidget(uiName, newJs) {
    const appJs = path.join(__dirname, 'lumex_projects', 'lumex_ide', 'dist', 'web', 'release', 'app.js');
    if (!fs.existsSync(appJs)) return false;
    let src = fs.readFileSync(appJs, 'utf8');
    // Match: lx.def("WidgetName", () => ... ); — greedy up to next lx.def or end
    const re = new RegExp('lx\\.def\\("' + uiName + '",\\s*\\(\\)[^;]*;', 's');
    if (!re.test(src)) return false;
    src = src.replace(re, newJs.trimEnd());
    fs.writeFileSync(appJs, src, 'utf8');
    return true;
}

// ─── Hot Reload ──────────────────────────────────────────────────────────────
const { execFile } = require('child_process');
let _reloadToken = Date.now();
let _rebuildTimer = null;
let _rebuilding = false;

const DIST_RUNTIME = path.join(__dirname, 'lumex_projects', 'lumex_ide', 'dist', 'web', 'release', 'lumex-runtime.js');

function applyRuntimePatches() {
    if (!fs.existsSync(DIST_RUNTIME)) return;
    let src = fs.readFileSync(DIST_RUNTIME, 'utf8');
    let changed = false;

    // Patch 1: applyProps id fix
    if (!src.includes("k === 'widgetId' || k === 'id'")) {
        src = src.replace(
            /if\s*\(\s*k\s*===\s*['"]widgetId['"]\s*\)\s*\{\s*el\.id\s*=\s*v\s*;\s*continue\s*;\s*\}/,
            "if (k === 'widgetId' || k === 'id') { el.id = v; continue; }"
        );
        changed = true;
    }

    // Patch 2: MonacoEditor kind
    if (!src.includes("'MonacoEditor':'div'") && !src.includes('"MonacoEditor":"div"')) {
        src = src.replace(
            /(TextField:'input',\s*TextFormField:'input',\s*RichEditor:'div')/,
            "$1, MonacoEditor:'div'"
        );
        src = src.replace(
            /(RichEditor:'lx-rich-editor')/,
            "$1, MonacoEditor:'lx-monaco-editor'"
        );
        // Insert MonacoEditor creation handler after RichEditor block
        if (!src.includes("kind === 'MonacoEditor'")) {
            src = src.replace(
                /\} else if \(kind === 'WebView'\) \{/,
                `} else if (kind === 'MonacoEditor') {
    el = document.createElement('div');
    el.className = 'lx-monaco-editor';
    el.style.cssText = 'flex:1 1 auto;min-height:0;width:100%;overflow:hidden;';
    if (props.value) {
      var _mUnesc = props.value.replace(/\\\\n/g,'\\n').replace(/\\\\t/g,'\\t').replace(/\\\\"/g,'"').replace(/\\\\\\\\/g,'\\\\');
      el.dataset.lxSrc = _mUnesc;
    }
    if (props.language) el.dataset.lxLang = props.language;
    if (props.theme) el.dataset.lxTheme = props.theme;
    if (props.bindValue) el.dataset.lxBind = props.bindValue.replace('AppStore.','');
    if (props.onChanged) el.dataset.lxOnChanged = props.onChanged;
    applyProps(el, props);
    return el;
  } else if (kind === 'WebView') {`
            );
        }
        // Add monaco_editor to lx object
        if (!src.includes('monaco_editor:')) {
            src = src.replace(
                /(rich_editor:\s*function\(p\)\s*\{[^}]+\},\s*editor:\s*function\(p\)\s*\{[^}]+\},)/,
                "$1\n  monaco_editor: function(p) { return _vnode('MonacoEditor', p, []); },"
            );
        }
        changed = true;
    }

    // Patch 3: RichEditor lxSrc cache
    if (!src.includes('el.dataset.lxSrc')) {
        src = src.replace(
            /if\s*\(props\.value\)\s*\{[\s\S]*?el\.textContent\s*=\s*props\.value\s*;[\s\S]*?\}/,
            `if (props.value) {
      var _unesc = props.value.replace(/\\\\n/g,'\\n').replace(/\\\\t/g,'\\t').replace(/\\\\"/g,'"').replace(/\\\\\\\\/g,'\\\\');
      el.textContent = _unesc;
      el.dataset.lxSrc = _unesc;
    }`
        );
        changed = true;
    }

    if (changed) fs.writeFileSync(DIST_RUNTIME, src, 'utf8');

    // Re-compile all widget .lumex files after a full SDK rebuild
    const libDir = path.join(__dirname, 'lumex_projects', 'lumex_ide', 'lib');
    if (fs.existsSync(libDir)) {
        (function recompileWidgets(dir) {
            for (const entry of fs.readdirSync(dir, { withFileTypes: true })) {
                if (entry.isDirectory()) { recompileWidgets(path.join(dir, entry.name)); continue; }
                if (!entry.name.endsWith('.lumex')) continue;
                const fullPath = path.join(dir, entry.name);
                try {
                    const src = fs.readFileSync(fullPath, 'utf8');
                    const compiled = compileLumexWidget(src);
                    if (!compiled) continue;
                    const m = src.match(/^ui\s+(\w+)/m);
                    if (m) patchAppJsWidget(m[1], compiled);
                } catch (_) {}
            }
        })(libDir);
    }
}

const { exec } = require('child_process');
let _sdkProc = null;

function killPort8081(cb) {
    exec('for /f "tokens=5" %a in (\'netstat -ano ^| findstr ":8081 "\') do taskkill /PID %a /F 2>nul', () => cb());
}

function triggerRebuild() {
    if (_rebuilding) return;
    _rebuilding = true;
    console.log('[hot-reload] rebuilding...');
    const sdkBin = path.join(__dirname, 'sdk-rust', 'target', 'debug', 'lumex-sdk.exe');
    const projectDir = path.join(__dirname, 'lumex_projects', 'lumex_ide');

    // Kill existing SDK process
    if (_sdkProc) { try { _sdkProc.kill(); } catch (_) {} _sdkProc = null; }
    killPort8081(function() {
        setTimeout(function() {
            const child = execFile(sdkBin, ['run', 'web'], { cwd: projectDir });
            _sdkProc = child;
            // The SDK compiles immediately on start; watch app.js for first write to know it's done
            const appJs = path.join(projectDir, 'dist', 'web', 'release', 'app.js');
            let done = false;
            function finish() {
                if (done) return;
                done = true;
                applyRuntimePatches();
                _reloadToken = Date.now();
                _rebuilding = false;
                console.log('[hot-reload] rebuild complete, token=' + _reloadToken);
            }
            // Poll app.js mtime — changes when SDK writes it
            const startMtime = fs.existsSync(appJs) ? fs.statSync(appJs).mtimeMs : 0;
            let polls = 0;
            const poll = setInterval(function() {
                polls++;
                if (polls > 40) { clearInterval(poll); finish(); return; } // 10s timeout
                if (fs.existsSync(appJs) && fs.statSync(appJs).mtimeMs > startMtime) {
                    clearInterval(poll);
                    setTimeout(finish, 200); // small settle delay
                }
            }, 250);
            child.on('error', function(e) {
                clearInterval(poll);
                _rebuilding = false;
                console.warn('[hot-reload] SDK error:', e.message);
            });
        }, 400);
    });
}

// Watch .lumex source files
(function startWatcher() {
    const watchDir = path.join(__dirname, 'lumex_projects', 'lumex_ide', 'lib');
    if (!fs.existsSync(watchDir)) return;
    try {
        fs.watch(watchDir, { recursive: true }, (eventType, filename) => {
            if (!filename || !filename.endsWith('.lumex')) return;
            clearTimeout(_rebuildTimer);
            _rebuildTimer = setTimeout(() => {
                const fullPath = path.join(watchDir, filename);
                if (!fs.existsSync(fullPath)) return;
                const src = fs.readFileSync(fullPath, 'utf8');
                // Try direct compile first (instant, no SDK needed)
                const compiled = compileLumexWidget(src);
                if (compiled) {
                    const uiMatch = src.match(/^ui\s+(\w+)/m);
                    const uiName = uiMatch ? uiMatch[1] : null;
                    if (uiName && patchAppJsWidget(uiName, compiled)) {
                        _reloadToken = Date.now();
                        console.log('[hot-reload] compiled', uiName, 'directly, token=' + _reloadToken);
                        return;
                    }
                }
                // Fall back to full SDK rebuild for non-widget files
                triggerRebuild();
            }, 400);
        });
        console.log('[hot-reload] watching', watchDir);
    } catch (e) {
        console.warn('[hot-reload] watcher failed:', e.message);
    }
})();

app.get('/api/reload-token', (req, res) => {
    res.setHeader('Cache-Control', 'no-store');
    res.json({ token: _reloadToken, rebuilding: _rebuilding });
});

app.post('/api/reload-trigger', (req, res) => {
    clearTimeout(_rebuildTimer);
    triggerRebuild();
    res.json({ ok: true });
});

app.post('/api/reload-now', (req, res) => {
    _reloadToken = Date.now();
    res.json({ ok: true, token: _reloadToken });
});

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

const DEVICE_PACKS_DIR = path.join(__dirname, 'public', 'device-packs');
const DEVICE_PACK_ID_RE = /^[a-z0-9][a-z0-9_-]*$/i;

function readDevicePackCatalogFile() {
    try {
        const catalog = JSON.parse(fs.readFileSync(path.join(DEVICE_PACKS_DIR, 'catalog.json'), 'utf8'));
        const registryUrl = String(process.env.LUMEX_DEVICE_PACK_REGISTRY_URL || '').trim().replace(/\/+$/, '');
        return { ...catalog, registryUrl, remoteRegistryEnabled: Boolean(registryUrl) };
    } catch (error) {
        return { schema: 'lumex-device-pack-catalog/1', registryUrl: '', remoteRegistryEnabled: false, packs: [], error: error.message };
    }
}

app.get('/api/device-packs/catalog', (req, res) => {
    res.json({ success: true, ...readDevicePackCatalogFile() });
});

app.get('/api/device-packs/:id', (req, res) => {
    const id = String(req.params.id || '');
    if (!DEVICE_PACK_ID_RE.test(id)) {
        res.status(400).json({ success: false, error: 'Invalid device pack id' });
        return;
    }
    try {
        const pack = JSON.parse(fs.readFileSync(path.join(DEVICE_PACKS_DIR, `${id}.json`), 'utf8'));
        res.setHeader('Cache-Control', 'public, max-age=3600');
        res.json({ success: true, pack });
    } catch (error) {
        res.status(404).json({ success: false, error: `Device pack '${id}' not found` });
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
    const key = String(target || '').toLowerCase();
    const specs = [
        [key.startsWith('android'), 'android', 'material3', 'stack', 'mobile', 'gesture', 'Material 3 / Android'],
        [key.startsWith('ios'), 'ios', 'cupertino', 'stack', 'mobile', 'swipe-back', 'UIKit / iOS'],
        [key.startsWith('harmony'), 'harmonyos', 'arkui', 'stack', 'mobile', 'gesture', 'ArkUI / HarmonyOS'],
        [key.startsWith('win'), 'windows', 'fluent', 'split-pane', 'desktop', 'breadcrumb', 'WinUI 3 / Windows'],
        [key.startsWith('mac'), 'macos', 'appkit', 'split-pane', 'desktop', 'sidebar', 'AppKit / macOS'],
        [key === 'linux', 'linux', 'gtk', 'split-pane', 'desktop', 'sidebar', 'GTK / Linux'],
        [key.startsWith('web') || key === 'pwa', 'web', 'chromium', 'browser', 'web', 'browser-chrome', 'Chromium / Web'],
        [key.startsWith('embed'), 'embedded', 'embedded', 'terminal', 'embedded', 'none', 'Zero-GC / Embedded']
    ];
    const [, platform, family, layout, density, navigationStyle, engine] = specs.find(spec => spec[0])
        || [null, 'custom', 'lumex', 'stack', 'mobile', 'gesture', 'Lumex Native Runtime'];
    return {
        version: 'lumex-ui-theme/1',
        source: 'lumex-node-server-fallback',
        target: target || 'Android',
        platform,
        family,
        layout,
        density,
        navigation: navigationStyle,
        navigationStyle,
        engine,
        tokens: {},
        capabilities: {}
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
            native_codegen_status: 'not_attempted',
            native_target_triple: null,
            native_artifact_format: null,
            native_artifact_base64: null,
            native_diagnostics: [],
            native_ui_theme: fallbackNativeUiTheme(req.body && req.body.target)
        });
    });
});

function rustEmulatorUnavailable(message) {
    return {
        error: message,
        width_px: 0,
        height_px: 0,
        rgba_base64: '',
        panels: [],
        active_panel: 0,
        tap_count: 0,
        engine: 'unavailable'
    };
}

function rustBackendUrl() {
    return process.env.LUMEX_RUST_EMULATOR_URL
        || (process.env.LUMEX_RUST_COMPILE_URL || 'http://127.0.0.1:8081/api/compile').replace(/\/api\/compile\/?$/, '')
        || 'http://127.0.0.1:8081';
}

function proxyToRustJson(req, res, route, method = 'GET') {
    const url = `${rustBackendUrl().replace(/\/$/, '')}${route}`;
    const options = { method, headers: {} };
    if (method !== 'GET' && method !== 'HEAD') {
        options.headers['Content-Type'] = 'application/json';
        options.body = JSON.stringify(req.body || {});
    }
    fetch(url, options)
        .then(async response => {
            const text = await response.text();
            let payload = null;
            try { payload = text ? JSON.parse(text) : null; } catch (_) { payload = null; }
            if (!payload || typeof payload !== 'object') {
                res.status(503).json({ success: false, error: `Rust backend returned HTTP ${response.status}${text ? `: ${text.slice(0, 160)}` : ' with an empty response'}.` });
                return;
            }
            res.status(response.status).json(payload);
        })
        .catch(error => res.status(503).json({ success: false, error: `Rust backend unavailable: ${error.message}` }));
}

function proxyToRustEmulator(req, res, route) {
    const url = `${rustBackendUrl().replace(/\/$/, '')}${route}`;
    fetch(url, {
        method: 'POST',
        headers: { 'Content-Type': 'application/json' },
        body: JSON.stringify(req.body || {})
    }).then(async response => {
        const text = await response.text();
        let payload = null;
        try { payload = text ? JSON.parse(text) : null; } catch (_) { payload = null; }
        if (!payload || !payload.rgba_base64) {
            const hint = response.status === 404
                ? 'Rust emulator backend is running an outdated build; restart sdk-rust with the latest code.'
                : `Rust emulator backend returned HTTP ${response.status}${text ? `: ${text.slice(0, 160)}` : ' with an empty response'}.`;
            res.status(503).json(rustEmulatorUnavailable(hint));
            return;
        }
        res.status(response.status).json(payload);
    }).catch(error => {
        res.status(503).json(rustEmulatorUnavailable(`Rust emulator backend unavailable: ${error.message}`));
    });
}

const GITHUB_AUTH_DIR = path.join(os.homedir(), '.lumex');
const GITHUB_AUTH_FILE = path.join(GITHUB_AUTH_DIR, 'github-auth.bin');
let githubSessionToken = '';
let githubSessionPersisted = false;

function githubSafeStorage() {
    try {
        const electron = require('electron');
        if (electron && electron.safeStorage && electron.safeStorage.isEncryptionAvailable()) return electron.safeStorage;
    } catch (_) {}
    return null;
}

function maskGithubToken(token) {
    const value = String(token || '').trim();
    if (!value) return '';
    if (value.length <= 8) return '****';
    return `${value.slice(0, 4)}...${value.slice(-4)}`;
}

function readGithubSessionToken() {
    if (githubSessionToken) return githubSessionToken;
    try {
        if (!fs.existsSync(GITHUB_AUTH_FILE)) return '';
        const encrypted = fs.readFileSync(GITHUB_AUTH_FILE);
        const storage = githubSafeStorage();
        if (!storage) return '';
        githubSessionToken = storage.decryptString(encrypted).toString('utf8').trim();
        githubSessionPersisted = Boolean(githubSessionToken);
    } catch (_) {
        githubSessionToken = '';
        githubSessionPersisted = false;
    }
    return githubSessionToken;
}

function writeGithubSessionToken(token) {
    const value = String(token || '').trim();
    if (!value) return false;
    githubSessionToken = value;
    const storage = githubSafeStorage();
    if (!storage) {
        githubSessionPersisted = false;
        return false;
    }
    try {
        fs.mkdirSync(GITHUB_AUTH_DIR, { recursive: true });
        fs.writeFileSync(GITHUB_AUTH_FILE, storage.encryptString(value), { mode: 0o600 });
        githubSessionPersisted = true;
    } catch (_) {
        githubSessionPersisted = false;
    }
    return githubSessionPersisted;
}

function clearGithubSessionToken() {
    githubSessionToken = '';
    githubSessionPersisted = false;
    try { fs.unlinkSync(GITHUB_AUTH_FILE); } catch (_) {}
}

function githubOAuthClientId() {
    return String(process.env.GITHUB_OAUTH_CLIENT_ID || process.env.LUMEX_GITHUB_CLIENT_ID || process.env.GH_CLIENT_ID || '').trim();
}

let githubOAuthStateValue = '';
let githubDeviceFlow = null;

function githubElectron() {
    try {
        const electron = require('electron');
        if (electron && electron.shell) return electron;
    } catch (_) {}
    return null;
}

function githubOAuthClientSecret() {
    return String(process.env.GITHUB_OAUTH_CLIENT_SECRET || process.env.LUMEX_GITHUB_CLIENT_SECRET || '').trim();
}

function githubDeviceClientId() {
    return githubOAuthClientId() || String(process.env.GITHUB_DEVICE_CLIENT_ID || '').trim();
}

function githubOAuthRedirectUri() {
    const configured = String(process.env.GITHUB_OAUTH_REDIRECT_URI || '').trim();
    if (configured) return configured;
    const port = activeServerPort || process.env.PORT || 8080;
    return `http://127.0.0.1:${port}/api/auth/github/callback`;
}

function normalizeGithubRepoName(value) {
    return String(value || '')
        .trim()
        .replace(/[^a-zA-Z0-9_.-]+/g, '-')
        .replace(/-+/g, '-')
        .replace(/^-+|-+$/g, '')
        .slice(0, 100);
}

function githubHtmlEscape(value) {
    return String(value || '').replace(/[&<>"']/g, char => ({
        '&': '&amp;',
        '<': '&lt;',
        '>': '&gt;',
        '"': '&quot;',
        "'": '&#39;'
    })[char]);
}

function githubEffectiveToken() {
    return readGithubSessionToken() || String(process.env.GITHUB_TOKEN || process.env.GH_TOKEN || '').trim();
}

async function githubApiRequest(method, endpoint, body) {
    const token = githubEffectiveToken();
    if (!token) throw new Error('GitHub authentication is required.');
    const options = {
        method,
        headers: {
            Accept: 'application/vnd.github+json',
            Authorization: `Bearer ${token}`,
            'Content-Type': 'application/json',
            'User-Agent': 'Lumex-IDE'
        }
    };
    if (body !== undefined) options.body = JSON.stringify(body);
    const response = await fetch(`https://api.github.com${endpoint}`, options);
    const text = await response.text();
    let data = null;
    try { data = text ? JSON.parse(text) : null; } catch (_) { data = null; }
    if (!response.ok) {
        const message = data && data.message ? data.message : `GitHub API returned HTTP ${response.status}`;
        const error = new Error(message);
        error.status = response.status;
        error.payload = data;
        throw error;
    }
    return data;
}

function githubRepoSummary(repo) {
    if (!repo || typeof repo !== 'object') return null;
    const owner = repo.owner && repo.owner.login ? repo.owner.login : String(repo.full_name || '').split('/')[0];
    return {
        name: repo.name,
        full_name: repo.full_name,
        owner: { login: owner },
        private: Boolean(repo.private),
        html_url: repo.html_url,
        clone_url: repo.clone_url,
        default_branch: repo.default_branch || 'main'
    };
}

function githubSessionState() {
    const token = readGithubSessionToken();
    return {
        success: true,
        authenticated: Boolean(token),
        masked: maskGithubToken(token),
        source: token ? 'session' : 'none',
        persisted: githubSessionPersisted,
        oauth_client_configured: Boolean(githubOAuthClientId() && githubOAuthClientSecret()),
        device_client_configured: Boolean(githubDeviceClientId()),
        auth_mode: githubDeviceClientId() ? 'device' : 'unconfigured',
        oauth_client_id: githubOAuthClientId(),
        oauth_redirect_uri: githubOAuthRedirectUri(),
        login_hint_supported: true,
        password_handled_by_github: true,
        per_user_email_login: true
    };
}

app.get('/api/auth/github/session/status', (req, res) => res.json(githubSessionState()));
app.post('/api/auth/github/session', (req, res) => {
    const token = String(req.body?.token || '').trim();
    if (!token) {
        res.status(422).json({ success: false, error: 'token is required.' });
        return;
    }
    writeGithubSessionToken(token);
    res.json(githubSessionState());
});
app.post('/api/auth/github/session/logout', (req, res) => {
    clearGithubSessionToken();
    res.json(githubSessionState());
});
app.get('/api/auth/github/oauth/config', (req, res) => res.json({
    success: true,
    configured: Boolean(githubDeviceClientId()),
    mode: githubDeviceClientId() ? 'device' : 'unconfigured',
    client_id: githubOAuthClientId(),
    client_secret_configured: Boolean(githubOAuthClientSecret()),
    device_client_configured: Boolean(githubDeviceClientId()),
    redirect_uri: githubOAuthRedirectUri(),
    login_hint_supported: true,
    password_handled_by_github: true,
    per_user_email_login: true
}));
app.post('/api/auth/github/device/start', async (req, res) => {
    const clientId = String(req.body?.client_id || '').trim() || githubDeviceClientId();
    if (!clientId) {
        res.status(422).json({ success: false, error: 'GitHub device sign-in needs a one-time OAuth App client ID. Set GITHUB_OAUTH_CLIENT_ID in the host environment.' });
        return;
    }
    const email = String(req.body?.email || '').trim();
    const params = { client_id: clientId, scope: 'repo workflow user:email' };
    try {
        const response = await fetch('https://github.com/login/device/code', {
            method: 'POST',
            headers: { Accept: 'application/json', 'Content-Type': 'application/json' },
            body: JSON.stringify(params)
        });
        const text = await response.text();
        let payload = null;
        try { payload = text ? JSON.parse(text) : null; } catch (_) { payload = null; }
        if (!payload) payload = Object.fromEntries(new URLSearchParams(text));
        if (!response.ok || !payload.device_code) {
            throw new Error(payload.error_description || payload.error || `GitHub device code request failed (HTTP ${response.status})`);
        }
        const verificationUri = String(payload.verification_uri || 'https://github.com/login/device');
        let verificationUrl = String(payload.verification_uri_complete || verificationUri);
        if (email) verificationUrl += `${verificationUrl.includes('?') ? '&' : '?'}login=${encodeURIComponent(email)}`;
        githubDeviceFlow = {
            clientId,
            deviceCode: String(payload.device_code),
            interval: Math.max(5, Number(payload.interval || 5)),
            expiresIn: Number(payload.expires_in || 900)
        };
        let opened = false;
        const electron = githubElectron();
        if (electron && electron.shell && typeof electron.shell.openExternal === 'function') {
            Promise.resolve(electron.shell.openExternal(verificationUrl)).then(() => { opened = true; }).catch(() => {});
            opened = true;
        }
        res.json({
            success: true,
            device: {
                user_code: String(payload.user_code || ''),
                verification_uri: verificationUri,
                verification_url: verificationUrl,
                interval: githubDeviceFlow.interval,
                expires_in: githubDeviceFlow.expiresIn
            },
            opened,
            email
        });
    } catch (error) {
        res.status(502).json({ success: false, error: error.message });
    }
});
app.post('/api/auth/github/device/poll', async (req, res) => {
    const clientId = String(req.body?.client_id || '').trim() || githubDeviceFlow?.clientId || githubDeviceClientId();
    const deviceCode = String(req.body?.device_code || '').trim() || githubDeviceFlow?.deviceCode || '';
    if (!clientId || !deviceCode) {
        res.status(422).json({ success: false, error: 'Start GitHub device sign-in before checking authorization.' });
        return;
    }
    try {
        const response = await fetch('https://github.com/login/oauth/access_token', {
            method: 'POST',
            headers: { Accept: 'application/json', 'Content-Type': 'application/json' },
            body: JSON.stringify({
                client_id: clientId,
                device_code: deviceCode,
                grant_type: 'urn:ietf:params:oauth:grant-type:device_code'
            })
        });
        const text = await response.text();
        let payload = null;
        try { payload = text ? JSON.parse(text) : null; } catch (_) { payload = null; }
        if (!payload) payload = Object.fromEntries(new URLSearchParams(text));
        const token = String(payload.access_token || '').trim();
        if (token) {
            writeGithubSessionToken(token);
            githubDeviceFlow = null;
            res.json({ success: true, state: githubSessionState() });
            return;
        }
        const errorCode = String(payload.error || '').trim();
        if (errorCode === 'authorization_pending' || errorCode === 'slow_down') {
            res.json({
                success: false,
                pending: true,
                error: errorCode,
                interval: Math.max(5, Number(req.body?.interval || githubDeviceFlow?.interval || 5) + (errorCode === 'slow_down' ? 5 : 0))
            });
            return;
        }
        githubDeviceFlow = null;
        res.status(502).json({ success: false, error: payload.error_description || errorCode || `GitHub device authorization failed (HTTP ${response.status})` });
    } catch (error) {
        githubDeviceFlow = null;
        res.status(502).json({ success: false, error: error.message });
    }
});
app.post('/api/auth/github/login', (req, res) => {
    const clientId = githubOAuthClientId();
    const clientSecret = githubOAuthClientSecret();
    if (!clientId || !clientSecret) {
        res.status(422).json({ success: false, error: 'Set GITHUB_OAUTH_CLIENT_ID and GITHUB_OAUTH_CLIENT_SECRET before signing in.' });
        return;
    }
    const state = crypto.randomBytes(16).toString('hex');
    githubOAuthStateValue = state;
    const params = new URLSearchParams({
        client_id: clientId,
        redirect_uri: githubOAuthRedirectUri(),
        scope: 'repo workflow user:email',
        state
    });
    const email = String(req.body?.email || '').trim();
    if (email) params.set('login', email);
    const authUrl = `https://github.com/login/oauth/authorize?${params.toString()}`;
    const electron = githubElectron();
    let opened = false;
    if (electron && electron.shell && typeof electron.shell.openExternal === 'function') {
        Promise.resolve(electron.shell.openExternal(authUrl)).then(() => { opened = true; }).catch(() => {});
        opened = true;
    }
    res.json({ success: true, auth_url: authUrl, opened, redirect_uri: githubOAuthRedirectUri() });
});
app.get('/api/auth/github/callback', async (req, res) => {
    const code = String(req.query.code || '').trim();
    const state = String(req.query.state || '').trim();
    const clientId = githubOAuthClientId();
    const clientSecret = githubOAuthClientSecret();
    const respond = (status, ok, message) => {
        res.status(status).type('html').send(`<!doctype html><html><head><meta charset="utf-8"><title>Lumex GitHub sign-in</title><style>body{font-family:system-ui,sans-serif;background:#0f172a;color:#e2e8f0;display:grid;place-items:center;min-height:100vh;margin:0}.card{background:#020617;border:1px solid #334155;border-radius:16px;padding:28px;max-width:460px;text-align:center}h1{font-size:18px;margin:0 0 10px}p{font-size:13px;color:#94a3b8;line-height:1.6}</style></head><body><div class="card"><h1>${ok ? 'GitHub sign-in complete' : 'GitHub sign-in failed'}</h1><p>${githubHtmlEscape(message)}</p></div></body></html>`);
    };
    if (!state || state !== githubOAuthStateValue) {
        respond(400, false, 'The sign-in session could not be verified. Close this window and try again from Lumex.');
        return;
    }
    if (!code || !clientId || !clientSecret) {
        githubOAuthStateValue = '';
        respond(422, false, 'GitHub did not return an authorization code, or the OAuth app is not configured.');
        return;
    }
    try {
        const response = await fetch('https://github.com/login/oauth/access_token', {
            method: 'POST',
            headers: { Accept: 'application/json', 'Content-Type': 'application/json' },
            body: JSON.stringify({
                client_id: clientId,
                client_secret: clientSecret,
                code,
                redirect_uri: githubOAuthRedirectUri()
            })
        });
        const text = await response.text();
        let payload = null;
        try { payload = text ? JSON.parse(text) : null; } catch (_) { payload = null; }
        if (!payload) payload = Object.fromEntries(new URLSearchParams(text));
        const token = String(payload.access_token || '').trim();
        if (!token) throw new Error(payload.error_description || payload.error || 'GitHub did not return an access token.');
        writeGithubSessionToken(token);
        githubOAuthStateValue = '';
        respond(200, true, 'You can close this window and return to Lumex. The project repository will be checked automatically.');
    } catch (error) {
        githubOAuthStateValue = '';
        respond(502, false, error.message);
    }
});
app.get('/api/github/user', async (req, res) => {
    try {
        const user = await githubApiRequest('GET', '/user');
        res.json({ success: true, login: user.login, email: user.email || '', name: user.name || '', avatar_url: user.avatar_url || '' });
    } catch (error) {
        res.status(error.status || 502).json({ success: false, error: error.message });
    }
});
app.get('/api/github/user/email', async (req, res) => {
    try {
        const user = await githubApiRequest('GET', '/user');
        let email = String(user.email || '').trim();
        if (!email) {
            try {
                const emails = await githubApiRequest('GET', '/user/emails');
                const primary = Array.isArray(emails) ? emails.find(item => item.primary && item.verified) || emails.find(item => item.primary) : null;
                email = String(primary?.email || '').trim();
            } catch (_) {}
        }
        res.json({ success: true, email, login: user.login || '', name: user.name || '' });
    } catch (error) {
        res.status(error.status || 502).json({ success: false, error: error.message });
    }
});
app.get('/api/github/repos', async (req, res) => {
    try {
        const repos = await githubApiRequest('GET', '/user/repos?per_page=100&affiliation=owner,collaborator,organization_member&sort=updated');
        res.json({ success: true, repositories: (Array.isArray(repos) ? repos : []).map(githubRepoSummary).filter(Boolean) });
    } catch (error) {
        res.status(error.status || 502).json({ success: false, error: error.message });
    }
});
app.get('/api/github/repos/check', async (req, res) => {
    try {
        const user = await githubApiRequest('GET', '/user');
        const name = normalizeGithubRepoName(req.query.name || req.query.project_name || 'lumex-project') || 'lumex-project';
        const owner = user.login;
        try {
            const repo = await githubApiRequest('GET', `/repos/${encodeURIComponent(owner)}/${encodeURIComponent(name)}`);
            res.json({ success: true, exists: true, requested_name: name, repository: githubRepoSummary(repo) });
        } catch (error) {
            if (error.status !== 404) throw error;
            res.json({ success: true, exists: false, requested_name: name, owner: { login: owner } });
        }
    } catch (error) {
        res.status(error.status || 502).json({ success: false, error: error.message });
    }
});
app.post('/api/github/repos/create', async (req, res) => {
    const requestedName = normalizeGithubRepoName(req.body?.name || 'lumex-project') || 'lumex-project';
    const isPrivate = Boolean(req.body?.private);
    try {
        const repo = await githubApiRequest('POST', '/user/repos', {
            name: requestedName,
            private: isPrivate,
            description: 'Lumex project workspace',
            auto_init: false
        });
        const summary = githubRepoSummary(repo);
        const owner = summary.owner.login;
        const branch = summary.default_branch || 'main';
        const workflowErrors = [];
        try {
            await githubApiRequest('PUT', `/repos/${encodeURIComponent(owner)}/${encodeURIComponent(requestedName)}/contents/README.md`, {
                message: 'Initialize Lumex project',
                content: Buffer.from(`# ${requestedName}\n\nCreated by Lumex IDE.\n`, 'utf8').toString('base64'),
                branch
            });
        } catch (error) {
            workflowErrors.push(`README: ${error.message}`);
        }
        try {
            const workflowPath = path.join(__dirname, '.github', 'workflows', 'lumex-multi-target-ci.yml');
            const workflowContent = fs.readFileSync(workflowPath, 'utf8');
            await githubApiRequest('PUT', `/repos/${encodeURIComponent(owner)}/${encodeURIComponent(requestedName)}/contents/.github/workflows/lumex-multi-target-ci.yml`, {
                message: 'Add Lumex multi-target CI workflow',
                content: Buffer.from(workflowContent, 'utf8').toString('base64'),
                branch
            });
        } catch (error) {
            workflowErrors.push(`workflow: ${error.message}`);
        }
        res.json({
            success: true,
            exists: true,
            requested_name: requestedName,
            repository: summary,
            workflow: {
                initialized: workflowErrors.length === 0,
                path: '.github/workflows/lumex-multi-target-ci.yml',
                errors: workflowErrors
            }
        });
    } catch (error) {
        res.status(error.status || 502).json({ success: false, error: error.message });
    }
});
app.post('/api/github/workflow/install', async (req, res) => {
    const owner = String(req.body?.owner || '').trim();
    const repo = String(req.body?.repo || '').trim();
    const branch = String(req.body?.branch || 'main').trim() || 'main';
    if (!owner || !repo) {
        res.status(422).json({ success: false, error: 'owner and repo are required.' });
        return;
    }
    try {
        const workflowPath = path.join(__dirname, '.github', 'workflows', 'lumex-multi-target-ci.yml');
        const workflowContent = fs.readFileSync(workflowPath, 'utf8');
        const contentsPath = `/repos/${encodeURIComponent(owner)}/${encodeURIComponent(repo)}/contents/.github/workflows/lumex-multi-target-ci.yml`;
        let sha = '';
        try {
            const existing = await githubApiRequest('GET', `${contentsPath}?ref=${encodeURIComponent(branch)}`);
            sha = existing?.sha || '';
        } catch (error) {
            if (error.status !== 404) throw error;
        }
        const body = {
            message: 'Update Lumex multi-target CI workflow',
            content: Buffer.from(workflowContent, 'utf8').toString('base64'),
            branch
        };
        if (sha) body.sha = sha;
        const result = await githubApiRequest('PUT', contentsPath, body);
        res.json({ success: true, owner, repo, branch, path: '.github/workflows/lumex-multi-target-ci.yml', sha: result?.content?.sha || sha });
    } catch (error) {
        res.status(error.status || 502).json({ success: false, error: error.message });
    }
});

function githubSyncFilePath(value) {
    const normalized = String(value || '').replace(/\\/g, '/').replace(/^\/+/, '').trim();
    if (!normalized || normalized.length > 300) return '';
    const parts = normalized.split('/');
    if (parts.some(part => !part || part === '.' || part === '..')) return '';
    return normalized;
}

function githubSensitiveProjectPath(filePath) {
    return /(^|\/)\.env(\..*)?$/i.test(filePath)
        || /(^|\/)(\.npmrc|\.pypirc|\.netrc|\.git-credentials|id_rsa|id_ed25519)$/i.test(filePath)
        || /\.(pem|key|p12|pfx)$/i.test(filePath)
        || /(^|\/)\.ssh\//i.test(filePath);
}

function githubSyncableTextPath(filePath) {
    if (githubSensitiveProjectPath(filePath)) return false;
    if (/(^|\/)(\.git|node_modules|target|dist|build|__pycache__|\.venv)\//i.test(filePath)) return false;
    return /\.(lumex|rs|txt|md|json|toml|js|jsx|ts|tsx|css|scss|html|htm|xml|sql|py|go|java|kt|kts|swift|c|h|cc|cpp|hpp|cs|rb|php|sh|bash|ps1|yml|yaml|lock|csv|svg|gitignore)$/i.test(filePath)
        || /(^|\/)(LICENSE|Makefile|Dockerfile)$/i.test(filePath);
}

function githubBranchRefPath(owner, repo, branch) {
    return `/repos/${encodeURIComponent(owner)}/${encodeURIComponent(repo)}/git/ref/heads/${branch.split('/').map(encodeURIComponent).join('/')}`;
}

async function githubResolveBranchSha(owner, repo, branch) {
    try {
        const ref = await githubApiRequest('GET', githubBranchRefPath(owner, repo, branch));
        return ref?.object?.sha || '';
    } catch (error) {
        if (error.status !== 404) throw error;
        const repoInfo = await githubApiRequest('GET', `/repos/${encodeURIComponent(owner)}/${encodeURIComponent(repo)}`);
        const defaultBranch = String(repoInfo?.default_branch || 'main');
        const defaultRef = await githubApiRequest('GET', githubBranchRefPath(owner, repo, defaultBranch));
        const sha = defaultRef?.object?.sha || '';
        if (!sha) throw new Error(`Could not resolve branch ${branch}.`);
        await githubApiRequest('POST', `/repos/${encodeURIComponent(owner)}/${encodeURIComponent(repo)}/git/refs`, {
            ref: `refs/heads/${branch}`,
            sha
        });
        return sha;
    }
}

async function githubCommitWorkspaceFiles(req, res, label) {
    const owner = String(req.body?.owner || '').trim();
    const repo = String(req.body?.repo || '').trim();
    const branch = String(req.body?.branch || 'main').trim() || 'main';
    const message = String(req.body?.message || '').trim() || `Lumex IDE: ${label.toLowerCase()} project files`;
    const files = Array.isArray(req.body?.files) ? req.body.files : [];
    if (!owner || !repo || !files.length) {
        res.status(422).json({ success: false, error: 'owner, repo and files are required.' });
        return;
    }
    try {
        const prepared = [];
        const skipped = [];
        for (const file of files.slice(0, 500)) {
            const filePath = githubSyncFilePath(file?.path);
            const content = String(file?.content ?? '');
            if (!filePath || githubSensitiveProjectPath(filePath) || Buffer.byteLength(content, 'utf8') > 2 * 1024 * 1024) {
                skipped.push(file?.path || '');
                continue;
            }
            prepared.push({ path: filePath, content });
        }
        if (!prepared.length) {
            res.status(422).json({ success: false, error: 'No safe text files were available to commit.' });
            return;
        }
        const baseSha = await githubResolveBranchSha(owner, repo, branch);
        const baseCommit = await githubApiRequest('GET', `/repos/${encodeURIComponent(owner)}/${encodeURIComponent(repo)}/git/commits/${encodeURIComponent(baseSha)}`);
        const treeEntries = await Promise.all(prepared.map(async file => {
            const blob = await githubApiRequest('POST', `/repos/${encodeURIComponent(owner)}/${encodeURIComponent(repo)}/git/blobs`, {
                content: Buffer.from(file.content, 'utf8').toString('base64'),
                encoding: 'base64'
            });
            return { path: file.path, mode: '100644', type: 'blob', sha: blob.sha };
        }));
        const tree = await githubApiRequest('POST', `/repos/${encodeURIComponent(owner)}/${encodeURIComponent(repo)}/git/trees`, {
            base_tree: baseCommit?.tree?.sha || '',
            tree: treeEntries
        });
        const commit = await githubApiRequest('POST', `/repos/${encodeURIComponent(owner)}/${encodeURIComponent(repo)}/git/commits`, {
            message,
            tree: tree.sha,
            parents: [baseSha]
        });
        await githubApiRequest('PATCH', githubBranchRefPath(owner, repo, branch).replace('/git/ref/', '/git/refs/'), {
            sha: commit.sha,
            force: false
        });
        res.json({
            success: true,
            action: label.toLowerCase(),
            owner,
            repo,
            branch,
            files_written: prepared.length,
            skipped,
            commit: { sha: commit.sha, message: commit.message || message, html_url: commit.html_url || `https://github.com/${owner}/${repo}/commit/${commit.sha}` }
        });
    } catch (error) {
        res.status(error.status || 502).json({ success: false, error: error.message });
    }
}

app.post('/api/github/project/commit', (req, res) => githubCommitWorkspaceFiles(req, res, 'Commit'));
app.post('/api/github/project/push', (req, res) => githubCommitWorkspaceFiles(req, res, 'Push'));

app.post('/api/github/project/pull', async (req, res) => {
    const owner = String(req.body?.owner || '').trim();
    const repo = String(req.body?.repo || '').trim();
    const branch = String(req.body?.branch || 'main').trim() || 'main';
    if (!owner || !repo) {
        res.status(422).json({ success: false, error: 'owner and repo are required.' });
        return;
    }
    try {
        const commitSha = await githubResolveBranchSha(owner, repo, branch);
        const commit = await githubApiRequest('GET', `/repos/${encodeURIComponent(owner)}/${encodeURIComponent(repo)}/git/commits/${encodeURIComponent(commitSha)}`);
        const tree = await githubApiRequest('GET', `/repos/${encodeURIComponent(owner)}/${encodeURIComponent(repo)}/git/trees/${encodeURIComponent(commit?.tree?.sha || commitSha)}?recursive=1`);
        const entries = (Array.isArray(tree?.tree) ? tree.tree : []).filter(item => item?.type === 'blob' && githubSyncableTextPath(String(item.path || '')) && Number(item.size || 0) <= 2 * 1024 * 1024).slice(0, 500);
        const files = await Promise.all(entries.map(async item => {
            const blob = await githubApiRequest('GET', `/repos/${encodeURIComponent(owner)}/${encodeURIComponent(repo)}/git/blobs/${encodeURIComponent(item.sha)}`);
            if (blob?.encoding !== 'base64' || typeof blob?.content !== 'string') return null;
            return { path: String(item.path), content: Buffer.from(blob.content, 'base64').toString('utf8') };
        }));
        res.json({
            success: true,
            owner,
            repo,
            branch,
            commit_sha: commitSha,
            files: files.filter(Boolean)
        });
    } catch (error) {
        res.status(error.status || 502).json({ success: false, error: error.message });
    }
});

function githubWorkflowRunSummary(run) {
    if (!run || typeof run !== 'object') return null;
    return {
        id: run.id,
        name: run.name || '',
        display_title: run.display_title || '',
        status: run.status || '',
        conclusion: run.conclusion || '',
        html_url: run.html_url || '',
        created_at: run.created_at || '',
        run_started_at: run.run_started_at || '',
        updated_at: run.updated_at || '',
        event: run.event || '',
        head_branch: run.head_branch || '',
        actor: run.actor?.login || ''
    };
}

function githubWorkflowStepSummary(step) {
    if (!step || typeof step !== 'object') return null;
    return {
        number: step.number,
        name: step.name || '',
        status: step.status || '',
        conclusion: step.conclusion || '',
        started_at: step.started_at || '',
        completed_at: step.completed_at || ''
    };
}

function githubWorkflowProgress(run, jobs) {
    const steps = jobs.flatMap(job => Array.isArray(job.steps) ? job.steps : []);
    const usingSteps = steps.length > 0;
    const items = usingSteps ? steps : jobs;
    const total = items.length;
    const completed = items.filter(item => item.status === 'completed' || Boolean(item.conclusion)).length;
    let percent = total > 0 ? Math.round((completed / total) * 100) : 0;
    if (run?.status === 'completed') percent = run.conclusion === 'success' ? 100 : Math.max(percent, 96);
    else if (percent === 0 && run?.status === 'in_progress') percent = 8;
    else if (percent === 0 && run?.status === 'queued') percent = 2;
    const currentItem = items.find(item => item.status === 'in_progress') || items.find(item => !item.status || item.status === 'queued');
    return {
        completed,
        total,
        percent: Math.max(0, Math.min(100, percent)),
        current_step: currentItem?.name || ''
    };
}

app.get('/api/github/workflow/runs', async (req, res) => {
    const owner = String(req.query.owner || '').trim();
    const repo = String(req.query.repo || '').trim();
    const workflowId = String(req.query.workflow_id || '').trim();
    if (!owner || !repo || !workflowId) {
        res.status(422).json({ success: false, error: 'owner, repo and workflow_id are required.' });
        return;
    }
    const perPage = Math.max(1, Math.min(20, Number(req.query.per_page || 5)));
    try {
        const result = await githubApiRequest('GET', `/repos/${encodeURIComponent(owner)}/${encodeURIComponent(repo)}/actions/workflows/${encodeURIComponent(workflowId)}/runs?per_page=${perPage}`);
        const runs = Array.isArray(result?.workflow_runs) ? result.workflow_runs.map(githubWorkflowRunSummary).filter(Boolean) : [];
        res.json({ success: true, owner, repo, workflow_id: workflowId, runs });
    } catch (error) {
        res.status(error.status || 502).json({ success: false, error: error.message });
    }
});

app.get('/api/github/workflow/run', async (req, res) => {
    const owner = String(req.query.owner || '').trim();
    const repo = String(req.query.repo || '').trim();
    const runId = String(req.query.run_id || '').trim();
    if (!owner || !repo || !runId) {
        res.status(422).json({ success: false, error: 'owner, repo and run_id are required.' });
        return;
    }
    try {
        const base = `/repos/${encodeURIComponent(owner)}/${encodeURIComponent(repo)}/actions/runs/${encodeURIComponent(runId)}`;
        const [runResult, jobsResult] = await Promise.all([
            githubApiRequest('GET', base),
            githubApiRequest('GET', `${base}/jobs?per_page=100`)
        ]);
        const run = githubWorkflowRunSummary(runResult);
        const jobs = Array.isArray(jobsResult?.jobs) ? jobsResult.jobs.map(job => ({
            id: job.id,
            name: job.name || '',
            status: job.status || '',
            conclusion: job.conclusion || '',
            started_at: job.started_at || '',
            completed_at: job.completed_at || '',
            html_url: job.html_url || '',
            steps: (Array.isArray(job.steps) ? job.steps : []).map(githubWorkflowStepSummary).filter(Boolean)
        })) : [];
        res.json({ success: true, owner, repo, run, jobs, progress: githubWorkflowProgress(runResult, jobs) });
    } catch (error) {
        res.status(error.status || 502).json({ success: false, error: error.message });
    }
});

app.get('/api/auth/github/state', async (req, res) => {
    const session = githubSessionState();
    let environment = { success: false, configured: false, masked: '', source: 'none' };
    try {
        const response = await fetch(`${rustBackendUrl().replace(/\/$/, '')}/api/auth/github/status`);
        environment = await response.json();
    } catch (error) {
        environment.error = error.message;
    }
    const authenticated = session.authenticated || Boolean(environment.configured);
    res.json({
        ...session,
        environment_authenticated: Boolean(environment.configured),
        environment,
        authenticated,
        source: session.authenticated ? 'session' : (environment.configured ? 'environment' : 'none'),
        masked: session.authenticated ? session.masked : (environment.masked || '')
    });
});

app.post('/api/emulator/frame', (req, res) => proxyToRustEmulator(req, res, '/api/emulator/frame'));
app.post('/api/emulator/tap', (req, res) => proxyToRustEmulator(req, res, '/api/emulator/tap'));
app.get('/api/android/status', (req, res) => proxyToRustJson(req, res, '/api/android/status'));
app.get('/api/android/avds', (req, res) => proxyToRustJson(req, res, '/api/android/avds'));
app.post('/api/android/start', (req, res) => proxyToRustJson(req, res, '/api/android/start', 'POST'));
app.post('/api/android/boot-device', (req, res) => proxyToRustJson(req, res, '/api/android/boot-device', 'POST'));
app.post('/api/android/stop', (req, res) => proxyToRustJson(req, res, '/api/android/stop', 'POST'));
app.post('/api/android/frame', (req, res) => proxyToRustJson(req, res, '/api/android/frame', 'POST'));
    app.post('/api/android/input', (req, res) => proxyToRustJson(req, res, '/api/android/input', 'POST'));
    app.post('/api/android/screen-mode', (req, res) => proxyToRustJson(req, res, '/api/android/screen-mode', 'POST'));
    app.post('/api/android/wait-boot', (req, res) => proxyToRustJson(req, res, '/api/android/wait-boot', 'POST'));
    app.post('/api/android/apk/launch', (req, res) => proxyToRustJson(req, res, '/api/android/apk/launch', 'POST'));

app.post('/api/hot-reload/run', (req, res) => proxyToRustJson(req, res, '/api/hot-reload/run', 'POST'));
app.post('/api/hot-reload/fast', (req, res) => proxyToRustJson(req, res, '/api/hot-reload/fast', 'POST'));
app.post('/api/hot-reload/timed/run', (req, res) => proxyToRustJson(req, res, '/api/hot-reload/timed/run', 'POST'));
app.post('/api/hot-reload/timed/simple', (req, res) => proxyToRustJson(req, res, '/api/hot-reload/timed/simple', 'POST'));
app.post('/api/hot-reload/watcher/start', (req, res) => proxyToRustJson(req, res, '/api/hot-reload/watcher/start', 'POST'));
app.post('/api/hot-reload/watcher/stop', (req, res) => proxyToRustJson(req, res, '/api/hot-reload/watcher/stop', 'POST'));
app.get('/api/hot-reload/watcher/status', (req, res) => proxyToRustJson(req, res, '/api/hot-reload/watcher/status'));
app.post('/api/hot-reload/lx/start', (req, res) => proxyToRustJson(req, res, '/api/hot-reload/lx/start', 'POST'));
app.post('/api/hot-reload/lx/stop', (req, res) => proxyToRustJson(req, res, '/api/hot-reload/lx/stop', 'POST'));
app.get('/api/hot-reload/lx/status', (req, res) => proxyToRustJson(req, res, '/api/hot-reload/lx/status'));
app.post('/api/hot-reload/router/start', (req, res) => proxyToRustJson(req, res, '/api/hot-reload/router/start', 'POST'));
app.post('/api/hot-reload/router/stop', (req, res) => proxyToRustJson(req, res, '/api/hot-reload/router/stop', 'POST'));
app.get('/api/hot-reload/router/status', (req, res) => proxyToRustJson(req, res, '/api/hot-reload/router/status'));
app.post('/api/deploy/devices/detect', (req, res) => proxyToRustJson(req, res, '/api/deploy/devices/detect', 'POST'));
app.post('/api/deploy/devices/select', (req, res) => proxyToRustJson(req, res, '/api/deploy/devices/select', 'POST'));
app.post('/api/deploy/apple/plan', (req, res) => proxyToRustJson(req, res, '/api/deploy/apple/plan', 'POST'));
app.post('/api/deploy/github/trigger', (req, res) => {
    const body = { ...(req.body || {}) };
    const sessionToken = readGithubSessionToken();
    if (!String(body.token || '').trim() && sessionToken) body.token = sessionToken;
    proxyToRustJson({ ...req, body }, res, '/api/deploy/github/trigger', 'POST');
});
app.post('/api/deploy/github/status', (req, res) => {
    const body = { ...(req.body || {}) };
    const sessionToken = readGithubSessionToken();
    if (!String(body.token || '').trim() && sessionToken) body.token = sessionToken;
    proxyToRustJson({ ...req, body }, res, '/api/deploy/github/status', 'POST');
});
app.get('/api/auth/github/status', (req, res) => proxyToRustJson(req, res, '/api/auth/github/status'));
app.post('/api/auth/github/device/start', (req, res) => proxyToRustJson(req, res, '/api/auth/github/device/start', 'POST'));
app.post('/api/auth/github/device/poll', (req, res) => proxyToRustJson(req, res, '/api/auth/github/device/poll', 'POST'));
app.post('/api/wireless/connect', (req, res) => proxyToRustJson(req, res, '/api/wireless/connect', 'POST'));
app.post('/api/network/hotspot/start', (req, res) => proxyToRustJson(req, res, '/api/network/hotspot/start', 'POST'));
app.post('/api/network/hotspot/stop', (req, res) => proxyToRustJson(req, res, '/api/network/hotspot/stop', 'POST'));
app.post('/api/network/hotspot/status', (req, res) => proxyToRustJson(req, res, '/api/network/hotspot/status', 'POST'));
app.post('/api/devices/scan', (req, res) => proxyToRustJson(req, res, '/api/devices/scan', 'POST'));
app.post('/api/devices/connect', (req, res) => proxyToRustJson(req, res, '/api/devices/connect', 'POST'));
app.post('/api/devices/resolve', (req, res) => proxyToRustJson(req, res, '/api/devices/resolve', 'POST'));
app.post('/api/deploy/lumex', (req, res) => proxyToRustJson(req, res, '/api/deploy/lumex', 'POST'));
app.post('/api/deploy/lumex/fast', (req, res) => proxyToRustJson(req, res, '/api/deploy/lumex/fast', 'POST'));
app.post('/api/targets/android', (req, res) => proxyToRustJson(req, res, '/api/targets/android', 'POST'));
app.post('/api/targets/harmony', (req, res) => proxyToRustJson(req, res, '/api/targets/harmony', 'POST'));
app.post('/api/targets/iot', (req, res) => proxyToRustJson(req, res, '/api/targets/iot', 'POST'));
app.post('/api/sdk/setup/install', (req, res) => proxyToRustJson(req, res, '/api/sdk/setup/install', 'POST'));
app.post('/api/ci/vnc/start', (req, res) => proxyToRustJson(req, res, '/api/ci/vnc/start', 'POST'));
app.post('/api/ci/vnc/stop', (req, res) => proxyToRustJson(req, res, '/api/ci/vnc/stop', 'POST'));
app.post('/api/ci/vnc/status', (req, res) => proxyToRustJson(req, res, '/api/ci/vnc/status', 'POST'));
app.post('/api/ci/provision/init', (req, res) => proxyToRustJson(req, res, '/api/ci/provision/init', 'POST'));
app.post('/api/ci/provision/ready', (req, res) => proxyToRustJson(req, res, '/api/ci/provision/ready', 'POST'));
app.get('/api/ci/provision/status', (req, res) => proxyToRustJson(req, res, '/api/ci/provision/status'));
app.post('/api/cloud/artifact/sync', (req, res) => proxyToRustJson(req, res, '/api/cloud/artifact/sync', 'POST'));
app.post('/api/cloud/artifact/push', (req, res) => proxyToRustJson(req, res, '/api/cloud/artifact/push', 'POST'));
app.post('/api/cloud/ws/start', (req, res) => proxyToRustJson(req, res, '/api/cloud/ws/start', 'POST'));
app.post('/api/cloud/ws/stop', (req, res) => proxyToRustJson(req, res, '/api/cloud/ws/stop', 'POST'));
app.get('/api/cloud/ws/status', (req, res) => proxyToRustJson(req, res, '/api/cloud/ws/status'));
app.post('/api/cloud/vnc/probe', (req, res) => proxyToRustJson(req, res, '/api/cloud/vnc/probe', 'POST'));
app.post('/api/cloud/frame/send', (req, res) => proxyToRustJson(req, res, '/api/cloud/frame/send', 'POST'));
app.post('/api/cloud/frame/listen/start', (req, res) => proxyToRustJson(req, res, '/api/cloud/frame/listen/start', 'POST'));
app.post('/api/cloud/frame/listen/stop', (req, res) => proxyToRustJson(req, res, '/api/cloud/frame/listen/stop', 'POST'));
app.get('/api/cloud/frame/listen/status', (req, res) => proxyToRustJson(req, res, '/api/cloud/frame/listen/status'));
app.get('/api/cloud/frame/listen/latest', (req, res) => proxyToRustJson(req, res, '/api/cloud/frame/listen/latest'));
app.post('/api/cloud/ws/generic/start', (req, res) => proxyToRustJson(req, res, '/api/cloud/ws/generic/start', 'POST'));
app.post('/api/cloud/ws/generic/stop', (req, res) => proxyToRustJson(req, res, '/api/cloud/ws/generic/stop', 'POST'));
app.get('/api/cloud/ws/generic/status', (req, res) => proxyToRustJson(req, res, '/api/cloud/ws/generic/status'));

app.post('/api/vdevices/status', (req, res) => proxyToRustJson(req, res, '/api/vdevices/status', 'POST'));
app.post('/api/vdevices/catalog/refresh', (req, res) => proxyToRustJson(req, res, '/api/vdevices/catalog/refresh', 'POST'));
app.post('/api/vdevices/images/register', (req, res) => proxyToRustJson(req, res, '/api/vdevices/images/register', 'POST'));
app.post('/api/vdevices/images/install', (req, res) => proxyToRustJson(req, res, '/api/vdevices/images/install', 'POST'));
app.post('/api/vdevices/images/remove', (req, res) => proxyToRustJson(req, res, '/api/vdevices/images/remove', 'POST'));
app.post('/api/vdevices/job', (req, res) => proxyToRustJson(req, res, '/api/vdevices/job', 'POST'));
app.post('/api/vdevices/cancel', (req, res) => proxyToRustJson(req, res, '/api/vdevices/cancel', 'POST'));
app.post('/api/vdevices/create', (req, res) => proxyToRustJson(req, res, '/api/vdevices/create', 'POST'));
app.post('/api/vdevices/delete', (req, res) => proxyToRustJson(req, res, '/api/vdevices/delete', 'POST'));
app.post('/api/vdevices/set-active', (req, res) => proxyToRustJson(req, res, '/api/vdevices/set-active', 'POST'));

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

app.get('/api/lsp/completions', (req, res) => {
    const items = getLspCompletionItems();
    res.json({
        success: true,
        language: 'lumex',
        lsp_version: '0.2.0',
        isIncomplete: false,
        count: items.length,
        items
    });
});

app.post('/api/lsp/completion', (req, res) => {
    const body = req.body || {};
    const items = getLspCompletionItems();
    const prefix = typeof body.prefix === 'string'
        ? body.prefix
        : lspCompletionPrefix(body.code, body.line, body.character);
    const result = filterLspCompletionItems(items, prefix, Number(body.limit) || LSP_COMPLETION_LIMIT);
    res.json({
        success: true,
        language: 'lumex',
        lsp_version: '0.2.0',
        prefix,
        isIncomplete: result.incomplete,
        total: result.total,
        count: result.items.length,
        items: result.items
    });
});

function proxyToRustAgent(req, res, route) {
    const agentUrl = process.env.LUMEX_RUST_AGENT_URL || 'http://127.0.0.1:8081';
    const method = req.method || 'GET';
    const options = {
        method,
        headers: { 'Content-Type': 'application/json' }
    };
    if (method === 'POST') options.body = JSON.stringify(req.body || {});
    fetch(`${agentUrl}${route}`, options).then(async response => {
        const text = await response.text();
        res.status(response.status).type('application/json').send(text || '{}');
    }).catch(error => {
        res.status(503).json({
            success: false,
            error: `Rust AI agent backend unavailable: ${error.message}`,
            code: 'AGENT_BACKEND_UNAVAILABLE'
        });
    });
}

function proxyStreamToRustAgent(req, res, route) {
    const agentUrl = process.env.LUMEX_RUST_AGENT_URL || 'http://127.0.0.1:8081';
    const method = req.method || 'POST';
    const options = { method, headers: { 'Content-Type': 'application/json' } };
    if (method === 'POST') options.body = JSON.stringify(req.body || {});
    fetch(`${agentUrl}${route}`, options).then(async response => {
        res.status(response.status);
        res.setHeader('Content-Type', response.headers.get('content-type') || 'text/event-stream');
        res.setHeader('Cache-Control', 'no-cache');
        res.setHeader('Connection', 'keep-alive');
        res.setHeader('X-Accel-Buffering', 'no');
        if (!response.body) { res.end(); return; }
        const reader = response.body.getReader();
        while (true) {
            const { done, value } = await reader.read();
            if (done) break;
            if (!res.write(value)) await new Promise(resolve => res.once('drain', resolve));
        }
        res.end();
    }).catch(error => {
        if (!res.headersSent) {
            res.status(503).json({
                success: false,
                error: `Rust AI agent backend unavailable: ${error.message}`,
                code: 'AGENT_BACKEND_UNAVAILABLE'
            });
        } else {
            res.end();
        }
    });
}

app.get('/api/agent/status', (req, res) => proxyToRustAgent(req, res, '/api/agent/status'));
app.get('/api/agent/catalog', (req, res) => proxyToRustAgent(req, res, '/api/agent/catalog'));
app.post('/api/agent/stream', (req, res) => proxyStreamToRustAgent(req, res, '/api/agent/stream'));
app.post('/api/agent/provider', (req, res) => proxyToRustAgent(req, res, '/api/agent/provider'));
app.post('/api/agent/model', (req, res) => proxyToRustAgent(req, res, '/api/agent/model'));
app.post('/api/agent/models', (req, res) => proxyToRustAgent(req, res, '/api/agent/models'));
app.post('/api/agent/initialize', (req, res) => proxyToRustAgent(req, res, '/api/agent/initialize'));
app.post('/api/agent/key', (req, res) => proxyToRustAgent(req, res, '/api/agent/key'));
app.get('/api/agent/usage', (req, res) => proxyToRustAgent(req, res, '/api/agent/usage'));
app.post('/api/agent/usage/reset', (req, res) => proxyToRustAgent(req, res, '/api/agent/usage/reset'));
app.post('/api/agent/reindex', (req, res) => proxyToRustAgent(req, res, '/api/agent/reindex'));
app.post('/api/agent', (req, res) => proxyToRustAgent(req, res, '/api/agent'));
app.get('/api/ai/providers', (req, res) => proxyToRustAgent(req, res, '/api/agent/status'));

const SDK_REFERENCE_CATALOGUE = [
        { category: "Core Runtime, Memory & Diagnostics", range: "1–20", sample_symbols: "lx_alloc, lx_free, lx_realloc, lx_mem_zero, lx_mem_copy, lx_mem_usage" },
        { category: "String, Text & Byte / Buffer Operations", range: "21–40", sample_symbols: "lx_str_len, lx_str_trim, lx_str_upper, lx_str_lower" },
        { category: "Collections, Maps & Data Structures", range: "41–60", sample_symbols: "lx_list_new, lx_list_push, lx_list_pop, lx_list_get" },
        { category: "Concurrency, Sync, Channels & Timers", range: "61–80", sample_symbols: "lx_spawn, lx_await, lx_ui_commit, lx_worker_pool" },
        { category: "Database, ORM, Pool & Migrations", range: "81–100", sample_symbols: "lx_db_connect, lx_db_close, lx_db_ping, lx_db_tx" },
        { category: "Networking, HTTP, WebSocket & API", range: "101–120", sample_symbols: "lx_http_get, lx_http_post, lx_http_put, lx_http_patch" },
        { category: "Filesystem, Storage & Serialization", range: "121–140", sample_symbols: "lx_fs_read_text, lx_fs_write_text, lx_fs_append_text" },
        { category: "UI Layout, Widgets, Input & 240Hz Animation", range: "141–160", sample_symbols: "Scaffold, Column, Row, SplitRow" },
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
        { category: "Flutter-Parity Widgets & AGI-Adaptive UI", range: "601–640", sample_symbols: "WidgetTree, ComposeView, AdaptiveLayout, AgiThemeEngine, SlotWidget, Scaffold, AppBar, NavigationBar, Drawer, FloatingActionButton" },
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

app.get('/api/sdk/catalog', (req, res) => {
    const symbols = loadSdkSymbolCatalog();
    res.json({
        success: true,
        name: 'Lumex SDK Symbol Catalog',
        count: symbols.length,
        symbols
    });
});

app.get('/api/ui/widgets', (req, res) => proxyToRustJson(req, res, '/api/ui/widgets'));
app.post('/api/ui/widgets/validate', (req, res) => proxyToRustJson(req, res, '/api/ui/widgets/validate', 'POST'));
app.get('/api/ui/material-icons', (req, res) => proxyToRustJson(req, res, '/api/ui/material-icons'));
app.get('/api/ui/material-colors', (req, res) => proxyToRustJson(req, res, '/api/ui/material-colors'));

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
    // Prefer compiled Lumex app output if present, then dist-web, then public reference
    const lumexAppDist = path.join(__dirname, 'lumex_projects', 'lumex_ide', 'dist', 'web', 'release');
    const serveDir = fs.existsSync(path.join(lumexAppDist, 'index.html'))
        ? lumexAppDist
        : fs.existsSync(distDir)
            ? distDir
            : publicDir;
    if (!useVite) app.use(express.static(serveDir));
    if (!useVite) console.log('[Lumex] Serving:', serveDir);

    const server = http.createServer(app);
    let viteServer = null;
    if (useVite) {
        const { createServer } = await import('vite');
        viteServer = await createServer({
            configFile: path.join(__dirname, 'vite.config.mjs'),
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
    activeServerPort = actualPort;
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

module.exports = {
    app,
    startServer,
    buildLspCompletionItems,
    filterLspCompletionItems,
    getLspCompletionItems,
    lspCompletionPrefix,
    loadSdkSymbolCatalog
};
