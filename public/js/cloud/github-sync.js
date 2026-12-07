function renderCloudIconState(state = LUMEX_RUN_TARGET_STATE.githubAuthState) {
    const button = document.querySelector('[data-run-target="cloud"]');
    if (!button) return;
    const authenticated = Boolean(state?.authenticated);
    const icon = document.getElementById('runCloudIcon');
    if (icon) {
        icon.classList.toggle('text-emerald-300', authenticated);
        icon.classList.toggle('text-slate-500', !authenticated);
    }
    const dot = document.getElementById('runCloudAuthDot');
    if (dot) {
        dot.classList.toggle('bg-emerald-400', authenticated);
        dot.classList.toggle('bg-slate-500', !authenticated);
        dot.classList.toggle('shadow-[0_0_6px_rgba(52,211,153,0.9)]', authenticated);
        dot.title = authenticated ? 'GitHub connected' : 'GitHub not connected';
    }
    button.title = authenticated
        ? `Run on cloud GitHub Actions · connected${state?.masked ? ` (${state.masked})` : ''}`
        : 'Run on cloud GitHub Actions · sign in required';
    button.setAttribute('data-cloud-auth', authenticated ? 'connected' : 'disconnected');
}

function renderCloudAuthState(state) {
    const authenticated = Boolean(state?.authenticated);
    document.getElementById('cloudAuthLoggedOutView')?.classList.toggle('hidden', authenticated);
    document.getElementById('cloudAuthLoggedInView')?.classList.toggle('hidden', !authenticated);
    const badge = document.getElementById('cloudAuthBadge');
    if (badge) {
        badge.textContent = authenticated ? 'Connected' : 'Not connected';
        badge.className = `text-[9px] rounded-full px-2 py-0.5 ${authenticated ? 'bg-emerald-950 text-emerald-300' : 'bg-slate-800 text-slate-400'}`;
    }
    const token = document.getElementById('cloudAuthToken');
    if (token) {
        token.textContent = authenticated
            ? `${state.source === 'environment' ? 'Host environment token' : 'Secure session'} ${state.masked || ''}${state.persisted ? ' · saved on this device' : ''}`
            : 'No GitHub authorization is stored yet.';
    }
    if (!authenticated) {
        modalText('cloudLoggedInEmail', 'GitHub account');
        modalText('cloudLoggedInRepo', '--');
    }
    modalText('cloudModalStatus', authenticated
        ? 'Connected. Lumex will now check the project repository.'
        : 'Enter your GitHub email and continue. Password and 2FA are handled by GitHub.');
    if (authenticated) void cloudLoadGitHubUser();
}

async function cloudLoadGitHubUser() {
    try {
        const result = await androidAvdApi('/api/github/user/email');
        if (!result.success) throw new Error(result.error || 'GitHub account could not be loaded.');
        const email = String(result.email || '').trim();
        const login = String(result.login || '').trim();
        modalText('cloudLoggedInEmail', email && login && email !== login ? `${email} (${login})` : (email || login || 'GitHub account'));
    } catch (error) {
        const masked = LUMEX_RUN_TARGET_STATE.githubAuthState?.masked || '';
        modalText('cloudLoggedInEmail', masked ? `Connected ${masked}` : 'GitHub account');
    }
}

async function fetchCloudAuthState() {
    const state = await androidAvdApi('/api/auth/github/state');
    LUMEX_RUN_TARGET_STATE.githubAuthState = state;
    LUMEX_RUN_TARGET_STATE.githubAuth = state.authenticated ? (state.source === 'environment' ? 'env' : 'oauth') : '';
    renderCloudIconState(state);
    return state;
}

function getCurrentProjectName() {
    if (typeof currentProject !== 'undefined' && currentProject?.name) return String(currentProject.name);
    if (typeof latestProjectName === 'function') return latestProjectName();
    return 'current workspace';
}

function workspaceRootProjectName() {
    const project = typeof currentProject !== 'undefined' ? currentProject : null;
    const raw = String(project?.sourcePath || project?.cloudPath || project?.folderPath || project?.rootPath || project?.workspacePath || '').trim();
    if (!raw) return '';
    const normalized = raw.replace(/\\/g, '/').replace(/\/+$/, '');
    return normalized.split('/').filter(Boolean).pop() || '';
}

