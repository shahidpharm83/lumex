let editorFontSize = 12;
let editorLineSpacing = 1.6;

function syncEditorTypography() {
    document.documentElement.style.setProperty('--editor-font-size', `${editorFontSize}px`);
    document.documentElement.style.setProperty('--editor-line-height', String(editorLineSpacing));
    document.documentElement.style.setProperty('--editor-line-height-px', `${editorFontSize * editorLineSpacing}px`);
    window.lumexSyncEditorScrollbar?.();
}

function changeEditorFont(delta) {
    editorFontSize = Math.max(9, Math.min(24, editorFontSize + delta));
    document.getElementById('editorFontLabel').innerText = `${editorFontSize}px`;
    syncEditorTypography();
}

function changeEditorLineSpacing(delta) {
    editorLineSpacing = Math.max(1, Math.min(2.4, Math.round((editorLineSpacing + delta) * 10) / 10));
    document.getElementById('editorLineSpacingValue').innerText = `${editorLineSpacing.toFixed(1)}×`;
    syncEditorTypography();
}

function changeEditorIndent(direction) {
    window.lumexIndentLine?.(direction);
}

function toggleCodeFormatMenu(event) {
    event.preventDefault();
    event.stopPropagation();
    const submenu = document.getElementById('codeFormatMenu');
    if (submenu) submenu.classList.toggle('open');
}

function codeSelectionOffsets(pre) {
    const selection = window.getSelection();
    if (!selection || selection.rangeCount === 0) return null;
    const range = selection.getRangeAt(0);
    if (!pre.contains(range.commonAncestorContainer)) return null;
    const before = range.cloneRange();
    before.selectNodeContents(pre);
    before.setEnd(range.startContainer, range.startOffset);
    const start = before.toString().length;
    return { start, end: start + range.toString().length };
}

function formatLumexSource(source) {
    const lines = String(source || '').replace(/\r\n/g, '\n').split('\n');
    let depth = 0;
    const formatted = lines.map(raw => {
        const trimmed = raw.trim();
        if (!trimmed) return '';
        const closeLeading = trimmed.startsWith('}') ? 1 : 0;
        const indent = Math.max(0, depth - closeLeading);
        let opens = 0;
        let closes = 0;
        let quote = null;
        let escaped = false;
        let lineComment = false;
        let blockComment = false;
        for (let i = 0; i < trimmed.length; i += 1) {
            const ch = trimmed[i];
            const next = trimmed[i + 1];
            if (lineComment) break;
            if (blockComment) {
                if (ch === '*' && next === '/') { blockComment = false; i += 1; }
                continue;
            }
            if (escaped) { escaped = false; continue; }
            if (ch === '\\' && quote) { escaped = true; continue; }
            if (quote) { if (ch === quote) quote = null; continue; }
            if (ch === '"' || ch === "'") { quote = ch; continue; }
            if (ch === '/' && next === '/') { lineComment = true; i += 1; continue; }
            if (ch === '/' && next === '*') { blockComment = true; i += 1; continue; }
            if (ch === '{') opens += 1;
            else if (ch === '}') closes += 1;
        }
        depth = Math.max(0, depth + opens - closes);
        return `${'    '.repeat(indent)}${trimmed}`;
    }).join('\n');
    return `${formatted.replace(/[ \t]+$/gm, '').replace(/\n{3,}/g, '\n\n').replace(/\s+$/, '')}\n`;
}

async function formatLumexSourceWithSdk(source) {
    try {
        if (typeof window.lumexFormatSource !== 'function') throw new Error('SDK formatter is unavailable');
        const formatted = await window.lumexFormatSource(source);
        if (typeof logToConsole === 'function') {
            logToConsole('[Editor] Used SDK lumex fmt (80-col wrap, AST verified).');
        }
        return formatted;
    } catch (error) {
        if (typeof logToConsole === 'function') {
            logToConsole(`[Editor] SDK formatter unavailable (${error.message}); used local indentation rules.`);
        }
        return formatLumexSource(source);
    }
}

