(function () {
    const pre = document.getElementById('codeEditor');
    const gutter = document.getElementById('codeGutter');
    const folded = new Set();
    const KEYWORDS = ['module','import','public','pubx','const','let','var','state','fixv','mutv','fn','fnx','class','struct','store','screen','action','reduce','view','tx','model','train','infer','lx_store','lx_ui_screen','lx_model','if','else','while','for','lx_test','return','giv','pullx','true','false','Void','void','Int','Float','Bool','String','List','Map','Array','Result','Tensor'];
    const LUMEX_LIBRARY_SYMBOLS = ['lx_sha256','lx_hmac_sha256','lx_aes_encrypt','lx_aes_decrypt','lx_abs','lx_pow','lx_sqrt','lx_sin','lx_cos','lx_clamp','lx_log_info','lx_log_warn','lx_log_error','lx_audit_emit','lx_list_len','lx_list_get','lx_list_set','lx_list_push','lx_list_pop','lx_list_map','lx_list_filter','lx_list_reduce','lx_vec_index_add','lx_vec_index_search','lx_ai_embed','lx_cosine_sim','lx_tensor_new','lx_model_load','lx_model_infer','lx_softmax','lx_argmax','lx_db_query','lx_db_tx','lx_orm_insert','lx_tx_commit','lx_tx_rollback','lx_http_get','lx_http_post','lx_ws_connect','lx_json_parse','lx_json_stringify','lx_spawn','lx_await','lx_chan_new','lx_worker_pool','lx_lex_string','lx_parse_tokens','lx_type_and_borrow_check','lx_dce_pass','lx_emit_llvm_mlir','lx_lsp_hover','lx_lsp_completions','lx_lsp_diagnostics','lx_fs_read','lx_fs_write','lx_path_is_safe','lx_utc_now','lx_uuid_new','lx_rand_u64'];
    const completionMenu = document.getElementById('lumexCompletionMenu');
    let completionItems = [];
    let completionMatches = [];
    let completionIndex = 0;
    let completionRange = null;

    function escapeHtml(text) {
        return text.replace(/&/g, '&amp;').replace(/</g, '&lt;').replace(/>/g, '&gt;');
    }

    function buildLocalCompletionItems() {
        const catalog = window.LUMEX_WIDGET_CATALOG || {};
        const items = [];
        const seen = new Set();
        const add = (label, kind, detail, insertText = label, filterText = label, sortGroup = '5') => {
            const name = String(label || '');
            if (!name || seen.has(name)) return;
            seen.add(name);
            items.push({
                label: name,
                kind,
                detail: detail || '',
                insertText: String(insertText || name),
                filterText: String(filterText || name),
                sortText: `${sortGroup}_${name.toLowerCase()}`
            });
        };
        KEYWORDS.forEach(keyword => add(keyword, 'Keyword', 'Lumex keyword', keyword, keyword, '0'));
        LUMEX_LIBRARY_SYMBOLS.forEach(symbol => add(symbol, 'Function', 'Lumex library function', symbol, symbol, '1'));
        (catalog.widgets || []).forEach(widget => {
            const name = widget.name || widget.lumexCall || '';
            add(name, 'Class', widget.category ? `Flutter widget • ${widget.category}` : 'Flutter widget', name, name, '2');
        });
        const icons = catalog.materialIcons || catalog.material_icons || {};
        (icons.icons || []).forEach(icon => {
            const label = icon.lumexConstant || `Icons.${icon.name || icon.iconName || ''}`;
            const filterText = `${label} ${icon.label || ''} ${icon.iconName || ''} ${icon.name || ''}`.trim();
            add(label, 'Constant', `${icon.style || 'filled'} • ${icon.codepointHex || ''}`.trim(), label, filterText, '3');
        });
        const colors = catalog.materialColors || catalog.material_colors || {};
        (colors.colors || []).forEach(color => {
            const label = color.lumexConstant || `Colors.${color.name || ''}`;
            add(label, 'Constant', color.hex || '', label, `${label} ${color.hex || ''} ${color.name || ''}`.trim(), '4');
        });
        (colors.swatches || []).forEach(swatch => {
            const swatchLabel = swatch.lumexConstant || `Colors.${swatch.name || ''}`;
            add(swatchLabel, 'Constant', swatch.baseHex || '', swatchLabel, `${swatchLabel} ${swatch.name || ''}`.trim(), '4');
            (swatch.shades || []).forEach(shade => {
                const label = shade.lumexConstant || `Colors.${shade.name || ''}`;
                const alternate = shade.indexExpression || '';
                const filterText = `${label} ${alternate} ${shade.hex || ''} ${shade.name || ''}`.trim();
                add(label, 'Constant', shade.hex || '', label, filterText, '4');
                if (alternate && alternate !== label) add(alternate, 'Constant', shade.hex || '', alternate, filterText, '4');
            });
        });
        items.sort((left, right) => left.sortText.localeCompare(right.sortText) || left.label.localeCompare(right.label));
        return items;
    }

    function loadCompletionItems() {
        completionItems = buildLocalCompletionItems();
        fetch('/api/lsp/completions').then(response => response.ok ? response.json() : null).then(payload => {
            if (payload && Array.isArray(payload.items) && payload.items.length) completionItems = payload.items;
        }).catch(() => {});
    }

    function completionPrefixContext(offset = caretOffset()) {
        const before = pre.textContent.slice(0, offset);
        const match = before.match(/[A-Za-z_][A-Za-z0-9_.[\]]*$/);
        if (!match) return null;
        return { prefix: match[0], start: offset - match[0].length, end: offset };
    }

    function filterCompletionItems(prefix) {
        const raw = String(prefix || '');
        const lower = raw.toLowerCase();
        const scope = lower.startsWith('icons.') ? 'icons.' : lower.startsWith('colors.') ? 'colors.' : null;
        const pool = scope ? completionItems.filter(item => item.label.toLowerCase().startsWith(scope)) : completionItems;
        const scored = [];
        for (const item of pool) {
            const label = item.label.toLowerCase();
            const filterText = String(item.filterText || item.label).toLowerCase();
            let score = null;
            if (raw && label.startsWith(lower)) score = 0;
            else if (raw && filterText.startsWith(lower)) score = 1;
            else if (raw && filterText.includes(lower)) score = 2;
            if (score !== null) scored.push({ item, score });
        }
        scored.sort((left, right) => left.score - right.score || left.item.sortText.localeCompare(right.item.sortText) || left.item.label.localeCompare(right.item.label));
        return scored.slice(0, 60).map(entry => entry.item);
    }

    function positionCompletionMenu() {
        const selection = window.getSelection();
        let rect = selection && selection.rangeCount ? selection.getRangeAt(0).getBoundingClientRect() : null;
        const hostRect = completionMenu.parentElement.getBoundingClientRect();
        if (!rect || (!rect.left && !rect.top)) rect = pre.getBoundingClientRect();
        const menuHeight = Math.min(completionMenu.scrollHeight || 280, 280);
        const width = completionMenu.offsetWidth || 360;
        const left = Math.max(0, Math.min(rect.left - hostRect.left, hostRect.width - width - 8));
        let top = rect.bottom - hostRect.top + 4;
        if (top + menuHeight > hostRect.height) top = Math.max(0, rect.top - hostRect.top - menuHeight - 4);
        completionMenu.style.left = `${left}px`;
        completionMenu.style.top = `${top}px`;
    }

    function renderCompletionMenu() {
        if (!completionMatches.length) return hideCompletions();
        completionIndex = Math.max(0, Math.min(completionIndex, completionMatches.length - 1));
        completionMenu.innerHTML = completionMatches.map((item, index) => `<div class="lumex-completion-item${index === completionIndex ? ' active' : ''}" data-completion-index="${index}" role="option" aria-selected="${index === completionIndex ? 'true' : 'false'}"><span class="lumex-completion-label">${escapeHtml(item.label)}</span><span class="lumex-completion-kind">${escapeHtml(item.kind || 'Symbol')}</span><span class="lumex-completion-detail">${escapeHtml(item.detail || '')}</span></div>`).join('');
        completionMenu.classList.remove('hidden');
        positionCompletionMenu();
        const active = completionMenu.querySelector('.lumex-completion-item.active');
        if (active) active.scrollIntoView({ block: 'nearest' });
    }

    function hideCompletions() {
        completionMenu.classList.add('hidden');
        completionMenu.innerHTML = '';
        completionMatches = [];
        completionIndex = 0;
        completionRange = null;
    }

    function showCompletions(force = false) {
        if (!completionItems.length) return false;
        const context = completionPrefixContext();
        if (!context) return hideCompletions(), false;
        const namespacePrefix = context.prefix.startsWith('Icons.') || context.prefix.startsWith('Colors.');
        if (!force && context.prefix.length < (namespacePrefix ? context.prefix.indexOf('.') + 1 : 2)) return hideCompletions(), false;
        const matches = filterCompletionItems(context.prefix);
        if (!matches.length) return hideCompletions(), false;
        completionRange = context;
        completionMatches = matches;
        completionIndex = 0;
        renderCompletionMenu();
        return true;
    }

    function acceptCompletion(index) {
        const item = completionMatches[index];
        const range = completionRange;
        if (!item || !range) return;
        const current = pre.textContent;
        rememberEditorCaret();
        pre.textContent = current.slice(0, range.start) + item.insertText + current.slice(range.end);
        render();
        setCaret(range.start + item.insertText.length);
        recordEditorHistory();
        hideCompletions();
        pre.focus();
    }

    completionMenu.addEventListener('mousedown', event => {
        const target = event.target instanceof Element ? event.target.closest('[data-completion-index]') : null;
        if (!target) return;
        event.preventDefault();
        acceptCompletion(Number(target.dataset.completionIndex));
    });

    loadCompletionItems();

    function tokenize(line) {
        const re = /("(?:[^"\\]|\\.)*"|\/\/.*$|\b(?:Icons|Colors)\.[A-Za-z0-9_.[\]]+|\blx_[a-z0-9_]+\b|\b(?:module|import|public|pubx|const|let|var|state|fixv|mutv|fn|fnx|class|struct|store|screen|action|reduce|view|tx|model|train|infer|lx_store|lx_ui_screen|lx_model|if|else|while|for|lx_test|return|giv|pullx|true|false|Void|void|Int|Float|Bool|String|List|Map|Array|Result|Tensor)\b|\b\d+(?:\.\d+)?\b)/g;
        return line.replace(re, m => {
            let cls = 'tok-number';
            if (m[0] === '"') cls = 'tok-string';
            else if (m.startsWith('//')) cls = 'tok-comment';
            else if (/^(Icons|Colors)\./.test(m)) cls = 'tok-constant';
            else if (m.startsWith('lx_')) cls = 'tok-builtin';
            else if (KEYWORDS.includes(m)) cls = 'tok-keyword';
            return `<span class="${cls}">${m}</span>`;
        });
    }

    function computeFolds(lines) {
        const stack = [];
        const folds = {};
        lines.forEach((line, i) => {
            const clean = line.split('//')[0].replace(/"(?:[^"\\]|\\.)*"/g, '""');
            for (const ch of clean) {
                if (ch === '{') stack.push(i);
                else if (ch === '}') {
                    const start = stack.pop();
                    if (start !== undefined && i > start) folds[start] = i;
                }
            }
        });
        return folds;
    }

    function isHidden(lineIndex, folds) {
        for (const start of folded) {
            if (folds[start] !== undefined && lineIndex > start && lineIndex <= folds[start]) return true;
        }
        return false;
    }

    function renderGutter(lines, folds) {
        let html = '';
        const diagnostics = window.lumexDiagnostics || [];
        lines.forEach((_, i) => {
            const canFold = folds[i] !== undefined;
            const isFolded = folded.has(i);
            const lineDiagnostic = diagnostics.find(diagnostic => diagnostic.line === i + 1);
            const marker = lineDiagnostic ? `<span class="diag-dot ${lineDiagnostic.severity}" title="${lineDiagnostic.message.replace(/"/g, '&quot;')}">●</span>` : '';
            html += `<div class="gutter-line">${canFold ? `<button class="fold-btn ${isFolded ? 'folded' : ''}" onclick="window.lumexToggleFold(${i})" title="${isFolded ? 'Expand' : 'Collapse'} block"><i class="fa-solid fa-${isFolded ? 'plus' : 'minus'}"></i></button>` : ''}<span>${i + 1}</span>${marker}</div>`;
        });
        gutter.innerHTML = html;
        gutter.scrollTop = pre.scrollTop;
    }

    function renderMinimap(lines) {
        const minimap = document.getElementById('codeMinimapLines');
        if (!minimap) return;
        minimap.innerHTML = lines.map(line =>
            `<div class="minimap-line">${tokenize(escapeHtml(line)).replace(/  +/g, m => '&nbsp;'.repeat(m.length)).slice(0, 900)}</div>`
        ).join('');
    }

    function render() {
        const NL = String.fromCharCode(10);
        const code = pre.textContent.split(String.fromCharCode(13) + NL).join(NL);
        const diagnostics = typeof window.lumexAnalyzeSource === 'function' ? window.lumexAnalyzeSource(code) : [];
        window.lumexDiagnostics = diagnostics;
        const lines = code.split(NL);
        const folds = computeFolds(lines);
        let html = '';
        lines.forEach((line, i) => {
            const hidden = isHidden(i, folds);
            const foldInfo = folded.has(i) && folds[i] !== undefined ? ` data-fold="⋯ ${folds[i] - i - 1} lines"` : '';
            const lineDiagnostic = diagnostics.find(diagnostic => diagnostic.line === i + 1);
            const diagAttr = lineDiagnostic ? ` data-diag="${lineDiagnostic.severity}"` : '';
            html += `<span class="code-line${hidden ? ' hidden-line' : ''}" data-line="${i + 1}"${diagAttr}${foldInfo}>${tokenize(escapeHtml(line))}</span>`;
            if (i < lines.length - 1) html += NL;
        });
        pre.innerHTML = html;
        renderGutter(lines, folds);
        renderMinimap(lines);
        if (typeof window.lumexSyncEditorScrollbar === 'function') window.lumexSyncEditorScrollbar();
        if (typeof window.lumexRenderDiagnostics === 'function') window.lumexRenderDiagnostics(diagnostics);
        if (typeof window.updateCodePreview === 'function') window.updateCodePreview();
    }

    function caretOffset() {
        const sel = window.getSelection();
        if (!sel || !sel.rangeCount) return 0;
        const range = sel.getRangeAt(0).cloneRange();
        const all = document.createRange();
        all.selectNodeContents(pre);
        all.setEnd(range.endContainer, range.endOffset);
        return all.toString().length;
    }

    function setCaret(offset) {
        const walker = document.createTreeWalker(pre, NodeFilter.SHOW_TEXT);
        let node, count = 0;
        while ((node = walker.nextNode())) {
            if (count + node.length >= offset) {
                const r = document.createRange();
                r.setStart(node, Math.max(0, offset - count));
                r.collapse(true);
                const sel = window.getSelection();
                sel.removeAllRanges();
                sel.addRange(r);
                return;
            }
            count += node.length;
        }
        const r = document.createRange();
        r.selectNodeContents(pre);
        r.collapse(false);
        const sel = window.getSelection();
        sel.removeAllRanges();
        sel.addRange(r);
    }

    function offsetPoint(target) {
        const walker = document.createTreeWalker(pre, NodeFilter.SHOW_TEXT);
        let node;
        let count = 0;
        while ((node = walker.nextNode())) {
            if (count + node.length >= target) return { node, offset: Math.max(0, Math.min(node.length, target - count)) };
            count += node.length;
        }
        return null;
    }

    window.lumexSelectRange = function (start, length, line, focusEditor) {
        const from = offsetPoint(Math.max(0, start));
        const to = offsetPoint(Math.max(0, start + Math.max(0, length)));
        if (!from || !to) return setCaret(start);
        const range = document.createRange();
        range.setStart(from.node, from.offset);
        range.setEnd(to.node, to.offset);
        const sel = window.getSelection();
        sel.removeAllRanges();
        sel.addRange(range);
        if (focusEditor !== false) pre.focus();
        if (typeof line === 'number') {
            const lineElement = pre.querySelector(`[data-line="${line}"]`);
            if (lineElement) lineElement.scrollIntoView({ block: 'center' });
        }
    };

    const editorHistory = [];
    let editorHistoryIndex = -1;
    let applyingEditorHistory = false;
    const editorHistoryLimit = 200;

    function editorCaretOffset() {
        const selection = window.getSelection();
        return selection && selection.anchorNode && pre.contains(selection.anchorNode) ? caretOffset() : 0;
    }

    function updateEditorHistoryButtons() {
        const canUndo = editorHistoryIndex > 0;
        const canRedo = editorHistoryIndex >= 0 && editorHistoryIndex < editorHistory.length - 1;
        document.querySelectorAll('[data-editor-action="undo"]').forEach(button => { button.disabled = !canUndo; });
        document.querySelectorAll('[data-editor-action="redo"]').forEach(button => { button.disabled = !canRedo; });
    }

    function rememberEditorCaret() {
        const state = editorHistory[editorHistoryIndex];
        const selection = window.getSelection();
        if (state && selection && selection.anchorNode && pre.contains(selection.anchorNode)) {
            state.caret = caretOffset();
        }
    }

    function recordEditorHistory() {
        if (applyingEditorHistory) return;
        const state = { code: pre.textContent.replace(/\r\n/g, '\n'), caret: editorCaretOffset() };
        const current = editorHistory[editorHistoryIndex];
        if (current && current.code === state.code) {
            current.caret = state.caret;
            updateEditorHistoryButtons();
            return;
        }
        editorHistory.splice(editorHistoryIndex + 1);
        editorHistory.push(state);
        if (editorHistory.length > editorHistoryLimit) {
            editorHistory.shift();
        }
        editorHistoryIndex = editorHistory.length - 1;
        updateEditorHistoryButtons();
    }

    function resetEditorHistory() {
        editorHistory.length = 0;
        editorHistory.push({ code: pre.textContent.replace(/\r\n/g, '\n'), caret: editorCaretOffset() });
        editorHistoryIndex = 0;
        updateEditorHistoryButtons();
    }

    function restoreEditorHistory(index) {
        const state = editorHistory[index];
        if (!state) return;
        applyingEditorHistory = true;
        try {
            pre.textContent = state.code;
            folded.clear();
            render();
            pre.focus();
            setCaret(state.caret);
        } finally {
            applyingEditorHistory = false;
        }
        updateEditorHistoryButtons();
    }

    window.lumexResetEditorHistory = resetEditorHistory;
    window.lumexRecordEditorHistory = recordEditorHistory;
    window.lumexUndoEditor = function () {
        if (editorHistoryIndex <= 0) return;
        rememberEditorCaret();
        editorHistoryIndex -= 1;
        restoreEditorHistory(editorHistoryIndex);
    };
    window.lumexRedoEditor = function () {
        if (editorHistoryIndex >= editorHistory.length - 1) return;
        rememberEditorCaret();
        editorHistoryIndex += 1;
        restoreEditorHistory(editorHistoryIndex);
    };

    window.lumexJumpToLine = function (line, offset) {
        const code = pre.textContent;
        const starts = [0];
        for (let i = 0; i < code.length; i++) if (code[i] === String.fromCharCode(10)) starts.push(i + 1);
        const target = typeof offset === 'number' ? offset : Math.min(code.length, starts[Math.max(0, line - 1)] || 0);
        pre.focus();
        setCaret(target);
        const lineElement = pre.querySelector(`[data-line="${line}"]`);
        if (lineElement) lineElement.scrollIntoView({ block: 'center' });
    };

    window.lumexIndentLine = function (direction) {
        const offset = caretOffset();
        const code = pre.textContent;
        const lineStart = code.lastIndexOf('\n', offset - 1) + 1;
        const lineEnd = code.indexOf('\n', offset);
        const end = lineEnd === -1 ? code.length : lineEnd;
        const line = code.slice(lineStart, end);
        const changed = direction > 0 ? `    ${line}` : line.replace(/^ {1,4}/, '');
        const offsetChange = changed.length - line.length;

        rememberEditorCaret();
        pre.textContent = code.slice(0, lineStart) + changed + code.slice(end);
        render();
        setCaret(Math.max(lineStart, offset + offsetChange));
        recordEditorHistory();
    };

    Object.defineProperty(pre, 'value', {
        get() { return pre.textContent.replace(/\r\n/g, '\n'); },
        set(v) {
            const code = v == null ? '' : String(v);
            const changed = code !== pre.textContent;
            if (changed) rememberEditorCaret();
            pre.textContent = code;
            folded.clear();
            render();
            pre.scrollTop = 0;
            gutter.scrollTop = 0;
            if (changed) recordEditorHistory();
        }
    });

    window.lumexToggleFold = function (line) {
        if (folded.has(line)) folded.delete(line);
        else folded.add(line);
        render();
    };

    pre.addEventListener('input', () => {
        const offset = caretOffset();
        render();
        setCaret(offset);
        showCompletions(false);
        window.updateCodePreview();
        recordEditorHistory();
    });
    pre.addEventListener('beforeinput', rememberEditorCaret);
    document.addEventListener('selectionchange', () => {
        rememberEditorCaret();
        const selection = window.getSelection();
        if (!selection || !selection.anchorNode || !pre.contains(selection.anchorNode)) hideCompletions();
    });
    function syncMinimapViewport() {
        const viewport = document.getElementById('codeMinimapViewport');
        const minimap = document.getElementById('codeMinimap');
        if (!viewport || !minimap) return;
        const maxScroll = Math.max(1, pre.scrollHeight - pre.clientHeight);
        const ratio = pre.scrollTop / maxScroll;
        const visibleRatio = Math.min(1, pre.clientHeight / Math.max(1, pre.scrollHeight));
        const height = Math.max(18, Math.round(minimap.clientHeight * visibleRatio));
        const top = Math.round((minimap.clientHeight - height) * ratio);
        viewport.style.height = `${height}px`;
        viewport.style.top = `${top}px`;
    }

    const scrollbar = document.getElementById('codeEditorScrollbar');
    const scrollbarThumb = document.getElementById('codeEditorScrollbarThumb');
    function syncEditorScrollbar() {
        if (!scrollbar || !scrollbarThumb) return;
        const trackHeight = scrollbar.clientHeight;
        const maxScroll = Math.max(0, pre.scrollHeight - pre.clientHeight);
        const thumbHeight = maxScroll === 0
            ? trackHeight
            : Math.max(20, Math.round(trackHeight * pre.clientHeight / pre.scrollHeight));
        const travel = Math.max(0, trackHeight - thumbHeight);
        const top = maxScroll === 0 ? 0 : Math.round(travel * pre.scrollTop / maxScroll);
        scrollbarThumb.style.height = `${thumbHeight}px`;
        scrollbarThumb.style.top = `${top}px`;
        scrollbar.setAttribute('aria-valuemin', '0');
        scrollbar.setAttribute('aria-valuemax', String(maxScroll));
        scrollbar.setAttribute('aria-valuenow', String(Math.round(pre.scrollTop)));
    }
    window.lumexSyncEditorScrollbar = syncEditorScrollbar;

    pre.addEventListener('scroll', () => {
        gutter.scrollTop = pre.scrollTop;
        syncMinimapViewport();
        syncEditorScrollbar();
    });
    window.addEventListener('resize', () => {
        syncMinimapViewport();
        syncEditorScrollbar();
    });
    let scrollbarDrag = null;
    scrollbarThumb?.addEventListener('pointerdown', event => {
        event.preventDefault();
        event.stopPropagation();
        scrollbarDrag = { y: event.clientY, scrollTop: pre.scrollTop };
        scrollbarThumb.setPointerCapture(event.pointerId);
    });
    scrollbarThumb?.addEventListener('pointermove', event => {
        if (!scrollbarDrag) return;
        const trackTravel = scrollbar.clientHeight - scrollbarThumb.offsetHeight;
        if (trackTravel <= 0) return;
        const scrollRange = pre.scrollHeight - pre.clientHeight;
        pre.scrollTop = scrollbarDrag.scrollTop + (event.clientY - scrollbarDrag.y) * scrollRange / trackTravel;
    });
    scrollbarThumb?.addEventListener('pointerup', () => { scrollbarDrag = null; });
    scrollbarThumb?.addEventListener('pointercancel', () => { scrollbarDrag = null; });
    scrollbar?.addEventListener('pointerdown', event => {
        if (event.target === scrollbarThumb) return;
        const rect = scrollbar.getBoundingClientRect();
        const ratio = Math.max(0, Math.min(1, (event.clientY - rect.top) / rect.height));
        pre.scrollTop = ratio * Math.max(0, pre.scrollHeight - pre.clientHeight);
    });
    scrollbar?.addEventListener('wheel', event => {
        pre.scrollTop += event.deltaY;
        event.preventDefault();
    }, { passive: false });
    scrollbar?.addEventListener('keydown', event => {
        const step = event.key === 'PageDown' ? pre.clientHeight
            : event.key === 'PageUp' ? -pre.clientHeight
            : event.key === 'ArrowDown' ? 40
            : event.key === 'ArrowUp' ? -40
            : event.key === 'Home' ? -pre.scrollTop
            : event.key === 'End' ? pre.scrollHeight - pre.clientHeight - pre.scrollTop
            : null;
        if (step === null) return;
        pre.scrollTop += step;
        event.preventDefault();
    });
    document.getElementById('codeMinimap')?.addEventListener('click', event => {
        const minimap = document.getElementById('codeMinimap');
        const rect = minimap.getBoundingClientRect();
        const ratio = Math.max(0, Math.min(1, (event.clientY - rect.top) / rect.height));
        pre.scrollTop = ratio * Math.max(0, pre.scrollHeight - pre.clientHeight);
        syncMinimapViewport();
    });
    function insertAtCaret(text) {
        const offset = caretOffset();
        const current = pre.textContent;
        rememberEditorCaret();
        pre.textContent = current.slice(0, offset) + text + current.slice(offset);
        render();
        setCaret(offset + text.length);
        recordEditorHistory();
    }

    pre.addEventListener('keydown', e => {
        const key = e.key.toLowerCase();
        if (!completionMenu.classList.contains('hidden')) {
            if (e.key === 'ArrowDown') {
                e.preventDefault();
                completionIndex = (completionIndex + 1) % completionMatches.length;
                renderCompletionMenu();
                return;
            }
            if (e.key === 'ArrowUp') {
                e.preventDefault();
                completionIndex = (completionIndex - 1 + completionMatches.length) % completionMatches.length;
                renderCompletionMenu();
                return;
            }
            if (e.key === 'Enter' || e.key === 'Tab') {
                e.preventDefault();
                acceptCompletion(completionIndex);
                return;
            }
            if (e.key === 'Escape') {
                e.preventDefault();
                hideCompletions();
                return;
            }
        }
        if ((e.ctrlKey || e.metaKey) && (e.code === 'Space' || key === ' ')) {
            e.preventDefault();
            showCompletions(true);
        } else if ((e.ctrlKey || e.metaKey) && key === 'z') {
            e.preventDefault();
            if (e.shiftKey) window.lumexRedoEditor();
            else window.lumexUndoEditor();
        } else if ((e.ctrlKey || e.metaKey) && key === 'y') {
            e.preventDefault();
            window.lumexRedoEditor();
        } else if (e.key === 'Tab') {
            e.preventDefault();
            if (e.shiftKey) window.lumexIndentLine(-1);
            else window.lumexIndentLine(1);
        } else if (e.key === 'Enter') {
            e.preventDefault();
            insertAtCaret('\n');
        }
    });

    resetEditorHistory();
    render();
})();