function githubRepoNameForProject() {
    return String(workspaceRootProjectName() || getCurrentProjectName())
        .trim()
        .replace(/[^a-zA-Z0-9_.-]+/g, '-')
        .replace(/-+/g, '-')
        .replace(/^-+|-+$/g, '')
        .slice(0, 100) || 'lumex-project';
}

function savedGithubRepoFullName() {
    const project = typeof currentProject !== 'undefined' ? currentProject : null;
    if (!project) return '';
    if (project.githubRepoFullName) return String(project.githubRepoFullName);
    const url = String(project.githubRepoUrl || '').trim();
    if (!url) return '';
    return url.replace(/^https?:\/\/(www\.)?github\.com\//i, '').replace(/\.git$/i, '').replace(/\/$/, '').split('/').slice(0, 2).join('/');
}

function savedGithubRepoUserSelected() {
    const project = typeof currentProject !== 'undefined' ? currentProject : null;
    return Boolean(project?.githubRepoUserSelected);
}

function githubSyncableTextPath(filePath) {
    const path = String(filePath || '').replace(/\\/g, '/').replace(/^\/+/, '');
    if (!path || /(^|\/)(\.git|node_modules|target|dist|build|__pycache__|\.venv)\//i.test(path)) return false;
    if (/(^|\/)\.env(\..*)?$/i.test(path) || /(^|\/)(\.npmrc|\.pypirc|\.netrc|\.git-credentials|id_rsa|id_ed25519)$/i.test(path)) return false;
    if (/\.(pem|key|p12|pfx)$/i.test(path) || /(^|\/)\.ssh\//i.test(path)) return false;
    return /\.(lumex|rs|txt|md|json|toml|js|jsx|ts|tsx|css|scss|html|htm|xml|sql|py|go|java|kt|kts|swift|c|h|cc|cpp|hpp|cs|rb|php|sh|bash|ps1|yml|yaml|lock|csv|svg|gitignore)$/i.test(path)
        || /(^|\/)(LICENSE|Makefile|Dockerfile)$/i.test(path);
}

function githubWorkspaceFiles() {
    const project = typeof currentProject !== 'undefined' ? currentProject : null;
    const nodes = Array.isArray(project?.files) ? project.files : [];
    const files = [];
    for (const node of nodes) {
        if (node?.type !== 'file') continue;
        const filePath = String(node.path || '').trim();
        if (!githubSyncableTextPath(filePath)) continue;
        const content = String(node.code ?? node.content ?? '');
        if (new TextEncoder().encode(content).length > 2 * 1024 * 1024) continue;
        files.push({ path: filePath.replace(/\\/g, '/').replace(/^\/+/, ''), content });
    }
    return files.slice(0, 500);
}

function githubProjectConnection() {
    return {
        owner: document.getElementById('cloudModalOwner')?.value.trim() || LUMEX_RUN_TARGET_STATE.cloud.owner || '',
        repo: document.getElementById('cloudModalRepo')?.value.trim() || LUMEX_RUN_TARGET_STATE.cloud.repo || '',
        branch: document.getElementById('cloudModalRef')?.value.trim() || LUMEX_RUN_TARGET_STATE.cloud.git_ref || 'main'
    };
}

async function cloudSyncProject(action, options = {}) {
    const showProgress = !options.quiet || Boolean(options.minimal);
    if (showProgress) openCloudSyncProgress(`${action === 'push' ? 'Pushing' : 'Committing'} project files`, Boolean(options.minimal));
    try {
        const connection = githubProjectConnection();
        if (!connection.owner || !connection.repo) throw new Error('Select a GitHub repository before syncing project files.');
        cloudSyncLog(`Repository: ${connection.owner}/${connection.repo}@${connection.branch}`, 'info');
        cloudSyncProgress(18, 'Workspace files collected');
        const files = githubWorkspaceFiles();
        if (!files.length) throw new Error('The current workspace has no safe project files to sync.');
        cloudSyncLog(`${files.length} safe text file(s) found.`, 'info');
        const message = options.message || document.getElementById('cloudCommitMessage')?.value.trim()
            || `Update ${workspaceRootProjectName() || getCurrentProjectName()} project files`;
        const log = typeof options.log === 'function' ? options.log : null;
        const startText = `${action === 'push' ? 'Pushing' : 'Committing'} ${files.length} workspace file(s) to ${connection.owner}/${connection.repo}...`;
        cloudSyncLog(startText, 'info');
        cloudSyncProgress(42, 'Uploading files to GitHub');
        if (log) log(startText, 'info');
        const result = await androidAvdApi(`/api/github/project/${action}`, 'POST', { ...connection, message, files });
        if (!result.success) throw new Error(result.error || `GitHub ${action} failed.`);
        cloudSyncProgress(88, 'Commit created');
        const shortSha = String(result.commit?.sha || '').slice(0, 7) || 'unknown';
        cloudSyncLog(`Commit ${shortSha} created on ${connection.branch}.`, 'success');
        const text = `${action === 'push' ? 'Pushed' : 'Committed'} ${result.files_written} file(s) to ${connection.owner}/${connection.repo}@${connection.branch} (${shortSha}).`;
        modalText('cloudRepoStatus', text);
        cloudSyncLog(text, 'success');
        if (log) log(text, 'success');
        closeCloudSyncProgress(text, true);
        if (!options.quiet) showEmulatorStatus('GitHub project', text, 'success');
        return { success: true, ...result, text };
    } catch (error) {
        if (showProgress) {
            cloudSyncLog(error.message, 'error');
            closeCloudSyncProgress(error.message, false);
        }
        throw error;
    }
}

async function cloudCommitProject(options = {}) {
    try {
        return await cloudSyncProject('commit', options);
    } catch (error) {
        if (!options.quiet) modalText('cloudRepoStatus', error.message);
        if (typeof options.log === 'function') options.log(error.message, 'error');
        if (!options.quiet) showEmulatorStatus('GitHub commit', error.message, 'error');
        return { success: false, error: error.message };
    }
}

async function cloudPushProject(options = {}) {
    try {
        return await cloudSyncProject('push', options);
    } catch (error) {
        if (!options.quiet) modalText('cloudRepoStatus', error.message);
        if (typeof options.log === 'function') options.log(error.message, 'error');
        if (!options.quiet) showEmulatorStatus('GitHub push', error.message, 'error');
        return { success: false, error: error.message };
    }
}

function applyGithubPulledFiles(files) {
    const project = typeof currentProject !== 'undefined' ? currentProject : null;
    if (!project) return 0;
    const pulled = Array.isArray(files) ? files : [];
    const pulledPaths = new Set(pulled.map(file => String(file.path || '')));
    const folders = (Array.isArray(project.files) ? project.files : []).filter(node => node?.type === 'folder');
    const preserved = (Array.isArray(project.files) ? project.files : []).filter(node => node?.type === 'file' && !pulledPaths.has(String(node.path || '')) && !githubSyncableTextPath(String(node.path || '')));
    const nodes = pulled.map(file => {
        const filePath = String(file.path || '');
        return {
            key: `file:${filePath}`,
            type: 'file',
            path: filePath,
            label: filePath,
            name: filePath.split('/').pop() || filePath,
            icon: 'fa-file-code',
            accent: 'text-indigo-400',
            code: String(file.content || ''),
            status: 'synced',
            createdAt: new Date().toISOString()
        };
    });
    project.files = [...folders, ...preserved, ...nodes];
    project.expandedFolders = Array.isArray(project.expandedFolders) ? project.expandedFolders : [];
    pulled.forEach(file => {
        String(file.path || '').split('/').slice(0, -1).forEach((_, index, parts) => {
            const folder = parts.slice(0, index + 1).join('/');
            if (folder && !project.expandedFolders.includes(folder)) project.expandedFolders.push(folder);
        });
    });
    if (typeof sortProjectNodes === 'function') sortProjectNodes(project.files);
    if (typeof renderProjectFiles === 'function') renderProjectFiles(project);
    if (typeof persistWorkspace === 'function') persistWorkspace();
    return nodes.length;
}

async function cloudPullProject(options = {}) {
    const showProgress = !options.quiet || Boolean(options.minimal);
    if (showProgress) openCloudSyncProgress('Pulling project files', Boolean(options.minimal));
    try {
        const connection = githubProjectConnection();
        if (!connection.owner || !connection.repo) throw new Error('Select a GitHub repository before pulling project files.');
        cloudSyncLog(`Repository: ${connection.owner}/${connection.repo}@${connection.branch}`, 'info');
        cloudSyncProgress(22, 'Reading GitHub tree');
        const result = await androidAvdApi('/api/github/project/pull', 'POST', connection);
        if (!result.success) throw new Error(result.error || 'GitHub pull failed.');
        cloudSyncProgress(72, `${(result.files || []).length} file(s) downloaded`);
        cloudSyncLog(`Downloaded ${(result.files || []).length} safe text file(s).`, 'info');
        const count = applyGithubPulledFiles(result.files || []);
        cloudSyncProgress(92, 'Workspace updated');
        const text = `Pulled ${count} file(s) from ${connection.owner}/${connection.repo}@${connection.branch}.`;
        modalText('cloudRepoStatus', text);
        cloudSyncLog(text, 'success');
        if (typeof options.log === 'function') options.log(text, 'success');
        closeCloudSyncProgress(text, true);
        if (!options.quiet) showEmulatorStatus('GitHub project', text, 'success');
        return { success: true, ...result, text };
    } catch (error) {
        if (showProgress) {
            cloudSyncLog(error.message, 'error');
            closeCloudSyncProgress(error.message, false);
        }
        if (!options.quiet) modalText('cloudRepoStatus', error.message);
        if (typeof options.log === 'function') options.log(error.message, 'error');
        if (!options.quiet) showEmulatorStatus('GitHub pull', error.message, 'error');
        return { success: false, error: error.message };
    }
}

function cloudRepoBadge(text, ok) {
    const badge = document.getElementById('cloudRepoBadge');
    if (!badge) return;
    badge.textContent = text;
    badge.className = `text-[9px] rounded-full px-2 py-0.5 ${ok ? 'bg-emerald-950 text-emerald-300' : 'bg-slate-800 text-slate-400'}`;
}

function toggleCloudCreateRepoPanel(show) {
    const panel = document.getElementById('cloudCreateRepoPanel');
    if (!panel) return;
    panel.classList.toggle('hidden', !show);
    if (!show) return;
    const input = document.getElementById('cloudNewRepoName');
    if (input && !input.value.trim()) input.value = githubRepoNameForProject();
    input?.focus();
    modalText('cloudRepoStatus', 'Enter a new repository name, then select Create repository now.');
}

function ensureCloudSyncMiniPanel() {
    let panel = document.getElementById('cloudSyncMini');
    if (!panel) {
        panel = document.createElement('div');
        panel.id = 'cloudSyncMini';
        panel.className = 'fixed bottom-4 right-4 w-[360px] max-w-[92vw] rounded-xl border border-indigo-700 bg-slate-950/95 p-3 shadow-2xl';
        panel.style.zIndex = '999999';
        panel.innerHTML = `<div class="flex items-center justify-between gap-2"><strong class="text-[11px] text-slate-200">GitHub sync</strong><span data-sync-role="badge" class="text-[9px] rounded-full px-2 py-0.5 bg-indigo-950 text-indigo-300">Idle</span></div><div class="mt-2 h-1.5 overflow-hidden rounded-full bg-slate-800"><div data-sync-role="bar" class="h-full w-0 rounded-full bg-gradient-to-r from-indigo-500 to-emerald-400 transition-all duration-300"></div></div><div data-sync-role="status" class="mt-2 text-[10px] text-slate-300"></div><div data-sync-role="log" class="mt-2 h-28 overflow-y-auto rounded border border-slate-800 bg-black/40 p-2 font-mono text-[10px] leading-relaxed text-slate-300"></div>`;
        document.body.appendChild(panel);
    }
    return panel;
}

function cloudSyncPanel() {
    return document.getElementById(LUMEX_GIT_SYNC_STATE.minimal ? 'cloudSyncMini' : 'cloudSyncProgress');
}

function openCloudSyncProgress(title, minimal = false) {
    LUMEX_GIT_SYNC_STATE.active = true;
    LUMEX_GIT_SYNC_STATE.minimal = minimal;
    const panel = minimal ? ensureCloudSyncMiniPanel() : document.getElementById('cloudSyncProgress');
    if (!panel) return;
    panel.classList.remove('hidden');
    const badge = panel.querySelector('[data-sync-role="badge"]');
    if (badge) {
        badge.textContent = 'Working';
        badge.className = 'text-[9px] rounded-full px-2 py-0.5 bg-indigo-950 text-indigo-300';
    }
    const status = panel.querySelector('[data-sync-role="status"]');
    if (status) status.textContent = title;
    const log = panel.querySelector('[data-sync-role="log"]');
    if (log) log.innerHTML = '';
    cloudSyncProgress(6, 'Starting');
}

function cloudSyncProgress(percent, label) {
    const panel = cloudSyncPanel();
    if (!panel) return;
    const bar = panel.querySelector('[data-sync-role="bar"]');
    if (bar) bar.style.width = `${Math.max(0, Math.min(100, Number(percent) || 0))}%`;
    const status = panel.querySelector('[data-sync-role="status"]');
    if (status && label) status.textContent = label;
}

function cloudSyncLog(message, level = 'info') {
    const panel = cloudSyncPanel();
    if (panel) {
        const log = panel.querySelector('[data-sync-role="log"]');
        if (log) {
            const line = document.createElement('div');
            line.className = level === 'error' ? 'text-rose-300' : level === 'success' ? 'text-emerald-300' : 'text-slate-300';
            line.textContent = `[${new Date().toLocaleTimeString()}] ${message}`;
            log.appendChild(line);
            log.scrollTop = log.scrollHeight;
        }
    }
    if (!LUMEX_GIT_SYNC_STATE.minimal) logToConsole(`[GitHub sync] ${message}`);
}

function closeCloudSyncProgress(text, ok = true) {
    const panel = cloudSyncPanel();
    LUMEX_GIT_SYNC_STATE.active = false;
    if (!panel) return;
    cloudSyncProgress(100, text);
    const badge = panel.querySelector('[data-sync-role="badge"]');
    if (badge) {
        badge.textContent = ok ? 'Done' : 'Failed';
        badge.className = `text-[9px] rounded-full px-2 py-0.5 ${ok ? 'bg-emerald-950 text-emerald-300' : 'bg-rose-950 text-rose-300'}`;
    }
    if (LUMEX_GIT_SYNC_STATE.minimal) setTimeout(() => panel.classList.add('hidden'), 3000);
}

async function handleCloudRunTargetClick() {
    try {
        const state = await fetchCloudAuthState();
        if (state.authenticated) {
            setRunTargetMode('cloud');
            showEmulatorStatus('Cloud target', `Connected via ${state.source} (${state.masked || 'token'}).`, 'success');
        }
    } catch (error) {
        LUMEX_RUN_TARGET_STATE.githubAuthState = { authenticated: false, oauth_client_id: '', error: error.message };
        renderCloudIconState(LUMEX_RUN_TARGET_STATE.githubAuthState);
    }
    openRunTargetModal('cloud');
}

function stopGithubSessionPolling() {
    if (LUMEX_RUN_TARGET_STATE.githubPollTimer) clearTimeout(LUMEX_RUN_TARGET_STATE.githubPollTimer);
    LUMEX_RUN_TARGET_STATE.githubPollTimer = null;
}

function renderGithubDeviceCode(device) {
    const element = document.getElementById('cloudDeviceCode');
    if (!element) return;
    const code = String(device?.user_code || '').trim();
    const url = String(device?.verification_url || device?.verification_uri || 'https://github.com/login/device');
    const uri = String(device?.verification_uri || 'github.com/login/device');
    if (!code) {
        element.innerHTML = '<div class="text-rose-300">GitHub did not return a device code. Select Continue to GitHub to try again.</div>';
        return;
    }
    LUMEX_RUN_TARGET_STATE.githubDeviceUserCode = code;
    element.innerHTML = `<div class="mb-1 text-slate-400">Open <a class="text-indigo-300 underline" href="${escapeAttr(url)}" target="_blank" rel="noopener">${escapeHtml(uri)}</a> and enter this one-time code:</div><div class="font-mono text-[16px] tracking-[0.18em] text-indigo-200">${escapeHtml(code)}</div><button type="button" class="ide-modal-button mt-2" data-device-action="copy-code"><i class="fa-regular fa-copy mr-1"></i>Copy code</button><div class="mt-1 text-slate-400">Sign in with your GitHub email and password; complete 2FA if asked. Lumex will continue automatically.</div>`;
    element.querySelector('[data-device-action="copy-code"]')?.addEventListener('click', () => void copyGithubDeviceCode(code));
}

async function copyGithubDeviceCode(code) {
    const text = String(code || LUMEX_RUN_TARGET_STATE.githubDeviceUserCode || '').trim();
    if (!text) return;
    try {
        if (navigator.clipboard?.writeText) {
            await navigator.clipboard.writeText(text);
        } else {
            const input = document.createElement('textarea');
            input.value = text;
            input.style.position = 'fixed';
            input.style.opacity = '0';
            document.body.appendChild(input);
            input.select();
            document.execCommand('copy');
            input.remove();
        }
        modalText('cloudDeviceStatus', 'Device code copied to the clipboard.');
    } catch (error) {
        modalText('cloudDeviceStatus', `Device code copy failed: ${error?.message || error}`);
    }
}

function clearGithubDeviceCode() {
    const element = document.getElementById('cloudDeviceCode');
    if (element) element.innerHTML = '';
    LUMEX_RUN_TARGET_STATE.githubDeviceUserCode = '';
}

function scheduleGithubDevicePoll(intervalSeconds) {
    stopGithubSessionPolling();
    const interval = Math.max(5, Number(intervalSeconds) || 5);
    LUMEX_RUN_TARGET_STATE.githubPollInterval = interval;
    let attempts = 0;
    const tick = async () => {
        attempts++;
        if (LUMEX_RUN_TARGET_STATE.modal !== 'cloud') return stopGithubSessionPolling();
        try {
            const result = await androidAvdApi('/api/auth/github/device/poll', 'POST', {
                device_code: LUMEX_RUN_TARGET_STATE.githubDeviceCode,
                interval: LUMEX_RUN_TARGET_STATE.githubPollInterval
            });
            if (result.success) {
                stopGithubSessionPolling();
                clearGithubDeviceCode();
                const state = await fetchCloudAuthState();
                renderCloudAuthState(state);
                modalText('cloudDeviceStatus', 'GitHub sign-in complete.');
                showEmulatorStatus('Cloud target', `Authenticated (${state.masked || 'token'}).`, 'success');
                await cloudCheckRepository();
                return;
            }
            if (result.pending) {
                LUMEX_RUN_TARGET_STATE.githubPollInterval = Math.max(5, Number(result.interval || interval));
                modalText('cloudDeviceStatus', 'Waiting for GitHub sign-in. Complete the code on GitHub and Lumex will continue automatically.');
                if (attempts < 180) {
                    LUMEX_RUN_TARGET_STATE.githubPollTimer = setTimeout(tick, LUMEX_RUN_TARGET_STATE.githubPollInterval * 1000);
                    return;
                }
                throw new Error('GitHub sign-in timed out. Select Continue to GitHub to try again.');
            }
            throw new Error(result.error || 'GitHub authorization failed.');
        } catch (error) {
            stopGithubSessionPolling();
            modalText('cloudDeviceStatus', error.message);
        }
    };
    LUMEX_RUN_TARGET_STATE.githubPollTimer = setTimeout(tick, interval * 1000);
}

async function cloudOpenGithubLogin() {
    stopGithubSessionPolling();
    const email = document.getElementById('cloudLoginEmail')?.value.trim() || '';
    modalText('cloudDeviceStatus', 'Starting secure GitHub sign-in...');
    try {
        const result = await androidAvdApi('/api/auth/github/device/start', 'POST', { email });
        if (!result.success) throw new Error(result.error || 'GitHub sign-in could not start.');
        const device = result.device || {};
        LUMEX_RUN_TARGET_STATE.githubDeviceCode = '';
        renderGithubDeviceCode(device);
        modalText('cloudDeviceStatus', result.opened ? 'GitHub page opened. Enter the code shown above to finish sign-in.' : 'Open the GitHub page shown above and enter the code to finish sign-in.');
        scheduleGithubDevicePoll(device.interval);
    } catch (error) {
        modalText('cloudDeviceStatus', error.message);
    }
}

async function cloudRefreshSignIn() {
    try {
        const state = await fetchCloudAuthState();
        renderCloudAuthState(state);
        modalText('cloudDeviceStatus', state.authenticated ? 'GitHub session is active.' : 'GitHub session is not active yet.');
        if (state.authenticated) await cloudCheckRepository();
    } catch (error) {
        modalText('cloudDeviceStatus', error.message);
    }
}

async function cloudLoadRepositories() {
    const result = await androidAvdApi('/api/github/repos');
    if (!result.success) throw new Error(result.error || 'GitHub repositories could not be loaded.');
    const repositories = Array.isArray(result.repositories) ? result.repositories : [];
    LUMEX_RUN_TARGET_STATE.githubRepositories = repositories;
    const select = document.getElementById('cloudRepoSelect');
    if (select) {
        select.innerHTML = `<option value="">Select existing repository</option>${repositories.map(repo => `<option value="${escapeAttr(repo.full_name)}">${escapeHtml(repo.full_name)}${repo.private ? ' · private' : ''}</option>`).join('')}`;
        const saved = savedGithubRepoFullName();
        if (saved && repositories.some(repo => repo.full_name === saved)) select.value = saved;
    }
    return repositories;
}

async function cloudApplyRepository(repo, quiet = false) {
    if (!repo) return;
    const fullName = repo.full_name || `${repo.owner?.login || ''}/${repo.name || ''}`.replace(/^\//, '');
    const owner = repo.owner?.login || fullName.split('/')[0];
    const name = repo.name || fullName.split('/')[1] || '';
    const set = (id, value) => {
        const element = document.getElementById(id);
        if (element) element.value = value || '';
    };
    set('cloudModalOwner', owner);
    set('cloudModalRepo', name);
    set('cloudNewRepoName', name);
    if (repo.default_branch) set('cloudModalRef', repo.default_branch);
    const select = document.getElementById('cloudRepoSelect');
    if (select) {
        if (![...select.options].some(option => option.value === fullName)) {
            select.add(new Option(`${fullName}${repo.private ? ' · private' : ''}`, fullName));
        }
        select.value = fullName;
    }
    const checkbox = document.getElementById('cloudRepoPrivate');
    if (checkbox) checkbox.checked = Boolean(repo.private);
    const url = repo.html_url || `https://github.com/${fullName}`;
    modalText('cloudRepoUrl', url);
    modalText('cloudCurrentRepo', fullName);
    modalText('cloudLoggedInRepo', fullName);
    cloudRepoBadge(repo.private ? 'Private' : 'Public', true);
    await saveProjectGithubRepository(repo);
    if (!quiet) modalText('cloudRepoStatus', `Selected ${fullName}.`);
}

async function cloudSelectRepository(fullName) {
    if (!fullName) return;
    const repo = (LUMEX_RUN_TARGET_STATE.githubRepositories || []).find(item => item.full_name === fullName);
    if (!repo) return;
    if (typeof currentProject !== 'undefined' && currentProject) currentProject.githubRepoUserSelected = true;
    await cloudApplyRepository(repo);
    modalText('cloudRepoStatus', `Selected ${repo.full_name} for ${workspaceRootProjectName() || getCurrentProjectName()}.`);
}

async function cloudCheckRepository(quiet = false) {
    const nameInput = document.getElementById('cloudNewRepoName');
    const name = nameInput?.value.trim() || githubRepoNameForProject();
    if (nameInput) nameInput.value = name;
    if (!LUMEX_RUN_TARGET_STATE.githubAuthState?.authenticated) {
        cloudRepoBadge('Sign in first', false);
        if (!quiet) modalText('cloudRepoStatus', 'Sign in with GitHub before checking the project repository.');
        return { success: false, exists: false, error: 'GitHub is not authenticated.' };
    }
    try {
        const result = await androidAvdApi(`/api/github/repos/check?name=${encodeURIComponent(name)}`);
        if (!result.success) throw new Error(result.error || 'Repository check failed.');
        const repositories = await cloudLoadRepositories();
        if (result.exists) {
            await cloudApplyRepository(result.repository, quiet);
            if (!quiet) modalText('cloudRepoStatus', `Repository ${result.repository.full_name} already exists and is selected.`);
            return result;
        }
        const saved = savedGithubRepoFullName();
        const savedName = saved ? saved.split('/').pop() : '';
        const savedMatchesProject = Boolean(savedName && savedName.toLowerCase() === name.toLowerCase());
        const savedRepo = saved && (savedMatchesProject || savedGithubRepoUserSelected()) ? repositories.find(repo => repo.full_name === saved) : null;
        if (savedRepo) {
            await cloudApplyRepository(savedRepo, quiet);
            if (!quiet) modalText('cloudRepoStatus', `Saved repository ${savedRepo.full_name} is selected for ${workspaceRootProjectName() || getCurrentProjectName()}.`);
            return { ...result, exists: true, repository: savedRepo, source: 'saved' };
        }
        cloudRepoBadge('Create', false);
        if (!quiet) modalText('cloudRepoStatus', `No repository named ${name} was found. Confirm the name and visibility, then click Create repository.`);
        return result;
    } catch (error) {
        cloudRepoBadge('Error', false);
        if (!quiet) modalText('cloudRepoStatus', error.message);
        return { success: false, exists: false, error: error.message };
    }
}

async function cloudCreateRepository() {
    const nameInput = document.getElementById('cloudNewRepoName');
    const name = nameInput?.value.trim() || githubRepoNameForProject();
    if (nameInput) nameInput.value = name;
    const isPrivate = Boolean(document.getElementById('cloudRepoPrivate')?.checked);
    modalText('cloudRepoStatus', `Creating ${isPrivate ? 'private' : 'public'} repository ${name}...`);
    try {
        const result = await androidAvdApi('/api/github/repos/create', 'POST', { name, private: isPrivate });
        if (!result.success) throw new Error(result.error || 'Repository creation failed.');
        await cloudLoadRepositories();
        await cloudApplyRepository(result.repository);
        toggleCloudCreateRepoPanel(false);
        const workflowNote = result.workflow?.initialized
            ? 'CI/CD workflow initialized.'
            : `Repository created, but CI/CD setup needs attention: ${(result.workflow?.errors || []).join('; ')}`;
        modalText('cloudRepoStatus', `Created ${result.repository.full_name}. ${workflowNote}`);
        return result;
    } catch (error) {
        cloudRepoBadge('Error', false);
        modalText('cloudRepoStatus', error.message);
        return { success: false, error: error.message };
    }
}

async function saveProjectGithubRepository(repo) {
    const fullName = repo.full_name || `${repo.owner?.login || ''}/${repo.name || ''}`.replace(/^\//, '');
    const owner = repo.owner?.login || fullName.split('/')[0];
    const url = repo.html_url || `https://github.com/${fullName}`;
    try {
        if (typeof currentProject !== 'undefined' && currentProject) {
            currentProject.githubRepoUrl = url;
            currentProject.githubRepoFullName = fullName;
            currentProject.githubOwner = owner;
            currentProject.githubRepo = repo.name || fullName.split('/')[1] || '';
            currentProject.githubRepoVisibility = repo.private ? 'private' : 'public';
            if (typeof persistWorkspace === 'function') persistWorkspace();
            if (typeof window.saveProjectToCloud === 'function') await window.saveProjectToCloud(currentProject);
        }
    } catch (error) {
        logToConsole(`[GitHub] Repository URL could not be saved to the cloud project record: ${error.message}`);
    }
    const set = (id, value) => {
        const element = document.getElementById(id);
        if (element) element.value = value || '';
    };
    set('runCloudOwner', owner);
    set('runCloudRepo', repo.name || fullName.split('/')[1] || '');
    if (!document.getElementById('runCloudWorkflow')?.value.trim()) set('runCloudWorkflow', 'lumex-multi-target-ci.yml');
    saveRunCloudConfig();
}

async function cloudLogout() {
    stopGithubSessionPolling();
    clearGithubDeviceCode();
    try {
        await androidAvdApi('/api/auth/github/session/logout', 'POST', {});
        const state = await fetchCloudAuthState();
        renderCloudAuthState(state);
        cloudRepoBadge('Sign in first', false);
        modalText('cloudDeviceStatus', state.environment_authenticated
            ? 'Stored session cleared. The SDK host still provides GITHUB_TOKEN.'
            : 'Logged out. Cloud will prompt for GitHub sign-in next time.');
    } catch (error) {
        modalText('cloudDeviceStatus', error.message);
    }
}