function syncEditorFormatToProject(code) {
    if (typeof currentProject === 'undefined' || !currentProject || !Array.isArray(currentProject.files)) return;
    if (typeof activeFileKey === 'undefined' || !activeFileKey) return;
    const active = currentProject.files.find(node => node.key === activeFileKey);
    if (active && typeof active.code === 'string') active.code = code;
    if (typeof persistWorkspace === 'function') persistWorkspace();
}

async function formatEditorDocument(pre, label) {
    const source = pre.value;
    const formatted = await formatLumexSourceWithSdk(source);
    if (formatted === source) {
        if (typeof logToConsole === 'function') logToConsole(`[Editor] ${label} already formatted.`);
        return;
    }
    pre.value = formatted;
    syncEditorFormatToProject(formatted);
    if (typeof logToConsole === 'function') logToConsole(`[Editor] ${label} formatted.`);
}

function editorContextAction(action) {
    const pre = document.getElementById('codeEditor');
    const menu = document.getElementById('codeContextMenu');
    if (!pre || !menu) return;
    menu.classList.remove('open');
    const formatSubmenu = document.getElementById('codeFormatMenu');
    if (formatSubmenu) formatSubmenu.classList.remove('open');
    pre.focus();

    if (action === 'undo') window.lumexUndoEditor?.();
    else if (action === 'redo') window.lumexRedoEditor?.();
    else if (action === 'cut') document.execCommand('cut');
    else if (action === 'copy') document.execCommand('copy');
    else if (action === 'paste') {
        if (!navigator.clipboard?.readText) {
            logToConsole('[Editor] Clipboard access is unavailable in this browser context.');
            return;
        }
        navigator.clipboard.readText().then(text => {
            document.execCommand('insertText', false, text);
        }).catch(error => {
            logToConsole(`[Editor] Clipboard paste failed: ${error.message}`);
        });
    } else if (action === 'selectAll') {
        const range = document.createRange();
        range.selectNodeContents(pre);
        const selection = window.getSelection();
        selection.removeAllRanges();
        selection.addRange(range);
    } else if (action === 'indent') changeEditorIndent(1);
    else if (action === 'outdent') changeEditorIndent(-1);
    else if (action === 'formatDocument' || action === 'formatIndent') {
        formatEditorDocument(pre, 'Lumex source');
    } else if (action === 'formatSelection') {
        (async () => {
            const offsets = codeSelectionOffsets(pre);
            if (!offsets || offsets.end <= offsets.start) {
                await formatEditorDocument(pre, 'Lumex source');
                if (typeof logToConsole === 'function') logToConsole('[Editor] No selection; formatted the whole Lumex document.');
                return;
            }
            const source = pre.value;
            const lineStart = source.lastIndexOf('\n', offsets.start - 1) + 1;
            const baseIndent = (source.slice(lineStart, offsets.start).match(/^[ \t]*/) || [''])[0];
            const selected = source.slice(offsets.start, offsets.end);
            const formattedSelected = (await formatLumexSourceWithSdk(selected))
                .split('\n')
                .map(line => line ? `${baseIndent}${line}` : '')
                .join('\n');
            const next = `${source.slice(0, offsets.start)}${formattedSelected}${source.slice(offsets.end)}`;
            if (next === source) {
                if (typeof logToConsole === 'function') logToConsole('[Editor] Selection already formatted.');
                return;
            }
            pre.value = next;
            syncEditorFormatToProject(next);
            if (typeof logToConsole === 'function') logToConsole('[Editor] Lumex selection formatted.');
        })();
    } else if (action === 'trimTrailingWhitespace') {
        pre.value = pre.value.split('\n').map(line => line.replace(/[ \t]+$/, '')).join('\n');
        syncEditorFormatToProject(pre.value);
        logToConsole('[Editor] Trailing whitespace removed.');
    } else if (action === 'lineSpacingDecrease') changeEditorLineSpacing(-0.1);
    else if (action === 'lineSpacingIncrease') changeEditorLineSpacing(0.1);
}

