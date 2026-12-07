(function () {
    const NL = String.fromCharCode(10);
    const BS = String.fromCharCode(92);
    const LIBRARY_SYMBOLS = new Set([
        'lx_sha256', 'lx_hmac_sha256', 'lx_aes_encrypt', 'lx_aes_decrypt',
        'lx_abs', 'lx_pow', 'lx_sqrt', 'lx_sin', 'lx_cos', 'lx_clamp',
        'lx_log_info', 'lx_log_warn', 'lx_log_error', 'lx_audit_emit',
        'lx_list_len', 'lx_list_get', 'lx_list_set', 'lx_list_push',
        'lx_list_pop', 'lx_list_map', 'lx_list_filter', 'lx_list_reduce',
        'lx_any_match', 'lx_all_match', 'lx_tokenize_text', 'lx_cosine_sim',
        'lx_vec_index_add', 'lx_vec_index_search', 'lx_ai_embed', 'lx_context_assemble',
        'lx_tensor_new', 'lx_tensor_from_list', 'lx_model_load', 'lx_model_infer',
        'lx_softmax', 'lx_argmax', 'lx_db_query', 'lx_db_tx', 'lx_orm_insert',
        'lx_orm_update', 'lx_orm_delete', 'lx_tx_commit', 'lx_tx_rollback',
        'lx_http_get', 'lx_http_post', 'lx_ws_connect', 'lx_json_parse',
        'lx_json_stringify', 'lx_spawn', 'lx_await', 'lx_chan_new',
        'lx_chan_send', 'lx_chan_recv', 'lx_worker_pool', 'lx_lex_string',
        'lx_parse_tokens', 'lx_type_and_borrow_check', 'lx_dce_pass',
        'lx_emit_llvm_mlir', 'lx_strip_binary', 'lx_lsp_hover',
        'lx_lsp_completions', 'lx_lsp_diagnostics', 'lx_fs_read',
        'lx_fs_write', 'lx_path_is_safe', 'lx_utc_now', 'lx_uuid_new',
        'lx_rand_u64'
    ]);
    const GIV_RE = new RegExp('(^|[^A-Za-z0-9_])(?:return|giv)(?![A-Za-z0-9_])');

    function escapeHtml(value) {
        return String(value).replace(/&/g, '&amp;').replace(/</g, '&lt;').replace(/>/g, '&gt;').replace(/"/g, '&quot;');
    }

    function lineStarts(code) {
        const starts = [0];
        for (let i = 0; i < code.length; i++) if (code[i] === NL) starts.push(i + 1);
        return starts;
    }

    function positionOf(starts, offset) {
        let low = 0;
        let high = starts.length - 1;
        while (low < high) {
            const mid = Math.ceil((low + high) / 2);
            if (starts[mid] <= offset) low = mid; else high = mid - 1;
        }
        return { line: low + 1, column: offset - starts[low] };
    }

    function scanBlock(source, braceStart) {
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

    function defaultValue(type) {
        if (/str|string/i.test(type)) return '""';
        if (/bit|bool/i.test(type)) return 'false';
        if (/list|vec|slice|map/i.test(type)) return '[]';
        return '0';
    }

    function analyze(source) {
        const code = String(source || '').split(String.fromCharCode(13) + NL).join(NL);
        const starts = lineStarts(code);
        const lines = code.split(NL);
        const diagnostics = [];
        const seen = new Set();
        const push = item => {
            const key = `${item.line}:${item.message}`;
            if (seen.has(key)) return;
            seen.add(key);
            diagnostics.push(item);
        };

        const isLowerWord = name => /^[a-z][a-z0-9]*$/.test(name);
        const isCamelCase = name => /^[a-z][a-z0-9]*[A-Z][A-Za-z0-9]*$/.test(name);
        const isLowerSnakeCase = name => !name.startsWith('_')
            && !name.endsWith('_')
            && !name.includes('__')
            && name.split('_').every(part => isLowerWord(part));
        const isPascalCase = name => /^[A-Z][A-Za-z0-9]*$/.test(name);
        const nameParts = name => String(name || '')
            .replace(/([a-z0-9])([A-Z])/g, '$1 $2')
            .replace(/[_\s-]+/g, ' ')
            .trim()
            .split(' ')
            .filter(Boolean);
        const toCamelCase = name => {
            const parts = nameParts(name);
            if (!parts.length) return name;
            return parts[0].toLowerCase()
                + parts.slice(1).map(part => part.charAt(0).toUpperCase() + part.slice(1).toLowerCase()).join('');
        };
        const toSnakeCase = name => nameParts(name).map(part => part.toLowerCase()).join('_') || name;
        const toPascalCase = name => nameParts(name)
            .map(part => part.charAt(0).toUpperCase() + part.slice(1).toLowerCase())
            .join('') || name;
        const namingFix = (start, end, replacement, title) => ({
            kind: 'rename-range',
            title,
            start,
            end,
            replacement
        });

        const importRanges = [];
        const imported = new Set();
        const importRe = new RegExp('(^|[^A-Za-z0-9_])(?:import|pullx)[ ]*([{])([^}]*)([}])[ ]*from[ ]*"[^"]+"', 'g');
        let match;
        while ((match = importRe.exec(code))) {
            importRanges.push([match.index, match.index + match[0].length]);
            match[3].split(',').map(name => name.trim()).filter(Boolean).forEach(name => imported.add(name));
        }
        const insideImport = offset => importRanges.some(range => offset >= range[0] && offset < range[1]);

        const declarations = new Map();
        lines.forEach((line, lineIndex) => {
            const re = new RegExp('(^|[^A-Za-z0-9_])(?:const|let|fixv)[ ]+([A-Za-z_][A-Za-z0-9_]*)[ ]*(?::[ ]*[A-Za-z0-9_<>, ]+?)?[ ]*=', 'g');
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
                    const position = positionOf(starts, offset);
                    push({
                        severity: 'error',
                        message: `Cannot assign to immutable binding '${name}' declared with const/let`,
                        line: position.line,
                        column: position.column,
                        start: offset,
                        end: offset + name.length,
                        fixes: [{ kind: 'const-to-var', title: `Convert 'const ${name}' to 'var ${name}'`, declaration: declaration.offset, name }]
                    });
                }
            });
        });

        const builtinRe = new RegExp('(^|[^A-Za-z0-9_])(lx_[a-z0-9_]+)(?![A-Za-z0-9_])', 'g');
        while ((match = builtinRe.exec(code))) {
            const symbol = match[2];
            const offset = match.index + match[1].length;
            if (!LIBRARY_SYMBOLS.has(symbol) || imported.has(symbol) || insideImport(offset)) continue;
            const position = positionOf(starts, offset);
            push({
                severity: 'error',
                message: `Unresolved symbol '${symbol}' in current scope`,
                line: position.line,
                column: position.column,
                start: offset,
                end: offset + symbol.length,
                fixes: [{ kind: 'add-import', title: `Add import { ${symbol} } from "lumex:std"`, symbol }]
            });
        }

        const variableNameRe = new RegExp('(^|[^A-Za-z0-9_])(?:const|let|var|state|fixv|mutv)[ ]+([A-Za-z_][A-Za-z0-9_]*)', 'g');
        while ((match = variableNameRe.exec(code))) {
            const name = match[2];
            if (isLowerWord(name) || isCamelCase(name) || isLowerSnakeCase(name)) continue;
            const offset = match.index + match[0].lastIndexOf(name);
            const position = positionOf(starts, offset);
            const replacement = toCamelCase(name);
            push({
                severity: 'error',
                message: `Variable '${name}' must use camelCase, lowercase snake_case, or a lowercase single word`,
                line: position.line,
                column: position.column,
                start: offset,
                end: offset + name.length,
                fixes: [namingFix(offset, offset + name.length, replacement, `Rename '${name}' to '${replacement}'`)]
            });
        }

        const functionNameRe = new RegExp('(^|[^A-Za-z0-9_])(?:public[ ]+|pubx?[ ]+)?(?:fnx|fn)[ ]+([A-Za-z_][A-Za-z0-9_]*)[ ]*[(]', 'g');
        while ((match = functionNameRe.exec(code))) {
            const name = match[2];
            if (isLowerWord(name) || isCamelCase(name) || isLowerSnakeCase(name)) continue;
            const offset = match.index + match[0].lastIndexOf(name);
            const position = positionOf(starts, offset);
            const replacement = toCamelCase(name);
            push({
                severity: 'error',
                message: `Function '${name}' must use camelCase or lowercase snake_case`,
                line: position.line,
                column: position.column,
                start: offset,
                end: offset + name.length,
                fixes: [namingFix(offset, offset + name.length, replacement, `Rename '${name}' to '${replacement}'`)]
            });
        }

        const uiNameRe = new RegExp('(^|[^A-Za-z0-9_])(?:pubx?[ ]+)?(?:lx_store|lx_ui_screen|store|screen|ui|adaptive)[ ]+([A-Za-z_][A-Za-z0-9_]*)', 'g');
        while ((match = uiNameRe.exec(code))) {
            const name = match[2];
            if (isPascalCase(name)) continue;
            const offset = match.index + match[0].lastIndexOf(name);
            const position = positionOf(starts, offset);
            const replacement = toPascalCase(name);
            push({
                severity: 'error',
                message: `UI widget '${name}' must use PascalCase`,
                line: position.line,
                column: position.column,
                start: offset,
                end: offset + name.length,
                fixes: [namingFix(offset, offset + name.length, replacement, `Rename '${name}' to '${replacement}'`)]
            });
        }

        const fnRe = new RegExp('(^|[^A-Za-z0-9_])(?:public[ ]+|pub[ ]+)?(?:fnx|fn)[ ]+([A-Za-z_][A-Za-z0-9_]*)[ ]*[(][^)]*[)][ ]*(?:->|:)[ ]*([A-Za-z0-9_<>, ]+?)[ ]*([{])', 'g');
        while ((match = fnRe.exec(code))) {
            const type = match[3].trim();
            if (type === 'Void' || type === 'void') continue;
            const braceStart = match.index + match[0].length - 1;
            const block = scanBlock(code, braceStart);
            const body = code.slice(block.bodyStart, block.bodyEnd);
            if (GIV_RE.test(body) || /\breturn\b/.test(body)) continue;
            const position = positionOf(starts, match.index + match[1].length);
            push({
                severity: 'error',
                message: `Function expecting return value may exit without 'return'`,
                line: position.line,
                column: position.column,
                start: match.index + match[1].length,
                end: match.index + match[1].length + match[2].length,
                fixes: [{ kind: 'insert-return', title: `Insert 'return ${defaultValue(type)}' before closing '}'`, value: defaultValue(type), insertAt: block.end - 1 }]
            });
        }

        let inString = false;
        let inComment = false;
        let braceDepth = 0;
        let parenDepth = 0;
        let lastQuote = 0;
        for (let i = 0; i < code.length; i += 1) {
            const ch = code[i];
            const next = code[i + 1];
            if (inComment) {
                if (ch === NL) inComment = false;
                continue;
            }
            if (inString) {
                if (ch === BS) { i += 1; continue; }
                if (ch === '"') inString = false;
                lastQuote = i;
                continue;
            }
            if (ch === '/' && next === '/') { inComment = true; i += 1; continue; }
            if (ch === '"') { inString = true; lastQuote = i; continue; }
            if (ch === '{') braceDepth += 1;
            else if (ch === '}') {
                if (braceDepth === 0) {
                    const position = positionOf(starts, i);
                    push({
                        severity: 'error',
                        message: `Syntax error: unexpected '}'`,
                        line: position.line,
                        column: position.column,
                        start: i,
                        end: i + 1,
                        fixes: [{ kind: 'remove-range', title: 'Remove unexpected delimiter', start: i, end: i + 1 }]
                    });
                } else braceDepth -= 1;
            } else if (ch === '(') parenDepth += 1;
            else if (ch === ')') {
                if (parenDepth === 0) {
                    const position = positionOf(starts, i);
                    push({
                        severity: 'error',
                        message: `Syntax error: unexpected ')'`,
                        line: position.line,
                        column: position.column,
                        start: i,
                        end: i + 1,
                        fixes: [{ kind: 'remove-range', title: 'Remove unexpected delimiter', start: i, end: i + 1 }]
                    });
                } else parenDepth -= 1;
            }
        }
        if (inString) {
            const position = positionOf(starts, lastQuote);
            push({
                severity: 'error',
                message: 'Syntax error: expected closing string delimiter',
                line: position.line,
                column: position.column,
                start: lastQuote,
                end: lastQuote + 1,
                fixes: [{ kind: 'insert-at', title: 'Auto-close delimiter', text: '"', insertAt: code.length }]
            });
        }
        if (braceDepth > 0) {
            const position = positionOf(starts, code.length);
            push({
                severity: 'error',
                message: `Syntax error: expected '}'`,
                line: position.line,
                column: position.column,
                start: code.length,
                end: code.length,
                fixes: [{ kind: 'insert-at', title: 'Auto-close delimiter', text: '}', insertAt: code.length }]
            });
        }
        if (parenDepth > 0) {
            const position = positionOf(starts, code.length);
            push({
                severity: 'error',
                message: `Syntax error: expected ')'`,
                line: position.line,
                column: position.column,
                start: code.length,
                end: code.length,
                fixes: [{ kind: 'insert-at', title: 'Auto-close delimiter', text: ')', insertAt: code.length }]
            });
        }

        return diagnostics.sort((a, b) => a.line - b.line || a.column - b.column);
    }

    window.lumexAnalyzeSource = function (source) {
        const found = analyze(source);
        window.lumexLastDiagnostics = found.map(item => `${item.severity}:${item.line}:${item.column}: ${item.message}`).join(NL);
        return found;
    };

    window.lumexRenderDiagnostics = function (diagnostics) {
        const list = document.getElementById('lumexProblemList');
        const count = document.getElementById('lumexProblemCount');
        const tabCount = document.getElementById('terminalProblemCount');
        const summary = document.getElementById('lumexProblemSummary');
        if (count) count.textContent = `${diagnostics.length} problem${diagnostics.length === 1 ? '' : 's'}`;
        if (tabCount) tabCount.textContent = String(diagnostics.length);
        if (summary) summary.className = `px-4 py-1 border-b border-slate-800 flex items-center justify-between text-[10px] ${diagnostics.length ? 'text-rose-300' : 'text-slate-500'}`;
        if (!list) return;
        if (!diagnostics.length) {
            list.innerHTML = '<div class="px-4 py-3 text-[11px] text-slate-500">No Lumex diagnostics detected.</div>';
            return;
        }
        list.innerHTML = diagnostics.map(item => `
            <div class="px-4 py-2 text-[11px]">
                <div class="flex items-center justify-between gap-2">
                    <span class="font-semibold ${item.severity === 'error' ? 'text-rose-400' : 'text-amber-400'}">${escapeHtml(item.severity)}</span>
                    <span class="text-slate-500">${item.line}:${item.column}</span>
                </div>
                <div class="text-slate-300 mt-0.5">${escapeHtml(item.message)}</div>
            </div>
        `).join('');
    };

    window.lumexPopulateQuickFixes = function (event) {
        const pre = document.getElementById('codeEditor');
        const menu = document.getElementById('codeContextMenu');
        if (!pre || !menu) return;
        const selection = window.getSelection();
        let offset = 0;
        if (selection && selection.rangeCount && pre.contains(selection.anchorNode)) {
            const range = document.createRange();
            range.selectNodeContents(pre);
            range.setEnd(selection.anchorNode, selection.anchorOffset);
            offset = range.toString().length;
        }
        window.lumexQuickFixOffset = offset;
        const diagnostics = window.lumexDiagnostics || [];
        let nearby = diagnostics.filter(diagnostic => offset >= diagnostic.start - 80 && offset <= diagnostic.end + 80);
        if (!nearby.length && diagnostics.length) nearby = [diagnostics[0]];
        const entries = [];
        nearby.forEach(diagnostic => diagnostic.fixes.forEach(fix => entries.push({ diagnostic, fix })));
        entries.push({ diagnostic: null, fix: { kind: 'insert-snippet', title: 'Insert lx_001..lx_600 snippet' } });
        const visible = entries.slice(0, 6);
        window.lumexQuickFixEntries = visible;
        const fragment = document.createDocumentFragment();
        visible.forEach((entry, index) => {
            const button = document.createElement('button');
            button.type = 'button';
            button.dataset.lumexQuickfix = String(index);
            button.addEventListener('click', () => window.lumexApplyQuickFix(index));
            button.innerHTML = `<span><i class="fa-solid fa-wand-magic-sparkles mr-2 text-amber-300"></i>${escapeHtml(entry.fix.title)}</span><span>Quick Fix</span>`;
            fragment.appendChild(button);
        });
        if (visible.length) {
            const separator = document.createElement('div');
            separator.className = 'h-px my-1 bg-indigo-700';
            separator.dataset.lumexQuickfix = '';
            fragment.appendChild(separator);
            menu.insertBefore(fragment, menu.firstChild);
        }
    };

    window.lumexApplyQuickFix = function (index) {
        const entry = (window.lumexQuickFixEntries || [])[index];
        const pre = document.getElementById('codeEditor');
        const menu = document.getElementById('codeContextMenu');
        if (!entry || !pre) return;
        let code = pre.value;
        const fix = entry.fix;
        if (fix.kind === 'const-to-var') {
            const re = new RegExp('(^|[^A-Za-z0-9_])(?:const|let|fixv)(?![A-Za-z0-9_])');
            code = code.slice(0, fix.declaration) + code.slice(fix.declaration).replace(re, '$1var');
        } else if (fix.kind === 'add-import') {
            const statement = ['import { ' + fix.symbol + ' } from "lumex:std"', ''].join(NL);
            if (!code.includes('{ ' + fix.symbol + ' }')) code = statement + code;
        } else if (fix.kind === 'insert-return') {
            const prefix = code.slice(0, fix.insertAt);
            const lastLineStart = prefix.lastIndexOf(NL) + 1;
            const indent = prefix.slice(lastLineStart).match(/[ ]*/)[0] + '  ';
            code = `${code.slice(0, fix.insertAt)}${NL}${indent}return ${fix.value}${NL}${code.slice(fix.insertAt)}`;
        } else if (fix.kind === 'insert-at') {
            code = code.slice(0, fix.insertAt) + fix.text + code.slice(fix.insertAt);
        } else if (fix.kind === 'remove-range') {
            code = code.slice(0, fix.start) + code.slice(fix.end);
        } else if (fix.kind === 'rename-range') {
            code = code.slice(0, fix.start) + fix.replacement + code.slice(fix.end);
        } else if (fix.kind === 'insert-snippet') {
            const snippet = [
                '',
                'public fn use_lx_001() -> Int {',
                '  const lx_001: Int = 1',
                '  return lx_001',
                '}',
                ''
            ].join(NL);
            const offset = Math.min(window.lumexQuickFixOffset || 0, code.length);
            code = code.slice(0, offset) + snippet + code.slice(offset);
        }
        pre.value = code;
        menu?.classList.remove('open');
        window.lumexDiagnostics = analyze(code);
        window.lumexRenderDiagnostics(window.lumexDiagnostics);
        if (typeof window.logToConsole === 'function') window.logToConsole(`[Quick Fix] ${fix.title}`);
    };
})();
