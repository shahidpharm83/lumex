(function () {
    const tabsEl = document.getElementById('editorTabs');
    const fileNameEl = document.getElementById('activeFileName');
    const editor = document.getElementById('codeEditor');
    const editorTabs = [];
    let activeTabId = null;
    let tabSequence = 0;
    let untitledSequence = 0;
    let syncingTab = false;
    let terminalMaximized = false;

    function openIdeModal(options) {
        return new Promise(resolve => {
            const root = document.getElementById('ideModalRoot');
            if (!root) {
                resolve({ action: 'cancel', value: null });
                return;
            }
            const actions = options.actions || [{ id: 'ok', label: 'OK', variant: 'primary' }];
            const buttons = actions.map(action => `<button type="button" class="ide-modal-button ${action.variant || ''}" data-modal-action="${ideEscape(action.id)}">${action.icon ? `<i class="fa-solid ${action.icon} mr-1"></i>` : ''}${ideEscape(action.label)}</button>`).join('');
            const input = options.input ? `<input id="ideModalInput" class="ide-modal-input" type="${options.input.type || 'text'}" value="${ideEscape(options.input.value || '')}" placeholder="${ideEscape(options.input.placeholder || '')}" autocomplete="off" spellcheck="false">` : '';
            root.innerHTML = `<div class="ide-modal" role="document"><div class="ide-modal-head"><div class="ide-modal-icon ${options.danger ? 'danger' : ''}"><i class="fa-solid ${options.icon || 'fa-bolt'}"></i></div><div class="ide-modal-title"><div class="ide-modal-eyebrow">${ideEscape(options.eyebrow || 'Lumex IDE Studio')}</div><h2>${ideEscape(options.title || 'Lumex')}</h2></div><button type="button" class="ide-modal-close" data-modal-action="cancel" aria-label="Close"><i class="fa-solid fa-xmark"></i></button></div><div class="ide-modal-body">${options.body || ''}${input}</div><div class="ide-modal-actions">${buttons}</div></div>`;
            root.classList.add('open');
            const finish = action => {
                const valueEl = document.getElementById('ideModalInput') || root.querySelector('[data-modal-value]');
                const value = valueEl ? valueEl.value : null;
                root.classList.remove('open');
                root.innerHTML = '';
                document.removeEventListener('keydown', onKeyDown);
                resolve({ action, value });
            };
            const onKeyDown = event => {
                if (event.key === 'Escape') finish('cancel');
                else if (event.key === 'Enter' && options.input && event.target.id !== 'ideModalInput') finish('ok');
            };
            document.addEventListener('keydown', onKeyDown);
            root.onmousedown = event => { if (event.target === root) finish('cancel'); };
            root.querySelectorAll('[data-modal-action]').forEach(button => button.addEventListener('click', () => finish(button.dataset.modalAction)));
            const inputEl = document.getElementById('ideModalInput');
            if (inputEl) {
                inputEl.focus();
                inputEl.select();
                inputEl.addEventListener('keydown', event => {
                    if (event.key === 'Enter') finish('ok');
                });
            } else {
                root.querySelector('.ide-modal-button.primary')?.focus();
            }
        });
    }

    window.idePrompt = function (title, message, defaultValue, placeholder) {
        return openIdeModal({
            title,
            eyebrow: 'Input required',
            icon: 'fa-keyboard',
            body: `<p>${ideEscape(message || '')}</p>`,
            input: { value: defaultValue || '', placeholder: placeholder || '' },
            actions: [
                { id: 'cancel', label: 'Cancel' },
                { id: 'ok', label: 'Continue', variant: 'primary', icon: 'fa-arrow-right' }
            ]
        }).then(result => result.action === 'ok' ? result.value : null);
    };

    window.ideConfirm = function (title, message, confirmLabel, danger) {
        return openIdeModal({
            title,
            eyebrow: danger ? 'Confirm action' : 'Confirmation',
            icon: danger ? 'fa-triangle-exclamation' : 'fa-circle-question',
            danger,
            body: `<p>${ideEscape(message || '')}</p>`,
            actions: [
                { id: 'cancel', label: 'Cancel' },
                { id: 'ok', label: confirmLabel || 'Confirm', variant: danger ? 'danger' : 'primary' }
            ]
        }).then(result => result.action === 'ok');
    };

    window.ideAlert = function (title, message, danger) {
        return openIdeModal({
            title,
            eyebrow: danger ? 'Attention' : 'Notification',
            icon: danger ? 'fa-triangle-exclamation' : 'fa-circle-info',
            danger,
            body: `<p>${ideEscape(message || '')}</p>`,
            actions: [{ id: 'ok', label: 'OK', variant: 'primary' }]
        }).then(() => undefined);
    };

    function ideEscape(value) {
        return String(value == null ? '' : value).replace(/[&<>"']/g, char => ({ '&': '&amp;', '<': '&lt;', '>': '&gt;', '"': '&quot;', "'": '&#39;' })[char]);
    }

    function ideTabLabel(path) {
        return String(path || '').split('/').pop() || String(path || 'Untitled');
    }

    function ideTabIcon(path) {
        if (/\.lumex$/i.test(path)) return 'fa-file-code';
        if (/\.(png|jpe?g|gif|webp|svg)$/i.test(path)) return 'fa-image';
        if (/\.md$|\.txt$/i.test(path)) return 'fa-file-lines';
        if (/\.(toml|json|ya?ml|env)$/i.test(path)) return 'fa-sliders';
        if (/\.sql$/i.test(path)) return 'fa-database';
        return 'fa-file';
    }

    function ideActiveTab() {
        return editorTabs.find(tab => tab.id === activeTabId) || null;
    }

    function renderIdeTabs() {
        if (!tabsEl) return;
        tabsEl.innerHTML = editorTabs.map(tab => {
            const active = tab.id === activeTabId;
            return `<div class="vs-tab${active ? ' active' : ''}" role="tab" aria-selected="${active}" data-ide-tab="${tab.id}" title="${ideEscape(tab.path)}" onclick="selectIdeTab('${tab.id}')"><i class="fa-solid ${ideTabIcon(tab.path)}"></i><span class="vs-tab-label">${ideEscape(ideTabLabel(tab.path))}</span>${tab.dirty ? '<span class="vs-tab-dirty" title="Unsaved changes">●</span>' : ''}<button type="button" class="vs-tab-close" aria-label="Close editor" onclick="event.stopPropagation(); closeIdeTab('${tab.id}')"><i class="fa-solid fa-xmark"></i></button></div>`;
        }).join('');
    }

    function ensureIdeTab(path, code) {
        const normalized = String(path || 'Untitled.lumex');
        let tab = editorTabs.find(item => item.path === normalized);
        if (!tab) {
            tab = { id: `ide-tab-${++tabSequence}`, path: normalized, code: typeof code === 'string' ? code : (editor ? editor.value : ''), dirty: false };
            editorTabs.push(tab);
        } else if (typeof code === 'string' && code !== tab.code) {
            tab.code = code;
        }
        activeTabId = tab.id;
        renderIdeTabs();
        return tab;
    }

    window.selectIdeTab = function (id) {
        const next = editorTabs.find(tab => tab.id === id);
        if (!next || next.id === activeTabId) return;
        const current = ideActiveTab();
        if (current) current.code = editor.value;
        syncingTab = true;
        activeTabId = next.id;
        editor.value = next.code;
        if (fileNameEl) fileNameEl.textContent = next.path;
        window.lumexResetEditorHistory?.();
        window.updateCodePreview?.();
        const diagnostics = typeof window.lumexAnalyzeSource === 'function' ? window.lumexAnalyzeSource(next.code) : [];
        window.lumexRenderDiagnostics?.(diagnostics);
        if (typeof setSaveStatus === 'function') setSaveStatus(next.dirty ? 'Unsaved' : 'Saved');
        setTimeout(() => { syncingTab = false; }, 0);
        renderIdeTabs();
        editor.focus();
    };

    window.closeIdeTab = function (id) {
        const index = editorTabs.findIndex(tab => tab.id === id);
        if (index < 0) return;
        const tab = editorTabs[index];
        const next = editorTabs[index + 1] || editorTabs[index - 1];
        editorTabs.splice(index, 1);
        if (tab.id !== activeTabId) {
            renderIdeTabs();
            return;
        }
        if (next) {
            selectIdeTab(next.id);
            return;
        }
        syncingTab = true;
        activeTabId = null;
        editor.value = '';
        if (fileNameEl) fileNameEl.textContent = 'Untitled';
        if (typeof setSaveStatus === 'function') setSaveStatus('No editor');
        setTimeout(() => { syncingTab = false; }, 0);
        renderIdeTabs();
    };

    window.closeActiveEditorTab = function () {
        if (activeTabId) closeIdeTab(activeTabId);
    };

    window.clearIdeTabs = function () {
        editorTabs.length = 0;
        syncingTab = true;
        activeTabId = null;
        if (tabsEl) tabsEl.innerHTML = '';
        if (editor) editor.value = '';
        if (fileNameEl) fileNameEl.textContent = '';
        if (typeof setSaveStatus === 'function') setSaveStatus('No editor');
        setTimeout(() => { syncingTab = false; }, 0);
        renderIdeTabs();
    };

    window.newIdeFile = function () {
        const path = `untitled${++untitledSequence}.lumex`;
        const tab = { id: `ide-tab-${++tabSequence}`, path, code: '', dirty: true };
        editorTabs.push(tab);
        selectIdeTab(tab.id);
        logToConsole(`[Editor] Opened ${path}.`);
    };

    window.saveIdeEditor = function () {
        const tab = ideActiveTab();
        if (tab) {
            tab.dirty = false;
            renderIdeTabs();
        }
        if (typeof persistWorkspace === 'function') persistWorkspace();
        if (typeof setSaveStatus === 'function') setSaveStatus(`Saved ${timestamp()}`);
        if (typeof saveActiveLocalFile === 'function') void saveActiveLocalFile();
    };

    function closeIdeMenus() {
        document.querySelectorAll('.vs-menu.open').forEach(menu => menu.classList.remove('open'));
    }

    function syncIdeRuntimeToggles() {
        const state = document.getElementById('ideHotReloadState');
        if (!state || !window.lumexDesktop?.getRuntime) return;
        window.lumexDesktop.getRuntime().then(runtime => {
            state.textContent = runtime.hotReload ? 'On' : 'Off';
        }).catch(() => {});
    }

    async function fetchLumexVersion() {
        try {
            const data = await fetch('/api/version').then(response => response.json());
            return data.version || '0.1.0';
        } catch (error) {
            return '0.1.0';
        }
    }

    function markWelcomeSeen(version) {
        try {
            localStorage.setItem('lumex.welcome.version', version);
        } catch (error) {}
    }

    function latestProjectName() {
        try {
            const stored = localStorage.getItem(PROJECT_KEY);
            return (stored && JSON.parse(stored).name) || (typeof currentProject !== 'undefined' && currentProject?.name) || 'current workspace';
        } catch (error) {
            return 'current workspace';
        }
    }

    let projectFolderHandle = null;

    window.clearProjectFolderHandle = function () {
        projectFolderHandle = null;
    };

    window.syncProjectStorageUI = function () {
        const electron = window.lumexRuntime === 'electron';
        const storage = document.querySelector('input[name="projStorage"]:checked')?.value || 'cloud';
        document.getElementById('storageCloudOption')?.classList.toggle('hidden', electron);
        document.getElementById('storageElectronNote')?.classList.toggle('hidden', !electron);
        document.getElementById('storageFolderField')?.classList.toggle('hidden', storage !== 'local');
        const hint = document.getElementById('storageModeHint');
        if (hint) hint.textContent = electron ? 'Electron: folder required' : 'Browser: local folder or cloud workspace';
    };

    let folderBrowseCurrentPath = '.';

    function folderBrowserRows(data) {
        const parent = data.parent ? `<button type="button" class="ide-folder-row" onclick="folderBrowseTo(${ideEscape(JSON.stringify(data.parent))})"><i class="fa-solid fa-arrow-up text-indigo-400"></i><span>..</span></button>` : '';
        const entries = (data.entries || []).map(entry => `<button type="button" class="ide-folder-row" onclick="folderBrowseTo(${ideEscape(JSON.stringify(entry.path))})"><i class="fa-solid fa-folder text-indigo-400"></i><span>${ideEscape(entry.name)}</span></button>`).join('');
        return parent + (entries || '<div class="ide-folder-empty">No subfolders</div>');
    }

    function folderBrowserBody(data) {
        return `<p>Choose a folder on this device. New project files will be written into a subfolder named after the project.</p><div class="ide-folder-browser"><div class="ide-folder-browser-bar"><input id="folderBrowserPath" data-modal-value type="text" value="${ideEscape(data.path)}" spellcheck="false"><button type="button" onclick="folderBrowseTo(document.getElementById('folderBrowserPath').value)"><i class="fa-solid fa-arrow-right mr-1"></i>Browse</button><button type="button" onclick="folderBrowseUp()"><i class="fa-solid fa-arrow-up mr-1"></i>Up</button></div><div id="folderBrowserList" class="ide-folder-browser-list">${folderBrowserRows(data)}</div></div>`;
    }

    window.folderBrowseTo = async function (target) {
        try {
            const data = await fetch(`/api/workspace/browse?path=${encodeURIComponent(String(target || '.').trim() || '.')}`).then(response => response.json());
            if (!data.success) throw new Error(data.error || 'Folder browse failed');
            folderBrowseCurrentPath = data.path;
            const input = document.getElementById('folderBrowserPath');
            if (input) input.value = data.path;
            const list = document.getElementById('folderBrowserList');
            if (list) list.innerHTML = folderBrowserRows(data);
        } catch (error) {
            await ideAlert('Folder browser failed', error.message, true);
        }
    };

    window.folderBrowseUp = function () {
        const current = document.getElementById('folderBrowserPath');
        void window.folderBrowseTo(current ? current.value : folderBrowseCurrentPath);
    };

    async function openFolderBrowser(initialPath) {
        try {
            const data = await fetch(`/api/workspace/browse?path=${encodeURIComponent(String(initialPath || '.').trim() || '.')}`).then(response => response.json());
            if (!data.success) throw new Error(data.error || 'Folder browse failed');
            folderBrowseCurrentPath = data.path;
            const result = await openIdeModal({
                title: 'Select project folder',
                eyebrow: 'Local storage',
                icon: 'fa-folder-open',
                body: folderBrowserBody(data),
                actions: [
                    { id: 'cancel', label: 'Cancel' },
                    { id: 'ok', label: 'Select folder', variant: 'primary', icon: 'fa-check' }
                ]
            });
            return result.action === 'ok' ? String(result.value || '').trim() : null;
        } catch (error) {
            await ideAlert('Folder browser failed', error.message, true);
            return null;
        }
    }

    window.chooseProjectFolder = async function () {
        const input = document.getElementById('projFolder');
        if (!input) return;
        window.clearProjectFolderHandle();
        if (window.lumexRuntime === 'electron') {
            if (typeof window.lumexDesktop?.pickFolder === 'function') {
                try {
                    const selected = await window.lumexDesktop.pickFolder();
                    if (!selected) return;
                    input.value = selected;
                    logToConsole(`[Project] Selected local folder ${selected}.`);
                    return;
                } catch (error) {
                    await ideAlert('Folder picker failed', error.message, true);
                }
            }
            const selected = await openFolderBrowser(input.value || '.');
            if (selected) {
                input.value = selected;
                logToConsole(`[Project] Selected local folder ${selected}.`);
            }
            return;
        }
        if (typeof window.showDirectoryPicker === 'function') {
            try {
                const handle = await window.showDirectoryPicker({ mode: 'readwrite' });
                projectFolderHandle = handle;
                input.value = handle.name || 'selected folder';
                logToConsole(`[Project] Selected local folder ${handle.name || 'workspace'}.`);
                return;
            } catch (error) {
                if (error.name === 'AbortError') return;
            }
        }
        const selected = await openFolderBrowser(input.value || '.');
        if (selected) {
            input.value = selected;
            logToConsole(`[Project] Selected local folder ${selected}.`);
        }
    };

    window.writeProjectToStorage = async function (project) {
        const files = (project.files || []).filter(node => node.type === 'file');
        if (projectFolderHandle && window.lumexRuntime !== 'electron') {
            const root = await projectFolderHandle.getDirectoryHandle(project.name, { create: true });
            for (const file of files) {
                const parts = String(file.path || '').split('/').filter(Boolean);
                if (!parts.length) continue;
                const filename = parts.pop();
                let directory = root;
                for (const part of parts) directory = await directory.getDirectoryHandle(part, { create: true });
                const handle = await directory.getFileHandle(filename, { create: true });
                const writable = await handle.createWritable();
                await writable.write(String(file.code || ''));
                await writable.close();
            }
            project.sourcePath = projectFolderHandle.name || project.name;
            logToConsole(`[Project] Wrote ${files.length} file(s) to local folder ${project.sourcePath}/${project.name}.`);
            return;
        }
        const data = await fetch('/api/workspace/create-project', {
            method: 'POST',
            headers: { 'Content-Type': 'application/json' },
            body: JSON.stringify({ path: project.folder || '.', name: project.name, files: files.map(file => ({ path: file.path, code: file.code })) })
        }).then(response => response.json());
        if (!data.success) throw new Error(data.error || 'Project folder write failed');
        project.sourcePath = data.path;
        logToConsole(`[Project] Wrote ${data.written} file(s) to ${data.path}.`);
    };

    window.saveProjectToCloud = async function (project) {
        const data = await fetch('/api/cloud/projects', {
            method: 'POST',
            headers: { 'Content-Type': 'application/json' },
            body: JSON.stringify({ name: project.name, project })
        }).then(response => response.json());
        if (!data.success) throw new Error(data.error || 'Cloud save failed');
        project.cloudPath = data.path;
        logToConsole(`[Project] Saved '${project.name}' to cloud workspace at ${data.savedAt}.`);
    };

    window.closeCurrentProject = async function () {
        if (!currentProject && !localDirHandle) {
            setSaveStatus('No project open');
            return;
        }
        const name = currentProject?.name || 'current project';
        if (!await ideConfirm('Close project', `Close '${name}'? Local files and cloud copies are kept. The new project wizard will open next.`, 'Close', false)) return;
        currentProject = null;
        localDirHandle = null;
        localFileHandles = new Map();
        localParentHandles = new Map();
        activeFileKey = null;
        projectFolderHandle = null;
        try {
            localStorage.removeItem(PROJECT_KEY);
        } catch (error) {}
        if (typeof window.clearIdeTabs === 'function') window.clearIdeTabs();
        else {
            document.getElementById('codeEditor').value = '';
            document.getElementById('activeFileName').innerText = '';
        }
        document.getElementById('paneFiles').innerHTML = `<div class="tree-project-heading"><i class="fa-solid fa-cube tree-project-icon"></i><div class="min-w-0 flex-1"><div class="tree-project-name">No project</div><div class="tree-project-meta">Lumex workspace · empty</div></div></div><div class="tree-root-row"><span>Explorer</span><span class="tree-root-actions"><button title="Open local folder" onclick="openLocalProject()"><i class="fa-solid fa-folder-open"></i></button><button title="New project" onclick="openProjectWizard()"><i class="fa-solid fa-file-circle-plus"></i></button></span></div><div class="px-2 py-6 text-[10px] text-slate-500 leading-relaxed">Open a local folder or create a project to see files here.</div>`;
        if (typeof renderDbManager === 'function') renderDbManager();
        persistWorkspace();
        setSaveStatus('Project closed');
        logToConsole(`[Project] Closed '${name}'. Local files and cloud copies were kept.`);
        openProjectWizard();
    };

    window.openFolderPath = async function (target) {
        const requested = String(target || '').trim();
        if (!requested) return;
        if (typeof setSaveStatus === 'function') setSaveStatus('Opening folder...');
        try {
            const data = await fetch('/api/workspace/open-folder', {
                method: 'POST',
                headers: { 'Content-Type': 'application/json' },
                body: JSON.stringify({ path: requested })
            }).then(response => response.json());
            if (!data.success) throw new Error(data.error || 'Folder open failed');
            const project = {
                ...(typeof localProjectMeta === 'function' ? localProjectMeta(data.name) : {}),
                files: data.files || [],
                expandedFolders: data.expandedFolders || [],
                sourcePath: data.path
            };
            if (typeof applyLocalProject === 'function') applyLocalProject(project, data.path);
            const firstFile = (data.files || []).find(node => node.type === 'file');
            if (firstFile && typeof openProjectFile === 'function') openProjectFile(firstFile.key);
            logToConsole(`[Explorer] Opened folder ${data.path} with ${(data.files || []).filter(node => node.type === 'file').length} file(s).`);
        } catch (error) {
            if (typeof setSaveStatus === 'function') setSaveStatus('Folder open failed');
            await ideAlert('Folder open failed', error.message, true);
        }
    };

    function getLumexRoutePath() {
        const params = new URLSearchParams(window.location.search);
        const routed = params.get('lumex') || params.get('project') || params.get('folder');
        if (routed) return routed;
        return window.location.hash.startsWith('#lumex=') ? decodeURIComponent(window.location.hash.slice(7)) : '';
    }

    window.runLumexCommand = async function (command) {
        const raw = String(command || '').trim();
        if (!raw) return false;
        if (/^lumex\s+welcome$/i.test(raw)) {
            await maybeShowWelcome(false);
            return true;
        }
        if (/^lumex\s+clear$/i.test(raw)) {
            clearConsole();
            return true;
        }
        if (/^lumex\s+run$/i.test(raw)) {
            await runCompilation({ mode: 'run', hotReload: true });
            return true;
        }
        if (/^lumex\s+build$/i.test(raw)) {
            await runCompilation({ mode: 'build', hotReload: false });
            return true;
        }
        if (/^lumex\s+fmt$/i.test(raw)) {
            await window.lumexFormatDocument?.();
            return true;
        }
        if (/^lumex:\/\/open\?path=/i.test(raw)) {
            await openFolderPath(decodeURIComponent(raw.slice(raw.indexOf('?path=') + 6)));
            return true;
        }
        const match = raw.match(/^lumex(?::\/\/|\:)?(?:\s+open)?\s*(.+)?$/i);
        if (match) {
            await openFolderPath((match[1] || '.').trim() || '.');
            return true;
        }
        return false;
    };

    window.ideWelcome = function (version) {
        return openIdeModal({
            title: 'Welcome to Lumex IDE Studio',
            eyebrow: `Version ${version}`,
            icon: 'fa-bolt',
            body: `<p>Your IDE is ready. This welcome screen appears on first launch and after each update.</p><div class="ide-welcome-grid"><button type="button" class="ide-welcome-card" data-modal-action="latest"><i class="fa-solid fa-history"></i><div><strong>Continue latest project</strong><span>Restore ${ideEscape(latestProjectName())} and where you left off.</span></div></button><button type="button" class="ide-welcome-card" data-modal-action="folder"><i class="fa-solid fa-folder-open"></i><div><strong>Open a folder</strong><span>Select a project directory and load it as a workspace.</span></div></button><button type="button" class="ide-welcome-card" data-modal-action="new"><i class="fa-solid fa-file-circle-plus"></i><div><strong>Create a new project</strong><span>Scaffold a fresh Lumex app with your chosen platforms.</span></div></button></div>`,
            actions: [{ id: 'close', label: 'Start IDE', variant: 'primary', icon: 'fa-arrow-right' }]
        });
    };

    async function maybeShowWelcome(skipModal) {
        const version = await fetchLumexVersion();
        if (skipModal) {
            markWelcomeSeen(version);
            return;
        }
        try {
            if (localStorage.getItem('lumex.welcome.version') === version) return;
        } catch (error) {}
        const result = await ideWelcome(version);
        markWelcomeSeen(version);
        if (result.action === 'folder') openLocalProject();
        else if (result.action === 'new') openProjectWizard();
        else if (typeof restoreWorkspace === 'function') {
            restoreWorkspace();
        }
    }

    window.toggleIdeMenu = function (name, event) {
        event?.stopPropagation();
        const menu = document.querySelector(`.vs-menu[data-ide-menu="${name}"]`);
        if (!menu) return;
        const wasOpen = menu.classList.contains('open');
        closeIdeMenus();
        if (!wasOpen) menu.classList.add('open');
    };

    function ensureBottomDock() {
        const dock = document.getElementById('dockBottom');
        if (dock && dock.classList.contains('collapsed') && typeof toggleDock === 'function') toggleDock('dockBottom');
    }

    function ensureLeftDock(tab) {
        const dock = document.getElementById('dockLeft');
        if (dock && dock.classList.contains('collapsed') && typeof toggleDock === 'function') toggleDock('dockLeft');
        if (typeof switchSidebarTab === 'function') switchSidebarTab(tab);
    }

    window.setTerminalView = function (view) {
        document.querySelectorAll('[data-terminal-tab]').forEach(button => button.classList.toggle('active', button.dataset.terminalTab === view));
        const main = document.getElementById('terminalMainView');
        const problems = document.getElementById('terminalProblemsView');
        const output = document.getElementById('terminalOutputView');
        if (main) main.style.display = view === 'terminal' ? 'flex' : 'none';
        if (problems) problems.style.display = view === 'problems' ? 'flex' : 'none';
        if (output) output.style.display = view === 'output' ? 'block' : 'none';
        const countText = document.getElementById('lumexProblemCount')?.textContent || '0';
        const count = (countText.match(/\d+/) || ['0'])[0];
        const badge = document.getElementById('terminalProblemCount');
        if (badge) badge.textContent = count;
    };

    window.terminalToolbarAction = function (action) {
        if (action === 'new') {
            clearConsole();
            logToConsole('[Terminal] New Lumex terminal session started.');
            setTerminalView('terminal');
        } else if (action === 'split') {
            logToConsole('[Terminal] Split terminal pane added.');
        } else if (action === 'kill') {
            logToConsole('[Terminal] Terminal session closed.');
            clearConsole();
        } else if (action === 'maximize') {
            const dock = document.getElementById('dockBottom');
            if (!dock) return;
            terminalMaximized = !terminalMaximized;
            dock.style.height = terminalMaximized ? '55vh' : '176px';
            logToConsole(`[Terminal] Panel ${terminalMaximized ? 'maximized' : 'restored'}.`);
        }
    };

    window.runTerminalCommand = async function () {
        const input = document.getElementById('terminalCommand');
        if (!input) return;
        const command = input.value.trim();
        if (!command) return;
        input.value = '';
        logToConsole(`<span class="text-indigo-300">lumex@ide:~$</span> ${ideEscape(command)}`);
        const normalized = command.toLowerCase();
        if (await runLumexCommand(command)) return;
        if (normalized === 'clear' || normalized === 'cls') clearConsole();
        else if (normalized === 'help') logToConsole('[Terminal] Commands: help, clear, run, build, tests, routes, lsp, symbols, health.');
        else if (normalized === 'run') await runCompilation({ mode: 'run', hotReload: true });
        else if (normalized === 'build') await runCompilation({ mode: 'build', hotReload: false });
        else if (normalized === 'tests' || normalized === 'test') runTests();
        else if (normalized === 'routes') showBackendRoutes();
        else if (normalized === 'lsp') {
            const diagnostics = typeof window.lumexAnalyzeSource === 'function' ? window.lumexAnalyzeSource(editor.value) : [];
            window.lumexRenderDiagnostics?.(diagnostics);
            setTerminalView('problems');
            logToConsole(`[LSP] ${diagnostics.length} diagnostic(s) reported.`);
        } else if (normalized === 'symbols' || normalized === 'reference') {
            openSdkReference();
            logToConsole('[Terminal] SDK reference catalogue opened.');
        } else if (normalized === 'health') {
            fetch('/api/health').then(response => response.json()).then(data => logToConsole(`[Health] ${ideEscape(JSON.stringify(data))}`)).catch(error => logToConsole(`[Health] Request failed: ${ideEscape(error.message)}`));
        } else logToConsole(`[Terminal] Unknown command: ${ideEscape(command)}. Type help for available commands.`);
    };

    function searchEscapeRegExp(value) {
        return String(value).replace(/[.*+?^${}()|[\]\\]/g, '\\$&');
    }

    function buildSearchRegExp(query, options) {
        let source = options.regex ? String(query) : searchEscapeRegExp(String(query));
        if (options.wholeWord) source = `\\b(?:${source})\\b`;
        try {
            return new RegExp(source, options.caseSensitive ? 'g' : 'gi');
        } catch (error) {
            return null;
        }
    }

    function searchOptions(kind) {
        const prefix = kind === 'project' ? 'projectSearch' : 'editorFind';
        return {
            caseSensitive: Boolean(document.getElementById(`${prefix}Case`)?.checked),
            wholeWord: Boolean(document.getElementById(`${prefix}Word`)?.checked),
            regex: Boolean(document.getElementById(`${prefix}Regex`)?.checked)
        };
    }

    function searchReplacement(value, options) {
        return options.regex ? String(value ?? '') : String(value ?? '').replace(/\$/g, '$$$$');
    }

    function collectSearchMatches(text, query, options) {
        const regex = buildSearchRegExp(query, options);
        if (!regex) return null;
        const source = String(text || '');
        const matches = [];
        let match;
        while ((match = regex.exec(source)) !== null) {
            const start = match.index;
            const length = Math.max(1, match[0].length);
            const before = source.slice(0, start);
            const line = before.split('\n').length;
            const lineStart = before.lastIndexOf('\n') + 1;
            const nextBreak = source.indexOf('\n', start + length);
            const fullLine = source.slice(lineStart, nextBreak === -1 ? source.length : nextBreak);
            matches.push({ start, length, line, column: start - lineStart + 1, text: fullLine });
            if (match[0].length === 0) regex.lastIndex++;
            if (matches.length >= 5000) break;
        }
        return matches;
    }

    let editorFindMatches = [];
    let editorFindIndex = -1;

    function currentEditorElement() {
        return document.getElementById('codeEditor');
    }

    function updateEditorFindCount(invalid) {
        const count = document.getElementById('editorFindCount');
        if (!count) return;
        if (invalid) count.textContent = 'Invalid regex';
        else if (!editorFindMatches.length) count.textContent = 'No results';
        else count.textContent = `${editorFindIndex + 1} of ${editorFindMatches.length}`;
    }

    function highlightEditorMatch(focusEditor) {
        const match = editorFindMatches[editorFindIndex];
        if (!match || typeof window.lumexSelectRange !== 'function') return;
        window.lumexSelectRange(match.start, match.length, match.line, focusEditor);
    }

    window.findInEditor = function (reset) {
        const input = document.getElementById('editorFindInput');
        if (!input) return;
        const query = input.value;
        if (!query) {
            editorFindMatches = [];
            editorFindIndex = -1;
            updateEditorFindCount(false);
            return;
        }
        const matches = collectSearchMatches(currentEditorElement()?.value || '', query, searchOptions('editor'));
        if (matches === null) {
            editorFindMatches = [];
            editorFindIndex = -1;
            updateEditorFindCount(true);
            return;
        }
        const previousStart = editorFindMatches[editorFindIndex]?.start;
        editorFindMatches = matches;
        if (reset) editorFindIndex = matches.length ? 0 : -1;
        else if (previousStart !== undefined) {
            const nearest = matches.findIndex(item => item.start >= previousStart);
            editorFindIndex = nearest === -1 ? (matches.length ? 0 : -1) : nearest;
        } else editorFindIndex = matches.length ? 0 : -1;
        updateEditorFindCount(false);
        highlightEditorMatch(false);
    };

    window.findEditorNext = function () {
        if (!editorFindMatches.length) return window.findInEditor(true);
        editorFindIndex = (editorFindIndex + 1 + editorFindMatches.length) % editorFindMatches.length;
        updateEditorFindCount(false);
        highlightEditorMatch(true);
    };

    window.findEditorPrevious = function () {
        if (!editorFindMatches.length) return window.findInEditor(true);
        editorFindIndex = (editorFindIndex - 1 + editorFindMatches.length) % editorFindMatches.length;
        updateEditorFindCount(false);
        highlightEditorMatch(true);
    };

    window.editorFindInputKey = function (event) {
        if (event.key === 'Enter') {
            event.preventDefault();
            if (event.shiftKey) window.findEditorPrevious();
            else window.findEditorNext();
        } else if (event.key === 'Escape') {
            event.preventDefault();
            window.closeFindWidget();
        }
    };

    window.editorReplaceInputKey = function (event) {
        if (event.key === 'Enter') {
            event.preventDefault();
            window.replaceEditorMatch();
        } else if (event.key === 'Escape') {
            event.preventDefault();
            window.closeFindWidget();
        }
    };

    window.toggleEditorReplace = function () {
        const row = document.getElementById('editorReplaceRow');
        if (!row) return;
        row.classList.toggle('hidden');
        if (!row.classList.contains('hidden')) document.getElementById('editorReplaceInput')?.focus();
    };

    window.openFindWidget = function (showReplace) {
        const widget = document.getElementById('editorFindWidget');
        const input = document.getElementById('editorFindInput');
        if (!widget || !input) return;
        widget.classList.remove('hidden');
        if (showReplace) {
            document.getElementById('editorReplaceRow')?.classList.remove('hidden');
            setTimeout(() => document.getElementById('editorReplaceInput')?.focus(), 0);
        } else setTimeout(() => { input.focus(); input.select(); }, 0);
        window.findInEditor(true);
    };

    window.closeFindWidget = function () {
        document.getElementById('editorFindWidget')?.classList.add('hidden');
    };

    window.replaceEditorMatch = function () {
        const match = editorFindMatches[editorFindIndex];
        const editor = currentEditorElement();
        if (!match || !editor) return;
        const options = searchOptions('editor');
        const replacement = searchReplacement(document.getElementById('editorReplaceInput')?.value, options);
        editor.value = editor.value.slice(0, match.start) + replacement + editor.value.slice(match.start + match.length);
        if (typeof setSaveStatus === 'function') setSaveStatus('Unsaved');
        window.findInEditor(true);
    };

    window.replaceEditorAll = function () {
        const input = document.getElementById('editorFindInput');
        const editor = currentEditorElement();
        if (!input || !editor || !input.value) return;
        const options = searchOptions('editor');
        const regex = buildSearchRegExp(input.value, options);
        if (!regex) return window.findInEditor(true);
        const replacement = searchReplacement(document.getElementById('editorReplaceInput')?.value, options);
        const next = editor.value.replace(regex, replacement);
        if (next !== editor.value) {
            editor.value = next;
            if (typeof setSaveStatus === 'function') setSaveStatus('Unsaved');
            logToConsole(`[Find/Replace] Replaced ${editorFindMatches.length} match(es) in current file.`);
        }
        window.findInEditor(true);
    };

    let projectSearchFlat = [];

    window.toggleProjectReplace = function (show) {
        const tools = document.getElementById('projectReplaceTools');
        const toggle = document.getElementById('projectSearchReplaceToggle');
        const visible = typeof show === 'boolean' ? show : tools?.classList.contains('hidden');
        tools?.classList.toggle('hidden', !visible);
        if (toggle) toggle.checked = visible;
        if (visible) setTimeout(() => document.getElementById('projectReplaceInput')?.focus(), 0);
    };

    window.renderProjectSearch = function () {
        const resultsEl = document.getElementById('projectSearchResults');
        const summary = document.getElementById('projectSearchSummary');
        const query = document.getElementById('projectSearchInput')?.value || '';
        if (!resultsEl || !summary) return;
        if (!query) {
            projectSearchFlat = [];
            summary.textContent = 'No search';
            resultsEl.innerHTML = '<div class="ide-search-empty">Search across all project files.</div>';
            return;
        }
        const files = new Map();
        projectSearchFlat.forEach(match => {
            const key = match.node.key;
            if (!files.has(key)) files.set(key, { node: match.node, matches: [] });
            files.get(key).matches.push(match);
        });
        summary.textContent = projectSearchFlat.length
            ? `${projectSearchFlat.length} result${projectSearchFlat.length === 1 ? '' : 's'} in ${files.size} file${files.size === 1 ? '' : 's'}`
            : 'No results';
        if (!files.size) {
            resultsEl.innerHTML = '<div class="ide-search-empty">No matching text found in project files.</div>';
            return;
        }
        resultsEl.innerHTML = [...files.values()].map(group => `<div><button type="button" class="ide-search-file" onclick="openProjectFile(${ideEscape(JSON.stringify(group.node.key))})"><i class="fa-solid fa-file-code text-indigo-400"></i><span class="truncate">${ideEscape(group.node.path)}</span><span class="ml-auto tree-count">${group.matches.length}</span></button>${group.matches.map(match => `<div class="ide-search-result"><button type="button" onclick="jumpToProjectMatch(${ideEscape(JSON.stringify(match.node.key))},${match.line},${match.start},${match.length})" title="${ideEscape(match.text.trim())}"><span class="ide-search-line">${match.line}:${match.column}</span>${ideEscape(match.text.trim())}</button><button type="button" onclick="replaceProjectMatchAt(${ideEscape(JSON.stringify(match.node.key))},${match.start},${match.length})" title="Replace this match">Replace</button></div>`).join('')}</div>`).join('');
    };

    window.runProjectSearch = function () {
        const query = document.getElementById('projectSearchInput')?.value || '';
        if (!query || typeof ensureProjectNodes !== 'function' || !currentProject) {
            projectSearchFlat = [];
            window.renderProjectSearch();
            return;
        }
        const nodes = ensureProjectNodes(currentProject).filter(node => node.type === 'file');
        const options = searchOptions('project');
        projectSearchFlat = [];
        nodes.forEach(node => {
            const matches = collectSearchMatches(node.code || '', query, options);
            if (!matches) return;
            matches.forEach(match => projectSearchFlat.push({ ...match, node }));
        });
        window.renderProjectSearch();
    };

    window.projectSearchKey = function (event) {
        if (event.key === 'Enter') {
            event.preventDefault();
            if (projectSearchFlat.length) window.jumpToProjectMatch(projectSearchFlat[0].node.key, projectSearchFlat[0].line, projectSearchFlat[0].start, projectSearchFlat[0].length);
        } else if (event.key === 'Escape') {
            event.preventDefault();
            document.getElementById('projectSearchInput').value = '';
            window.runProjectSearch();
        }
    };

    window.projectReplaceKey = function (event) {
        if (event.key === 'Enter') {
            event.preventDefault();
            window.replaceProjectMatches(false);
        } else if (event.key === 'Escape') {
            event.preventDefault();
            window.toggleProjectReplace(false);
        }
    };

    window.jumpToProjectMatch = function (key, line, start, length) {
        if (typeof openProjectFile !== 'function') return;
        openProjectFile(key);
        setTimeout(() => window.lumexSelectRange?.(start, length, line, true), 0);
    };

    window.focusProjectSearch = function (showReplace) {
        if (typeof ensureLeftDock === 'function') ensureLeftDock('search');
        if (showReplace) window.toggleProjectReplace(true);
        setTimeout(() => document.getElementById('projectSearchInput')?.focus(), 0);
    };

    function persistProjectSearchChanges(count) {
        if (typeof persistWorkspace === 'function') persistWorkspace();
        if (typeof renderProjectFiles === 'function' && currentProject) renderProjectFiles(currentProject);
        if (activeFileKey && typeof openProjectFile === 'function') openProjectFile(activeFileKey);
        if (typeof setSaveStatus === 'function') setSaveStatus('Unsaved');
        window.runProjectSearch();
        logToConsole(`[Search/Replace] Replaced ${count} match(es) in project files.`);
    }

    window.replaceProjectMatchAt = function (key, start, length) {
        const result = projectSearchFlat.find(item => item.node.key === key && item.start === start && item.length === length);
        if (!result) return;
        const options = searchOptions('project');
        const replacement = searchReplacement(document.getElementById('projectReplaceInput')?.value, options);
        result.node.code = String(result.node.code || '').slice(0, start) + replacement + String(result.node.code || '').slice(start + length);
        persistProjectSearchChanges(1);
    };

    window.replaceProjectMatches = function (all) {
        if (!projectSearchFlat.length) return window.runProjectSearch();
        const options = searchOptions('project');
        const replacement = searchReplacement(document.getElementById('projectReplaceInput')?.value, options);
        if (all) {
            const byNode = new Map();
            projectSearchFlat.forEach(match => {
                if (!byNode.has(match.node.key)) byNode.set(match.node.key, { node: match.node, count: 0 });
                byNode.get(match.node.key).count++;
            });
            let replaced = 0;
            byNode.forEach(group => {
                const regex = buildSearchRegExp(document.getElementById('projectSearchInput')?.value || '', options);
                if (!regex) return;
                group.node.code = String(group.node.code || '').replace(regex, replacement);
                replaced += group.count;
            });
            if (replaced) persistProjectSearchChanges(replaced);
            return;
        }
        const first = projectSearchFlat[0];
        first.node.code = String(first.node.code || '').slice(0, first.start) + replacement + String(first.node.code || '').slice(first.start + first.length);
        persistProjectSearchChanges(1);
    };

    window.ideMenuAction = async function (action) {
        closeIdeMenus();
        if (action === 'newFile') newIdeFile();
        else if (action === 'openFile') openLocalProject();
        else if (action === 'save' || action === 'saveAll') saveIdeEditor();
        else if (action === 'closeEditor') closeActiveEditorTab();
        else if (action === 'closeProject') await closeCurrentProject();
        else if (action === 'find') window.openFindWidget(false);
        else if (action === 'replace') window.openFindWidget(true);
        else if (action === 'findInFiles' || action === 'showSearch') window.focusProjectSearch(false);
        else if (action === 'replaceInFiles') window.focusProjectSearch(true);
        else if (['undo', 'redo', 'cut', 'copy', 'paste', 'selectAll', 'indent', 'outdent', 'formatDocument', 'formatSelection', 'formatIndent', 'trimTrailingWhitespace', 'lineSpacingDecrease', 'lineSpacingIncrease'].includes(action)) editorContextAction(action);
        else if (action === 'toggleExplorer') ensureLeftDock('files');
        else if (action === 'showSdkReference') openSdkReference();
        else if (action === 'showProblems') {
            ensureBottomDock();
            setTerminalView('problems');
        } else if (action === 'toggleTerminal') {
            toggleDock('dockBottom');
        } else if (action === 'hotReload') {
            if (window.lumexDesktop?.toggleHotReload) {
                window.lumexDesktop.toggleHotReload().then(syncIdeRuntimeToggles).catch(() => {});
            } else {
                logToConsole('[IDE] Hot reload is available in Electron only.');
            }
        } else if (action === 'devTools') {
            if (window.lumexDesktop?.toggleDevTools) window.lumexDesktop.toggleDevTools().catch(() => {});
            else logToConsole('[IDE] Developer tools are available in Electron only.');
        } else if (action === 'toggleEmulator') toggleEmulator();
        else if (action === 'goFile') ensureLeftDock('files');
        else if (action === 'goSymbol' || action === 'showSdkSymbolReference') openSdkReference();
                        else if (action === 'goLine') {
            const value = await idePrompt('Go to line', 'Enter a line number in the current editor.', '1', '1');
            const line = Number(value);
            if (Number.isFinite(line) && line > 0) window.lumexJumpToLine?.(line, 0);
        }
 else if (action === 'build') runCompilation();
        else if (action === 'tests') runTests();
        else if (action === 'lsp') {
            const diagnostics = typeof window.lumexAnalyzeSource === 'function' ? window.lumexAnalyzeSource(editor.value) : [];
            window.lumexRenderDiagnostics?.(diagnostics);
            setTerminalView('problems');
        } else if (action === 'newTerminal') {
            ensureBottomDock();
            terminalToolbarAction('new');
        } else if (action === 'splitTerminal') {
            ensureBottomDock();
            terminalToolbarAction('split');
        } else if (action === 'clearTerminal') clearConsole();
        else if (action === 'routes') showBackendRoutes();
        else if (action === 'health') {
            fetch('/api/health').then(response => response.json()).then(data => logToConsole(`[Health] ${ideEscape(JSON.stringify(data))}`)).catch(error => logToConsole(`[Health] Request failed: ${ideEscape(error.message)}`));
        }
        else if (action === 'tutorials') ensureLeftDock('tutorials');
        else if (action === 'about') logToConsole('[Lumex IDE Studio] VS Code-style shell with Lumex LSP, emulator, playground and Rust SDK AOT tooling.');
    };

    function initIdeShell() {
        switchSidebarTab('files');
        renderIdeTabs();
        setTerminalView('terminal');
        syncIdeRuntimeToggles();
        ensureIdeTab(fileNameEl?.textContent.trim() || 'src/main.lumex', editor?.value || '');

        if (editor) {
            editor.addEventListener('input', () => {
                if (syncingTab) return;
                const tab = ideActiveTab();
                if (tab && tab.code !== editor.value) {
                    tab.code = editor.value;
                    tab.dirty = true;
                    renderIdeTabs();
                }
            });
            new MutationObserver(() => {
                if (syncingTab) return;
                const tab = ideActiveTab();
                if (tab && tab.code !== editor.value) {
                    tab.code = editor.value;
                    tab.dirty = true;
                    renderIdeTabs();
                }
            }).observe(editor, { childList: true, characterData: true, subtree: true });
        }

        if (fileNameEl) {
            new MutationObserver(() => {
                if (syncingTab) return;
                const path = fileNameEl.textContent.trim();
                if (path) ensureIdeTab(path, editor ? editor.value : '');
            }).observe(fileNameEl, { childList: true, characterData: true, subtree: true });
        }

        const problemCount = document.getElementById('lumexProblemCount');
        if (problemCount) {
            new MutationObserver(() => {
                const count = (problemCount.textContent.match(/\d+/) || ['0'])[0];
                const badge = document.getElementById('terminalProblemCount');
                if (badge) badge.textContent = count;
            }).observe(problemCount, { childList: true, characterData: true, subtree: true });
        }

        document.addEventListener('mousedown', event => {
            if (!event.target.closest?.('.vs-menu')) closeIdeMenus();
        });
        document.addEventListener('keydown', event => {
            if (event.key === 'Escape') closeIdeMenus();
        });

        window.lumexDesktop?.onShowDialog?.(payload => ideAlert(payload.title, payload.message, true));
        window.lumexDesktop?.onOpenPath?.(target => runLumexCommand(String(target).startsWith('lumex') ? target : `lumex ${target}`));

        const routePath = getLumexRoutePath();
        maybeShowWelcome(Boolean(routePath));
        if (routePath) runLumexCommand(`lumex ${routePath}`);
    }

    if (document.readyState === 'loading') document.addEventListener('DOMContentLoaded', initIdeShell);
    else initIdeShell();
})();