document.addEventListener('DOMContentLoaded', () => {
    const pre = document.getElementById('codeEditor');
    const menu = document.getElementById('codeContextMenu');
    if (!pre || !menu) return;

    pre.addEventListener('contextmenu', event => {
        event.preventDefault();
        if (typeof window.lumexPopulateQuickFixes === 'function') window.lumexPopulateQuickFixes(event);
        menu.style.left = `${Math.min(event.clientX, window.innerWidth - 190)}px`;
        menu.style.top = `${Math.min(event.clientY, window.innerHeight - 260)}px`;
        menu.classList.add('open');
    });
    document.addEventListener('mousedown', event => {
        if (!menu.contains(event.target)) menu.classList.remove('open');
    });
    document.addEventListener('keydown', event => {
        if (event.key === 'Escape') menu.classList.remove('open');
    });
});

function applySuggestedCode(code) {
    const editor = document.getElementById('codeEditor');
    if (!editor) return;
    editor.value = code;
    const active = currentProject && Array.isArray(currentProject.files)
        ? currentProject.files.find(node => node.key === activeFileKey)
        : null;
    if (active) active.code = code;
    persistWorkspace();
    logToConsole(`[IDE] Inserted AI agent suggested code into editor.`);
}

function agentToolNormalizePath(path) {
    return String(path || '').replace(/\\/g, '/').replace(/^\/+/, '').trim();
}

function agentToolEnsureProject() {
    if (!currentProject) currentProject = { name: 'AI Project', files: [], expandedFolders: [] };
    return ensureProjectNodes(currentProject);
}

function agentToolFileNode(path) {
    const normalized = agentToolNormalizePath(path);
    return agentToolEnsureProject().find(node => node.type === 'file' && node.path === normalized) || null;
}

function agentToolWriteFile(path, content) {
    const normalized = agentToolNormalizePath(path);
    if (!normalized) throw new Error('Agent tool returned an empty file path.');
    const issue = validateLumexProjectPath(normalized, 'file');
    if (issue) throw new Error(`${issue} ${lumexNameRule()}.`);
    const nodes = agentToolEnsureProject();
    let node = nodes.find(item => item.type === 'file' && item.path === normalized);
    if (!node) {
        const slash = normalized.lastIndexOf('/');
        const parent = slash < 0 ? '' : normalized.slice(0, slash);
        node = {
            key: `file:${normalized}`,
            type: 'file',
            path: normalized,
            label: normalized,
            name: treePathName(normalized),
            icon: 'fa-file-code',
            accent: 'text-indigo-400',
            code: String(content || ''),
            status: 'created',
            createdAt: new Date().toISOString()
        };
        currentProject.files.push(node);
        if (parent && !currentProject.expandedFolders.includes(parent)) currentProject.expandedFolders.push(parent);
    } else {
        node.code = String(content || '');
        node.status = 'modified';
    }
    renderProjectFiles(currentProject);
    persistWorkspace();
    openProjectFile(node.key);
    logToConsole(`[Agent] Live-coded ${escapeHtml(normalized)}.`);
    return node;
}

function agentToolReplaceInFile(path, find, replace) {
    const node = agentToolFileNode(path);
    if (!node) throw new Error(`Agent tool target not found: ${path}`);
    const needle = String(find || '');
    if (!needle) throw new Error('Replacement target was empty.');
    if (!String(node.code || '').includes(needle)) throw new Error(`Replacement target not found in ${node.path}.`);
    node.code = String(node.code).split(needle).join(String(replace || ''));
    node.status = 'modified';
    renderProjectFiles(currentProject);
    persistWorkspace();
    openProjectFile(node.key);
    logToConsole(`[Agent] Replaced text in ${escapeHtml(node.path)}.`);
    return node;
}

function agentToolMoveFile(from, to) {
    const oldPath = agentToolNormalizePath(from);
    const newPath = agentToolNormalizePath(to);
    if (!oldPath || !newPath) throw new Error('Move tool requires from and to paths.');
    const issue = validateLumexProjectPath(newPath, 'file');
    if (issue) throw new Error(`${issue} ${lumexNameRule()}.`);
    const nodes = agentToolEnsureProject();
    const affected = nodes.filter(node => node.path === oldPath || node.path.startsWith(`${oldPath}/`));
    if (!affected.length) throw new Error(`Move source not found: ${oldPath}`);
    if (nodes.some(node => !affected.includes(node) && node.path === newPath)) throw new Error(`Destination already exists: ${newPath}`);
    if (typeof syncExpandedPaths === 'function') syncExpandedPaths(oldPath, newPath);
    if (typeof syncActiveFilePath === 'function') syncActiveFilePath(oldPath, newPath);
    if (typeof syncLocalHandlePaths === 'function') syncLocalHandlePaths(oldPath, newPath);
    affected.forEach(node => {
        const migrated = node.path === oldPath ? newPath : `${newPath}/${node.path.slice(oldPath.length + 1)}`;
        node.path = migrated;
        node.label = migrated;
        node.name = treePathName(migrated);
        node.key = `file:${migrated}`;
        node.status = 'modified';
    });
    const slash = newPath.lastIndexOf('/');
    const parent = slash < 0 ? '' : newPath.slice(0, slash);
    if (parent && !currentProject.expandedFolders.includes(parent)) currentProject.expandedFolders.push(parent);
    const wasActive = activeFileKey === `file:${oldPath}`;
    if (wasActive) activeFileKey = `file:${newPath}`;
    renderProjectFiles(currentProject);
    persistWorkspace();
    if (wasActive) openProjectFile(`file:${newPath}`);
    logToConsole(`[Agent] Moved ${escapeHtml(oldPath)} to ${escapeHtml(newPath)}.`);
}

function agentToolDeleteFile(path) {
    const normalized = agentToolNormalizePath(path);
    const nodes = agentToolEnsureProject();
    const affected = nodes.filter(node => node.path === normalized || node.path.startsWith(`${normalized}/`));
    if (!affected.length) throw new Error(`Delete target not found: ${normalized}`);
    currentProject.files = nodes.filter(node => !affected.includes(node));
    currentProject.expandedFolders = (currentProject.expandedFolders || []).filter(folder => folder !== normalized && !folder.startsWith(`${normalized}/`));
    const editor = document.getElementById('codeEditor');
    if (affected.some(node => node.key === activeFileKey)) {
        activeFileKey = null;
        if (editor) editor.value = '';
        const title = document.getElementById('activeFileName');
        if (title) title.textContent = `${currentProject.name}/`;
        const first = currentProject.files.find(node => node.type === 'file');
        if (first) openProjectFile(first.key);
    }
    renderProjectFiles(currentProject);
    persistWorkspace();
    logToConsole(`[Agent] Deleted ${escapeHtml(normalized)}.`);
}

window.lumexAgentApplyToolEvent = function (event) {
    const tool = String((event && event.tool) || '').toLowerCase();
    const result = (event && event.result) || {};
    if (tool === 'run_command') {
        if (result.stdout) logToConsole(`[Agent Shell] ${escapeHtml(String(result.stdout).trim())}`);
        if (result.stderr) logToConsole(`[Agent Shell Error] ${escapeHtml(String(result.stderr).trim())}`);
        logToConsole(`[Agent] Shell ${result.success ? 'completed' : 'failed'}: ${escapeHtml(result.command || 'command')}`);
        return;
    }
    if (result.success === false) {
        logToConsole(`[Agent Tool] ${escapeHtml(tool)} failed: ${escapeHtml(result.error || 'unknown error')}`);
        return;
    }
    try {
        if (tool === 'write_file' || tool === 'live_code') agentToolWriteFile(result.path || result.editor_path, result.content || '');
        else if (tool === 'replace_in_file') agentToolReplaceInFile(result.path || result.editor_path, event.args?.find ?? '', event.args?.replace ?? '');
        else if (tool === 'move_file' || tool === 'rename_file') agentToolMoveFile(result.from || event.args?.from, result.to || event.args?.to);
        else if (tool === 'delete_file') agentToolDeleteFile(result.path || event.args?.path);
        else if (tool === 'search_files') {
            const matches = Array.isArray(result.matches) ? result.matches : [];
            if (!matches.length) logToConsole(`[Agent Search] No matches for ${escapeHtml(result.query || '')}.`);
            else matches.slice(0, 20).forEach(match => logToConsole(`[Agent Search] ${escapeHtml(match)}`));
        }
        if (typeof setSaveStatus === 'function') setSaveStatus(`AI edit ${timestamp && typeof timestamp === 'function' ? timestamp() : ''}`);
    } catch (error) {
        logToConsole(`[Agent Tool] ${escapeHtml(tool)} UI sync failed: ${escapeHtml(error.message)}`);
    }
};

