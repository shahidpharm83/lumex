const agentChatHistory = [];
let agentProvidersCache = [];
let agentStatusCache = null;
let agentUsageCache = null;
let agentManagerTab = 'providers';
let agentManagerModelProvider = '';
let agentModelTierFilter = 'all';

function agentProviderIcon(id) {
    return ({ openai: 'fa-brain', gemini: 'fa-star', xai: 'fa-x-twitter', anthropic: 'fa-user-astronaut', alibaba: 'fa-cloud', deepseek: 'fa-water', openrouter: 'fa-shuffle', opencode: 'fa-terminal' })[id] || 'fa-robot';
}

function agentModelUseCases(model) {
    const name = String(model || '').toLowerCase();
    const cases = [];
    if (name.includes('code') || name.includes('coder') || name.includes('devstral')) cases.push('coding');
    if (name.includes('reason') || name.includes('o1') || name.includes('o3')) cases.push('reasoning');
    if (name.includes('image') || name.includes('vision') || name.includes('vl')) cases.push('image');
    if (name.includes('video')) cases.push('video');
    if (name.includes('audio') || name.includes('tts') || name.includes('transcribe')) cases.push('audio');
    return cases.length ? cases.join(', ') : 'text';
}

function agentProviderOptions(selected) {
    return agentProvidersCache.map(provider => `<option value="${escapeHtml(provider.id)}"${provider.id === selected ? ' selected' : ''}>${escapeHtml(provider.label || provider.id)}${provider.configured ? '' : ' · key needed'}</option>`).join('');
}

function applyAgentStatus(data) {
    agentStatusCache = data;
    agentProvidersCache = Array.isArray(data.providers) ? data.providers : [];
    window.lumexAgentProvider = data.provider || '';
    window.lumexAgentModel = data.model || '';
    if (!agentManagerModelProvider) agentManagerModelProvider = data.provider || '';
    const active = document.getElementById('agentActiveModel');
    const badge = document.getElementById('agentGrounding');
    const line = document.getElementById('agentStatusLine');
    const autoFix = document.getElementById('agentAutoFix');
    const ready = data.selected_configured === undefined ? data.configured : data.selected_configured;
    if (autoFix) autoFix.checked = data.auto_fix !== false;
    if (active) {
        const label = data.provider_label || data.provider || 'AI';
        active.textContent = ready ? `${label} · ${data.model || 'default model'}` : `${label} · key needed`;
        active.title = active.textContent;
    }
    if (!badge || !line) return;
    if (ready) {
        badge.textContent = `${String(data.retrieval || 'lexical').toUpperCase()} RAG`;
        badge.className = 'text-[10px] bg-emerald-950 text-emerald-300 border border-emerald-800 px-1.5 py-0.5 rounded';
        const label = data.provider_label || data.provider || 'AI';
        const sources = Array.isArray(data.sources) ? data.sources.length : 0;
        line.textContent = `${data.indexed_chunks || 0} chunks · ${label} · ${data.model || ''} · ${sources} SDK sources`;
    } else {
        badge.textContent = 'Cloud AI off';
        badge.className = 'text-[10px] bg-amber-950 text-amber-300 border border-amber-800 px-1.5 py-0.5 rounded';
        line.textContent = 'Add a provider API key from the key manager to enable cloud coding';
    }
}

async function refreshAgentStatus() {
    const badge = document.getElementById('agentGrounding');
    const line = document.getElementById('agentStatusLine');
    try {
        const res = await fetch('/api/agent/status');
        const data = await res.json();
        if (!data.success) throw new Error(data.error || 'Agent status unavailable.');
        applyAgentStatus(data);
        if (document.getElementById('agentManagerModal')?.classList.contains('open')) renderAgentManager();
    } catch (error) {
        if (badge) badge.textContent = 'Status unavailable';
        if (line) line.textContent = error.message;
    }
}

async function refreshAgentCatalog() {
    try {
        const res = await fetch('/api/agent/catalog');
        const data = await res.json();
        if (!data.success) throw new Error(data.error || 'Provider catalog unavailable.');
        applyAgentStatus(data);
        const catalog = data.catalog || {};
        logToConsole(`[Agent] Provider catalog refreshed · ${catalog.provider_count || 0} providers · ${catalog.model_count || 0} models${catalog.error ? ` · ${catalog.error}` : ''}.`);
        if (document.getElementById('agentManagerModal')?.classList.contains('open')) renderAgentManager();
    } catch (error) {
        logToConsole(`[Agent] Provider catalog refresh failed: ${error.message}`);
    }
}

async function agentConfigRequest(url, body) {
    const res = await fetch(url, { method: 'POST', headers: { 'Content-Type': 'application/json' }, body: JSON.stringify(body) });
    const data = await res.json();
    if (!res.ok || data.success === false) throw new Error(data.error || `Request failed (${res.status})`);
    return data;
}

function openAgentManager(tab) {
    agentManagerTab = tab || 'providers';
    document.getElementById('agentManagerModal')?.classList.add('open');
    renderAgentManager();
    refreshAgentManager();
}

function closeAgentManager() {
    document.getElementById('agentManagerModal')?.classList.remove('open');
}

function setAgentManagerTab(tab) {
    agentManagerTab = tab;
    renderAgentManager();
    if (tab === 'usage') refreshAgentUsage();
}

async function refreshAgentManager() {
    try {
        const [statusRes, usageRes] = await Promise.all([
            fetch('/api/agent/status'),
            fetch('/api/agent/usage')
        ]);
        const statusData = await statusRes.json();
        const usageData = await usageRes.json();
        if (statusData.success) applyAgentStatus(statusData);
        if (usageData.success) agentUsageCache = usageData;
        renderAgentManager();
    } catch (error) {
        const body = document.getElementById('agentManagerBody');
        if (body) body.innerHTML = `<div class="text-rose-400">${escapeHtml(error.message)}</div>`;
    }
}

async function refreshAgentUsage() {
    try {
        const res = await fetch('/api/agent/usage');
        const data = await res.json();
        if (!data.success) throw new Error(data.error || 'Usage unavailable.');
        agentUsageCache = data;
        if (agentManagerTab === 'usage') renderAgentManager();
    } catch (error) {
        logToConsole(`[Agent] Usage unavailable: ${error.message}`);
    }
}

function renderAgentManager() {
    const body = document.getElementById('agentManagerBody');
    if (!body) return;
    ['providers', 'models', 'keys', 'usage'].forEach(tab => {
        const button = document.getElementById(`agentMgrTab${tab.charAt(0).toUpperCase()}${tab.slice(1)}`);
        if (!button) return;
        const active = tab === agentManagerTab;
        button.className = `px-3 py-1.5 rounded-lg text-[11px] font-semibold ${active ? 'bg-indigo-600 text-white' : 'bg-slate-800 text-slate-400 hover:text-white'}`;
    });
    if (!agentStatusCache) {
        body.innerHTML = '<div class="text-slate-500">Loading AI provider configuration…</div>';
        return;
    }
    if (agentManagerTab === 'providers') body.innerHTML = renderAgentProvidersTab();
    else if (agentManagerTab === 'models') body.innerHTML = renderAgentModelsTab();
    else if (agentManagerTab === 'keys') body.innerHTML = renderAgentKeysTab();
    else body.innerHTML = renderAgentUsageTab();
}

function agentManagerAttr(text) {
    return String(text ?? '').replace(/&/g, '&amp;').replace(/"/g, '&quot;').replace(/'/g, '&#39;').replace(/</g, '&lt;').replace(/>/g, '&gt;');
}

function agentManagerToolbar(tableId, searchId, initHandler, filterHandler) {
    const filterCall = filterHandler ? `${filterHandler}()` : `agentManagerFilterRows('${tableId}','${searchId}')`;
    return `
        <div class="flex flex-wrap items-center gap-2 mb-3">
            <div class="relative flex-1 min-w-[180px]">
                <i class="fa-solid fa-magnifying-glass absolute left-2.5 top-1/2 -translate-y-1/2 text-slate-500 text-[10px]"></i>
                <input id="${searchId}" type="search" placeholder="Search…" oninput="${filterCall}" class="w-full bg-slate-950 border border-slate-700 rounded-lg pl-7 pr-2 py-1.5 text-[11px] text-slate-200">
            </div>
            <button onclick="refreshAgentCatalog()" class="px-2.5 py-1.5 rounded-lg bg-sky-700 hover:bg-sky-600 text-white text-[10px] font-semibold"><i class="fa-solid fa-rotate mr-1"></i>Fetch</button>
            <button onclick="agentManagerToggleAll('${tableId}',true)" class="px-2.5 py-1.5 rounded-lg bg-slate-700 hover:bg-slate-600 text-slate-200 text-[10px]">Select All</button>
            <button onclick="agentManagerToggleAll('${tableId}',false)" class="px-2.5 py-1.5 rounded-lg bg-slate-700 hover:bg-slate-600 text-slate-200 text-[10px]">Deselect All</button>
            <button onclick="${initHandler}" class="px-2.5 py-1.5 rounded-lg bg-emerald-600 hover:bg-emerald-500 text-white text-[10px] font-semibold"><i class="fa-solid fa-bolt mr-1"></i>Initialize</button>
        </div>
    `;
}

function renderAgentProvidersTab() {
    const rows = agentProvidersCache.map(provider => {
        const initialized = Boolean(provider.initialized);
        const status = initialized ? 'initialized' : provider.configured ? 'ready' : 'key needed';
        const search = [provider.label, provider.id, provider.kind, provider.model, provider.key_var].join(' ').toLowerCase();
        return `
            <tr data-search="${agentManagerAttr(search)}" class="border-t border-slate-800 hover:bg-slate-900/60">
                <td class="py-1.5 pr-2"><input type="checkbox" class="accent-indigo-500" data-value="${agentManagerAttr(provider.id)}" ${initialized ? 'checked' : ''}></td>
                <td class="py-1.5 pr-3"><span class="inline-flex items-center gap-2"><i class="fa-solid ${agentProviderIcon(provider.id)} text-indigo-400"></i><span class="text-slate-200">${escapeHtml(provider.label || provider.id)}</span><span class="text-[10px] text-slate-500">${escapeHtml(provider.id)}</span></span></td>
                <td class="py-1.5 pr-3"><span class="text-[10px] px-1.5 py-0.5 rounded border ${initialized ? 'border-indigo-700 bg-indigo-950 text-indigo-300' : provider.configured ? 'border-emerald-800 bg-emerald-950 text-emerald-300' : 'border-amber-800 bg-amber-950 text-amber-300'}">${status}</span></td>
                <td class="py-1.5 pr-3 text-[10px] text-slate-500">${Number(provider.key_count || 0)}</td>
                <td class="py-1.5 text-right whitespace-nowrap">
                    <button onclick="agentManagerOpenModel('${agentManagerAttr(provider.id)}')" class="px-2 py-1 rounded bg-slate-700 hover:bg-slate-600 text-slate-200 text-[10px]">Models</button>
                    <button onclick="agentManagerOpenKey('${agentManagerAttr(provider.id)}')" class="px-2 py-1 rounded bg-slate-700 hover:bg-slate-600 text-slate-200 text-[10px]">Key</button>
                </td>
            </tr>
        `;
    }).join('');
    const embedding = agentStatusCache.embedding_provider || '';
    return `
        <div class="flex items-center justify-between mb-2">
            <div><div class="font-bold text-slate-200">AI provider manager</div><div class="text-[10px] text-slate-500">Live catalog · configured providers initialize as selected.</div></div>
            <span class="text-[10px] text-slate-500">${agentProvidersCache.filter(provider => provider.initialized).length}/${agentProvidersCache.length} initialized</span>
        </div>
        ${agentManagerToolbar('agentProviderTable', 'agentProviderSearch', 'agentManagerInitializeProviders()')}
        <div class="max-h-[48vh] overflow-auto rounded-xl border border-slate-800">
            <table id="agentProviderTable" class="w-full text-[11px] text-slate-300">
                <thead class="sticky top-0 bg-slate-950 text-[10px] uppercase text-slate-500"><tr><th onclick="agentSortTable('agentProviderTable',0)" class="text-left px-2 py-2 w-8 cursor-pointer hover:text-white">✓</th><th onclick="agentSortTable('agentProviderTable',1)" class="text-left px-2 py-2 cursor-pointer hover:text-white">Provider</th><th onclick="agentSortTable('agentProviderTable',2)" class="text-left px-2 py-2 cursor-pointer hover:text-white">Status</th><th onclick="agentSortTable('agentProviderTable',3)" class="text-left px-2 py-2 cursor-pointer hover:text-white">Keys</th><th class="text-right px-2 py-2">Actions</th></tr></thead>
                <tbody>${rows || '<tr><td colspan="5" class="px-2 py-4 text-slate-500">No providers found.</td></tr>'}</tbody>
            </table>
        </div>
        <div class="mt-3 p-3 rounded-xl border border-slate-800 bg-slate-900/60 flex flex-wrap items-center gap-2">
            <span class="text-[11px] text-slate-400">Embedding provider</span>
            <select id="agentEmbeddingProviderSelect" class="bg-slate-950 border border-slate-700 rounded px-2 py-1.5 text-[11px] text-slate-200">
                <option value=""${embedding === '' ? ' selected' : ''}>Auto</option>
                ${agentProviderOptions(embedding)}
            </select>
            <button onclick="agentManagerSaveEmbeddingProvider()" class="px-2.5 py-1.5 rounded-lg bg-emerald-700 hover:bg-emerald-600 text-white text-[10px] font-semibold"><i class="fa-solid fa-floppy-disk mr-1"></i>Save</button>
        </div>
    `;
}

function renderAgentModelsTab() {
    const current = agentProvidersCache.find(provider => provider.id === agentManagerModelProvider) || agentProvidersCache.find(provider => provider.id === agentStatusCache.provider) || agentProvidersCache[0] || {};
    const statusProvider = Array.isArray(agentStatusCache.providers) ? agentStatusCache.providers.find(provider => provider.id === current.id) || {} : {};
    agentManagerModelProvider = current.id || '';
    const selectedModels = new Set([current.model, ...(Array.isArray(current.fallback_models) ? current.fallback_models : [])].filter(Boolean));
    const freeModels = new Set(Array.isArray(statusProvider.free_models) ? statusProvider.free_models : []);
    const useCaseMap = statusProvider.model_use_cases && typeof statusProvider.model_use_cases === 'object' ? statusProvider.model_use_cases : {};
    const models = Array.isArray(current.models) && current.models.length ? current.models : [current.model].filter(Boolean);
    const chip = (tier, label) => `<button type="button" id="agentModelTier${label}" onclick="agentManagerSetTier('${tier}')" class="px-2.5 py-1 rounded-full text-[10px] ${agentModelTierFilter === tier ? 'bg-indigo-600 text-white' : 'bg-slate-800 text-slate-400 hover:text-white'}">${label}</button>`;
    const rows = models.map(model => {
        const active = model === current.model;
        const tier = freeModels.has(model) ? 'free' : 'paid';
        const useCases = Array.isArray(useCaseMap[model]) ? useCaseMap[model].join(', ') : agentModelUseCases(model);
        const search = `${model} ${current.id} ${current.label || ''} ${useCases}`.toLowerCase();
        const hidden = agentModelTierFilter !== 'all' && agentModelTierFilter !== tier ? ' style="display:none"' : '';
        return `
            <tr data-search="${agentManagerAttr(search)}" data-tier="${tier}"${hidden} class="border-t border-slate-800 hover:bg-slate-900/60">
                <td class="py-1.5 pr-2"><input type="checkbox" class="accent-indigo-500" data-value="${agentManagerAttr(model)}" ${selectedModels.has(model) ? 'checked' : ''}></td>
                <td class="py-1.5 pr-3 text-slate-200">${escapeHtml(model)}</td>
                <td class="py-1.5 pr-3 text-[10px] ${tier === 'free' ? 'text-emerald-300' : 'text-amber-300'}">${tier}</td>
                <td class="py-1.5 pr-3 text-[10px] text-slate-400">${escapeHtml(useCases)}</td>
                <td class="py-1.5 pr-3 text-[10px] ${active ? 'text-indigo-300' : 'text-slate-500'}">${active ? 'active' : selectedModels.has(model) ? 'fallback' : 'available'}</td>
                <td class="py-1.5 text-right whitespace-nowrap"><button onclick="agentManagerSetActiveModel('${agentManagerAttr(model)}')" class="px-2 py-1 rounded bg-slate-700 hover:bg-slate-600 text-slate-200 text-[10px]">Set active</button></td>
            </tr>
        `;
    }).join('');
    return `
        <div class="flex flex-wrap items-center justify-between gap-2 mb-2">
            <div><div class="font-bold text-slate-200">Model manager</div><div class="text-[10px] text-slate-500">Live models from configured provider APIs; catalog models are the fallback.</div></div>
            <select id="agentMgrModelProvider" onchange="agentManagerModelProviderChange()" class="bg-slate-950 border border-slate-700 rounded px-2 py-1.5 text-[11px] text-slate-200">${agentProviderOptions(current.id)}</select>
        </div>
        ${agentManagerToolbar('agentModelTable', 'agentModelSearch', 'agentManagerInitializeModels()', 'agentManagerFilterModels')}
        <div class="flex items-center gap-1.5 mb-3"><span class="text-[10px] uppercase text-slate-500 mr-1">Tier</span>${chip('all', 'All')}${chip('free', 'Free')}${chip('paid', 'Paid')}</div>
        <div class="max-h-[48vh] overflow-auto rounded-xl border border-slate-800">
            <table id="agentModelTable" class="w-full text-[11px] text-slate-300">
                <thead class="sticky top-0 bg-slate-950 text-[10px] uppercase text-slate-500"><tr><th onclick="agentSortTable('agentModelTable',0)" class="text-left px-2 py-2 w-8 cursor-pointer hover:text-white">✓</th><th onclick="agentSortTable('agentModelTable',1)" class="text-left px-2 py-2 cursor-pointer hover:text-white">Model</th><th onclick="agentSortTable('agentModelTable',2)" class="text-left px-2 py-2 cursor-pointer hover:text-white">Tier</th><th onclick="agentSortTable('agentModelTable',3)" class="text-left px-2 py-2 cursor-pointer hover:text-white">Use case</th><th onclick="agentSortTable('agentModelTable',4)" class="text-left px-2 py-2 cursor-pointer hover:text-white">Status</th><th class="text-right px-2 py-2">Actions</th></tr></thead>
                <tbody>${rows || '<tr><td colspan="6" class="px-2 py-4 text-slate-500">No models found for this provider.</td></tr>'}</tbody>
            </table>
        </div>
        <div class="mt-3 grid grid-cols-1 md:grid-cols-2 gap-3 p-3 rounded-xl border border-slate-800 bg-slate-900/60">
            <div class="form-field"><label for="agentMgrBaseUrl">API base URL</label><input id="agentMgrBaseUrl" type="text" value="${escapeHtml(current.base_url || '')}" placeholder="https://api.example.com/v1"></div>
            <div class="form-field"><label for="agentMgrEmbeddingModel">Embedding model</label><input id="agentMgrEmbeddingModel" type="text" value="${escapeHtml(current.embedding_model || '')}" placeholder="Leave empty to disable embeddings"></div>
        </div>
    `;
}

function renderAgentKeysTab() {
    const current = agentProvidersCache.find(provider => provider.id === agentStatusCache.provider) || agentProvidersCache[0] || {};
    return `
        <div class="font-bold text-slate-200 mb-1">API key manager</div>
        <div class="text-[10px] text-slate-500 mb-4">Keys are written to the server-side .env file and are only shown masked.</div>
        <div class="max-w-2xl space-y-3">
            <div class="form-field"><label for="agentMgrKeyProvider">Provider</label><select id="agentMgrKeyProvider" onchange="agentManagerKeyProviderChange()">${agentProviderOptions(current.id)}</select></div>
            <div class="p-3 rounded-lg border border-slate-800 bg-slate-950 text-[11px] text-slate-400">
                <div>Current key: <span id="agentMgrKeyMasked" class="font-mono text-emerald-300">${escapeHtml(current.key_masked || 'not configured')}</span></div>
                <div class="text-[10px] text-slate-600 mt-1">Env variable: <span id="agentMgrKeyVar" class="font-mono">${escapeHtml(current.key_var || '')}</span></div>
            </div>
            <div class="form-field"><label for="agentMgrApiKey">New API key</label><input id="agentMgrApiKey" type="password" autocomplete="off" placeholder="Paste a new key" value=""></div>
            <div class="flex gap-2">
                <button onclick="agentManagerSaveKey(false)" class="px-3 py-2 rounded-lg bg-emerald-600 hover:bg-emerald-500 text-white text-[11px] font-semibold"><i class="fa-solid fa-floppy-disk mr-1"></i>Save key</button>
                <button onclick="agentManagerSaveKey(true)" class="px-3 py-2 rounded-lg bg-slate-700 hover:bg-slate-600 text-slate-200 text-[11px] font-semibold"><i class="fa-solid fa-eraser mr-1"></i>Clear key</button>
            </div>
        </div>
    `;
}

function renderAgentUsageTab() {
    const usage = agentUsageCache || { requests: 0, prompt_tokens: 0, completion_tokens: 0, total_tokens: 0, errors: 0, providers: [] };
    const number = value => Number(value || 0).toLocaleString();
    const metrics = item => `
        <td class="py-1.5 pr-3 text-right">${number(item.requests)}</td>
        <td class="py-1.5 pr-3 text-right">${number(item.prompt_tokens)}</td>
        <td class="py-1.5 pr-3 text-right">${number(item.completion_tokens)}</td>
        <td class="py-1.5 pr-3 text-right text-emerald-300">${number(item.total_tokens)}</td>
        <td class="py-1.5 text-right ${item.errors ? 'text-rose-400' : 'text-slate-500'}">${number(item.errors)}</td>
    `;
    const treeRow = (level, node, parent, label, item, icon, caret, search) => `
        <tr data-node="${agentManagerAttr(node)}" data-parent="${agentManagerAttr(parent || '')}" data-level="${level}" data-search="${agentManagerAttr(String(search || '').toLowerCase())}" data-collapsed="false" class="border-t border-slate-800 hover:bg-slate-900/50">
            <td class="py-1.5 pr-3">
                <div class="flex items-center gap-1.5" style="padding-left:${level * 18}px">
                    ${caret ? `<button type="button" data-usage-caret onclick="agentUsageToggle('${agentManagerAttr(node)}')" class="w-3 text-slate-500 hover:text-white"><i class="fa-solid fa-chevron-down text-[9px]"></i></button>` : '<span class="w-3"></span>'}
                    <i class="fa-solid ${icon} ${level === 0 ? 'text-indigo-400' : level === 1 ? 'text-amber-400' : 'text-sky-400'}"></i>
                    <span class="${level === 0 ? 'text-slate-200 font-semibold' : level === 1 ? 'text-slate-300' : 'text-slate-400'}">${label}</span>
                </div>
            </td>${metrics(item)}
        </tr>
    `;
    const rows = (Array.isArray(usage.providers) ? usage.providers : []).map((provider, providerIndex) => {
        const providerNode = `provider-${providerIndex}`;
        const keys = Array.isArray(provider.keys) && provider.keys.length ? provider.keys : [{ key: 'default', requests: provider.requests, prompt_tokens: provider.prompt_tokens, completion_tokens: provider.completion_tokens, total_tokens: provider.total_tokens, errors: provider.errors, models: provider.model ? [{ name: provider.model, requests: provider.requests, prompt_tokens: provider.prompt_tokens, completion_tokens: provider.completion_tokens, total_tokens: provider.total_tokens, errors: provider.errors }] : [] }];
        const keyRows = keys.map((key, keyIndex) => {
            const keyNode = `${providerNode}-key-${keyIndex}`;
            const models = Array.isArray(key.models) && key.models.length ? key.models : [{ name: provider.model || 'default', requests: key.requests, prompt_tokens: key.prompt_tokens, completion_tokens: key.completion_tokens, total_tokens: key.total_tokens, errors: key.errors }];
            const modelRows = models.map((model, modelIndex) => treeRow(2, `${keyNode}-model-${modelIndex}`, keyNode, escapeHtml(model.name || 'default'), model, 'fa-microchip', false, `${provider.label || provider.id} ${provider.id} ${key.key || ''} ${model.name || ''}`)).join('');
            return treeRow(1, keyNode, providerNode, `API Key · ${escapeHtml(key.key || 'default')}`, key, 'fa-key', true, `${provider.label || provider.id} ${provider.id} ${key.key || ''}`) + modelRows;
        }).join('');
        return treeRow(0, providerNode, '', escapeHtml(provider.label || provider.id), provider, agentProviderIcon(provider.id), true, `${provider.label || provider.id} ${provider.id}`) + keyRows;
    }).join('');
    return `
        <div class="flex items-center justify-between mb-3">
            <div><div class="font-bold text-slate-200">Token usage statistics</div><div class="text-[10px] text-slate-500">Tree order: AI provider → API key → model. Counts are persisted locally.</div></div>
            <button onclick="agentManagerResetUsage()" class="px-2.5 py-1.5 rounded-lg bg-slate-700 hover:bg-slate-600 text-slate-200 text-[10px] font-semibold"><i class="fa-solid fa-rotate mr-1"></i>Reset</button>
        </div>
        <div class="grid grid-cols-2 md:grid-cols-4 gap-2 mb-4">
            <div class="p-3 rounded-xl border border-slate-800 bg-slate-900/60"><div class="text-[10px] text-slate-500">Requests</div><div class="text-lg font-bold text-indigo-300">${number(usage.requests)}</div></div>
            <div class="p-3 rounded-xl border border-slate-800 bg-slate-900/60"><div class="text-[10px] text-slate-500">Prompt tokens</div><div class="text-lg font-bold text-sky-300">${number(usage.prompt_tokens)}</div></div>
            <div class="p-3 rounded-xl border border-slate-800 bg-slate-900/60"><div class="text-[10px] text-slate-500">Completion tokens</div><div class="text-lg font-bold text-amber-300">${number(usage.completion_tokens)}</div></div>
            <div class="p-3 rounded-xl border border-slate-800 bg-slate-900/60"><div class="text-[10px] text-slate-500">Total tokens</div><div class="text-lg font-bold text-emerald-300">${number(usage.total_tokens)}</div></div>
        </div>
        <div class="flex flex-wrap items-center gap-2 mb-3">
            <div class="relative flex-1 min-w-[180px]">
                <i class="fa-solid fa-magnifying-glass absolute left-2.5 top-1/2 -translate-y-1/2 text-slate-500 text-[10px]"></i>
                <input id="agentUsageSearch" type="search" placeholder="Search provider, key or model…" oninput="agentUsageFilterRows()" class="w-full bg-slate-950 border border-slate-700 rounded-lg pl-7 pr-2 py-1.5 text-[11px] text-slate-200">
            </div>
            <button onclick="agentUsageToggleAll(true)" class="px-2.5 py-1.5 rounded-lg bg-slate-700 hover:bg-slate-600 text-slate-200 text-[10px]">Expand All</button>
            <button onclick="agentUsageToggleAll(false)" class="px-2.5 py-1.5 rounded-lg bg-slate-700 hover:bg-slate-600 text-slate-200 text-[10px]">Collapse All</button>
        </div>
        <div class="max-h-[48vh] overflow-auto rounded-xl border border-slate-800">
            <table id="agentUsageTable" class="w-full text-[11px] text-slate-300">
                <thead class="sticky top-0 bg-slate-950 text-[10px] uppercase text-slate-500"><tr><th onclick="agentUsageSort(0)" class="text-left px-2 py-2 cursor-pointer hover:text-white">Path</th><th onclick="agentUsageSort(1)" class="text-right px-2 py-2 cursor-pointer hover:text-white">Requests</th><th onclick="agentUsageSort(2)" class="text-right px-2 py-2 cursor-pointer hover:text-white">Prompt</th><th onclick="agentUsageSort(3)" class="text-right px-2 py-2 cursor-pointer hover:text-white">Completion</th><th onclick="agentUsageSort(4)" class="text-right px-2 py-2 cursor-pointer hover:text-white">Total</th><th onclick="agentUsageSort(5)" class="text-right px-2 py-2 cursor-pointer hover:text-white">Errors</th></tr></thead>
                <tbody>${rows || '<tr><td colspan="6" class="px-2 py-4 text-slate-500">No usage recorded yet.</td></tr>'}</tbody>
            </table>
        </div>
    `;
}

function agentUsageToggle(node) {
    const row = Array.from(document.querySelectorAll('#agentUsageTable tbody tr')).find(item => item.dataset.node === node);
    if (!row) return;
    const collapse = row.dataset.collapsed !== 'true';
    row.dataset.collapsed = collapse ? 'true' : 'false';
    const caret = row.querySelector('[data-usage-caret] i');
    if (caret) caret.className = `fa-solid ${collapse ? 'fa-chevron-right' : 'fa-chevron-down'} text-[9px]`;
    agentUsageRefreshVisibility();
}

function agentUsageToggleAll(expand) {
    document.querySelectorAll('#agentUsageTable tbody tr').forEach(row => {
        if (!row.querySelector('[data-usage-caret]')) return;
        row.dataset.collapsed = expand ? 'false' : 'true';
        const caret = row.querySelector('[data-usage-caret] i');
        if (caret) caret.className = `fa-solid ${expand ? 'fa-chevron-down' : 'fa-chevron-right'} text-[9px]`;
    });
    agentUsageRefreshVisibility();
}

function agentUsageFilterRows() {
    const query = (document.getElementById('agentUsageSearch')?.value || '').toLowerCase();
    const rows = Array.from(document.querySelectorAll('#agentUsageTable tbody tr'));
    const byNode = new Map(rows.map(row => [row.dataset.node, row]));
    rows.forEach(row => { row.dataset.filtered = (row.dataset.search || '').includes(query) ? 'false' : 'true'; });
    rows.filter(row => row.dataset.filtered === 'false').forEach(row => {
        let parent = row.dataset.parent;
        while (parent) {
            const parentRow = byNode.get(parent);
            if (!parentRow) break;
            parentRow.dataset.filtered = 'false';
            parent = parentRow.dataset.parent;
        }
    });
    agentUsageRefreshVisibility();
}

function agentUsageRefreshVisibility() {
    const rows = Array.from(document.querySelectorAll('#agentUsageTable tbody tr'));
    const byNode = new Map(rows.map(row => [row.dataset.node, row]));
    rows.forEach(row => {
        let visible = row.dataset.filtered !== 'true';
        let parent = row.dataset.parent;
        while (parent) {
            const parentRow = byNode.get(parent);
            if (!parentRow || parentRow.dataset.collapsed === 'true' || parentRow.dataset.filtered === 'true') { visible = false; break; }
            parent = parentRow.dataset.parent;
        }
        row.style.display = visible ? '' : 'none';
    });
}

async function agentManagerSaveEmbeddingProvider() {
    const select = document.getElementById('agentEmbeddingProviderSelect');
    try {
        const data = await agentConfigRequest('/api/agent/provider', { provider: agentStatusCache.provider || '', embedding_provider: select ? select.value : '' });
        applyAgentStatus(data);
        logToConsole(`[Agent] Embedding provider saved.`);
        await refreshAgentManager();
    } catch (error) { logToConsole(`[Agent] Embedding provider update failed: ${error.message}`); }
}

function agentManagerFilterRows(tableId, searchId) {
    const query = (document.getElementById(searchId)?.value || '').toLowerCase();
    document.querySelectorAll(`#${tableId} tbody tr`).forEach(row => {
        row.style.display = (row.dataset.search || '').includes(query) ? '' : 'none';
    });
}

function agentManagerFilterModels() {
    const query = (document.getElementById('agentModelSearch')?.value || '').toLowerCase();
    document.querySelectorAll('#agentModelTable tbody tr').forEach(row => {
        const matchesSearch = (row.dataset.search || '').includes(query);
        const matchesTier = agentModelTierFilter === 'all' || row.dataset.tier === agentModelTierFilter;
        row.style.display = matchesSearch && matchesTier ? '' : 'none';
    });
}

function agentManagerSetTier(tier) {
    agentModelTierFilter = tier;
    ['All', 'Free', 'Paid'].forEach(label => {
        const button = document.getElementById(`agentModelTier${label}`);
        if (!button) return;
        const active = label.toLowerCase() === tier;
        button.className = `px-2.5 py-1 rounded-full text-[10px] ${active ? 'bg-indigo-600 text-white' : 'bg-slate-800 text-slate-400 hover:text-white'}`;
    });
    agentManagerFilterModels();
}

function agentSortValue(cell) {
    const checkbox = cell ? cell.querySelector('input[type="checkbox"]') : null;
    if (checkbox) return checkbox.checked ? 1 : 0;
    const raw = String(cell?.dataset.sort ?? cell?.textContent ?? '').trim();
    const numeric = raw.replace(/,/g, '');
    if (/^-?\d+(\.\d+)?$/.test(numeric)) return Number(numeric);
    return raw.toLowerCase();
}

function agentSortTable(tableId, columnIndex) {
    const table = document.getElementById(tableId);
    if (!table || !table.tBodies.length) return;
    const sameColumn = Number(table.dataset.sortColumn) === columnIndex;
    const direction = sameColumn && table.dataset.sortDir === 'asc' ? 'desc' : 'asc';
    table.dataset.sortColumn = String(columnIndex);
    table.dataset.sortDir = direction;
    const tbody = table.tBodies[0];
    const rows = Array.from(tbody.rows);
    rows.sort((left, right) => {
        const leftValue = agentSortValue(left.cells[columnIndex]);
        const rightValue = agentSortValue(right.cells[columnIndex]);
        const comparison = typeof leftValue === 'number' && typeof rightValue === 'number'
            ? leftValue - rightValue
            : String(leftValue).localeCompare(String(rightValue), undefined, { numeric: true, sensitivity: 'base' });
        return direction === 'asc' ? comparison : -comparison;
    });
    rows.forEach(row => tbody.appendChild(row));
}

function agentUsageSort(columnIndex) {
    const table = document.getElementById('agentUsageTable');
    if (!table || !table.tBodies.length) return;
    const sameColumn = Number(table.dataset.sortColumn) === columnIndex;
    const direction = sameColumn && table.dataset.sortDir === 'asc' ? 'desc' : 'asc';
    table.dataset.sortColumn = String(columnIndex);
    table.dataset.sortDir = direction;
    const tbody = table.tBodies[0];
    const rows = Array.from(tbody.rows);
    const compare = (left, right) => {
        const leftValue = agentSortValue(left.cells[columnIndex]);
        const rightValue = agentSortValue(right.cells[columnIndex]);
        const comparison = typeof leftValue === 'number' && typeof rightValue === 'number'
            ? leftValue - rightValue
            : String(leftValue).localeCompare(String(rightValue), undefined, { numeric: true, sensitivity: 'base' });
        return direction === 'asc' ? comparison : -comparison;
    };
    const children = parent => rows.filter(row => row.dataset.parent === parent.dataset.node);
    const ordered = [];
    const visit = row => { ordered.push(row); children(row).sort(compare).forEach(visit); };
    const roots = rows.filter(row => Number(row.dataset.level) === 0);
    if (roots.length) roots.sort(compare).forEach(visit);
    else rows.sort(compare).forEach(row => ordered.push(row));
    ordered.forEach(row => tbody.appendChild(row));
}

function agentManagerToggleAll(tableId, checked) {
    document.querySelectorAll(`#${tableId} tbody tr`).forEach(row => {
        if (row.style.display === 'none') return;
        const box = row.querySelector('input[type="checkbox"]');
        if (box) box.checked = checked;
    });
}

function agentManagerSelected(tableId) {
    return Array.from(document.querySelectorAll(`#${tableId} tbody input[type="checkbox"]:checked`)).map(box => box.dataset.value || '').filter(Boolean);
}

async function agentManagerApplyInitialization(payload, message) {
    const data = await agentConfigRequest('/api/agent/initialize', payload);
    applyAgentStatus(data);
    logToConsole(`[Agent] ${message}`);
    await refreshAgentManager();
}

async function agentManagerInitializeProviders() {
    const selected = agentManagerSelected('agentProviderTable');
    const providers = selected.map(id => agentProvidersCache.find(item => item.id === id)).filter(provider => provider && provider.configured);
    if (!providers.length) { logToConsole('[Agent] Select at least one configured provider to initialize.'); return; }
    const models = {};
    for (const provider of providers) {
        const providerModels = [provider.model, ...(Array.isArray(provider.fallback_models) ? provider.fallback_models : [])].filter(Boolean);
        models[provider.id] = providerModels.length ? providerModels : [provider.model || ''];
    }
    try {
        await agentManagerApplyInitialization({ providers: providers.map(provider => provider.id), models, default_provider: providers[0].id }, `Initialized ${providers.length} AI provider${providers.length === 1 ? '' : 's'}.`);
    } catch (error) { logToConsole(`[Agent] Provider initialization failed: ${error.message}`); }
}

async function agentManagerInitializeModels() {
    const provider = agentManagerModelProvider || agentStatusCache.provider || '';
    const models = agentManagerSelected('agentModelTable');
    if (!provider || !models.length) { logToConsole('[Agent] Select at least one model to initialize.'); return; }
    const providers = Array.isArray(agentStatusCache.initialized_providers) ? [...agentStatusCache.initialized_providers] : [];
    if (!providers.includes(provider)) providers.push(provider);
    const base_url = document.getElementById('agentMgrBaseUrl')?.value.trim() || '';
    const embedding_model = document.getElementById('agentMgrEmbeddingModel')?.value.trim() || '';
    try {
        await agentManagerApplyInitialization({
            providers,
            models: { [provider]: models },
            base_urls: base_url ? { [provider]: base_url } : {},
            embedding_models: embedding_model ? { [provider]: embedding_model } : {},
            default_provider: provider
        }, `Initialized ${models.length} model${models.length === 1 ? '' : 's'} for ${provider}.`);
    } catch (error) { logToConsole(`[Agent] Model initialization failed: ${error.message}`); }
}

async function agentManagerSetActiveModel(model) {
    const provider = agentManagerModelProvider || agentStatusCache.provider || '';
    const providers = Array.isArray(agentStatusCache.initialized_providers) ? [...agentStatusCache.initialized_providers] : [];
    if (!providers.includes(provider)) providers.push(provider);
    try {
        await agentManagerApplyInitialization({ providers, models: { [provider]: [model] }, default_provider: provider }, `Active model set to ${model}.`);
    } catch (error) { logToConsole(`[Agent] Model update failed: ${error.message}`); }
}

function agentManagerModelProviderChange() {
    const select = document.getElementById('agentMgrModelProvider');
    agentManagerModelProvider = select ? select.value : '';
    renderAgentManager();
}

function agentManagerKeyProviderChange() {
    const select = document.getElementById('agentMgrKeyProvider');
    const provider = agentProvidersCache.find(item => item.id === (select ? select.value : ''));
    const masked = document.getElementById('agentMgrKeyMasked');
    const keyVar = document.getElementById('agentMgrKeyVar');
    if (masked) masked.textContent = provider && provider.key_masked ? provider.key_masked : 'not configured';
    if (keyVar) keyVar.textContent = provider ? (provider.key_var || '') : '';
    const input = document.getElementById('agentMgrApiKey');
    if (input) input.value = '';
}

function agentManagerOpenModel(id) {
    agentManagerTab = 'models';
    agentManagerModelProvider = id;
    renderAgentManager();
}

function agentManagerOpenKey(id) {
    agentManagerTab = 'keys';
    renderAgentManager();
    const select = document.getElementById('agentMgrKeyProvider');
    if (select) { select.value = id; agentManagerKeyProviderChange(); }
}

async function agentManagerSaveKey(clear) {
    const provider = document.getElementById('agentMgrKeyProvider')?.value || '';
    const api_key = clear ? '' : (document.getElementById('agentMgrApiKey')?.value.trim() || '');
    if (!clear && !api_key) { logToConsole('[Agent] Enter an API key before saving.'); return; }
    try {
        const data = await agentConfigRequest('/api/agent/key', { provider, api_key });
        applyAgentStatus(data);
        logToConsole(`[Agent] API key ${clear ? 'cleared' : 'saved'} for ${provider}.`);
        const input = document.getElementById('agentMgrApiKey');
        if (input) input.value = '';
        await refreshAgentManager();
    } catch (error) { logToConsole(`[Agent] API key update failed: ${error.message}`); }
}

async function agentManagerResetUsage() {
    try {
        const res = await fetch('/api/agent/usage/reset', { method: 'POST', headers: { 'Content-Type': 'application/json' }, body: '{}' });
        const data = await res.json();
        if (!res.ok || data.success === false) throw new Error(data.error || 'Reset failed.');
        agentUsageCache = data;
        renderAgentManager();
        logToConsole('[Agent] Token usage counters reset.');
    } catch (error) { logToConsole(`[Agent] Usage reset failed: ${error.message}`); }
}

async function reindexLumexAgent() {
    const button = event && event.currentTarget;
    if (button) button.disabled = true;
    try {
        const res = await fetch('/api/agent/reindex', { method: 'POST', headers: { 'Content-Type': 'application/json' }, body: '{}' });
        const data = await res.json();
        if (!res.ok || data.success === false) throw new Error(data.error || `Reindex failed (${res.status})`);
        await refreshAgentStatus();
        logToConsole(`[Agent] SDK corpus reindexed · ${data.indexed_chunks || 0} chunks · ${data.retrieval || 'lexical'} retrieval.`);
    } catch (error) {
        logToConsole(`[Agent] Reindex failed: ${error.message}`);
    } finally {
        if (button) button.disabled = false;
    }
}

document.addEventListener('DOMContentLoaded', async () => {
    await refreshAgentStatus();
    await refreshAgentCatalog();
    await fetchDevicePackCatalog();
    renderDevicePackModal();
    setRunTargetMode('emulator');
    loadRunCloudConfig();
    await fetchCloudAuthState().catch(() => null);
    void refreshRunDevices();
    simUpdateControlUi();
    updateEmulatorLayoutIcons();
    initEmulatorZoomObserver();
    applyEmulatorZoom();
    const glass = document.getElementById('simGlass');
    if (glass) glass.style.opacity = String(0.45 + LUMEX_SIM_STATE.brightness / 220);
});
document.addEventListener('keydown', event => {
    if (event.key === 'Escape') closeAgentManager();
});

function agentRequestBody(prompt) {
    const editor = document.getElementById('codeEditor');
    const autoFixInput = document.getElementById('agentAutoFix');
    const agenticInput = document.getElementById('agentAgentic');
    const targetSelect = document.getElementById('targetSelect');
    const diagnostics = window.lumexLastDiagnostics || (Array.isArray(window.lumexDiagnostics)
        ? window.lumexDiagnostics.map(item => `${item.severity}:${item.line}:${item.column}: ${item.message}`).join('\n')
        : '');
    return {
        prompt,
        language: currentLang,
        code: editor ? editor.value : '',
        diagnostics,
        history: agentChatHistory.slice(-8),
        provider: window.lumexAgentProvider || '',
        model: window.lumexAgentModel || '',
        target: targetSelect ? targetSelect.value : 'test',
        auto_fix: autoFixInput ? autoFixInput.checked : true,
        agentic: agenticInput ? agenticInput.checked : true
    };
}

function renderAgentFinal(data, prompt, bubble) {
    const reply = typeof data.reply === 'string' ? data.reply : 'Done.';
    const code = typeof data.suggested_code === 'string' ? data.suggested_code : '';
    const symbols = Array.isArray(data.symbols_used) ? data.symbols_used : [];
    const sources = Array.isArray(data.sources) ? data.sources : [];
    const passages = Array.isArray(data.passages) ? data.passages : [];
    const tools = Array.isArray(data.tool_results) ? data.tool_results : [];
    window.lumexLastSuggestedCode = code;
    agentChatHistory.push({ role: 'user', content: prompt });
    agentChatHistory.push({ role: 'assistant', content: reply });
    if (agentChatHistory.length > 12) agentChatHistory.splice(0, agentChatHistory.length - 12);

    if (typeof window.lumexAgiActionChips === 'function') {
        window.lumexAgiActionChips([
            { label: 'Insert Code', action: () => applySuggestedCode(window.lumexLastSuggestedCode) },
            { label: 'Format (lumex fmt)', action: () => window.lumexFormatDocument?.() },
            { label: 'Compile & Run', action: () => runCompilation() }
        ]);
    }

    const codeBlock = code ? `<pre class="bg-slate-950 p-2 rounded text-[10px] font-mono text-emerald-400 overflow-x-auto"><code>${escapeHtml(code)}</code></pre>` : '';
    const symbolsText = symbols.length ? `Symbols: ${symbols.map(escapeHtml).join(', ')}` : 'No SDK symbols used';
    const sourceText = sources.length
        ? `Grounded in: ${sources.slice(0, 4).map(source => `<span class="text-indigo-300">${escapeHtml(source)}</span>`).join(' · ')}`
        : 'No SDK passages matched';
    const retrievalText = passages.length ? `${String(data.retrieval || 'lexical').toUpperCase()} retrieval · ${data.indexed_chunks || 0} chunks indexed` : '';
    const validation = data.validation && typeof data.validation === 'object' ? data.validation : null;
    const validationText = validation && validation.ran
        ? `SDK compile: ${validation.success === true ? 'PASS' : 'FAIL'} · ${validation.attempts || 1} attempt(s) · ${data.provider_label || data.provider || 'AI'}${data.model ? ` / ${data.model}` : ''}`
        : `Model: ${data.provider_label || data.provider || 'AI'}${data.model ? ` / ${data.model}` : ''}`;
    const toolText = tools.length ? `${tools.length} agentic tool action(s)` : 'No agentic tool actions';
    const autoApplied = Boolean(code && validation && validation.success === true);
    if (autoApplied) applySuggestedCode(code);

    bubble.className = 'bg-slate-800/80 p-2.5 rounded-lg border border-slate-700 mr-4 space-y-2';
    bubble.innerHTML = `
        <div class="font-bold text-indigo-400"><i class="fa-solid fa-robot mr-1"></i> Lumex Coding Agent</div>
        <div class="text-slate-300 whitespace-pre-wrap">${escapeHtml(reply)}</div>${codeBlock}
        <div class="flex items-center justify-between text-[10px]">
            <span class="text-slate-400">${symbolsText}</span>
            ${code ? '<button onclick="applySuggestedCode(window.lumexLastSuggestedCode)" class="bg-indigo-600 hover:bg-indigo-500 text-white px-2.5 py-1 rounded">Insert into Editor</button>' : ''}
        </div>
        <div class="text-[10px] text-slate-500">${sourceText}</div>
        <div class="text-[10px] text-sky-400">${escapeHtml(toolText)}</div>
        ${autoApplied ? '<div class="text-[10px] text-emerald-400">Validated fix auto-applied to editor</div>' : ''}
        <div class="text-[10px] ${validation && validation.success === false ? 'text-rose-400' : 'text-emerald-400'}">${escapeHtml(validationText)}</div>
        ${retrievalText ? `<div class="text-[10px] text-slate-600">${escapeHtml(retrievalText)}</div>` : ''}
        ${validation && validation.success === false && Array.isArray(validation.diagnostics) && validation.diagnostics.length
            ? `<details class="text-[10px] text-slate-500"><summary>SDK diagnostics</summary><pre class="whitespace-pre-wrap text-rose-300 mt-1">${escapeHtml(validation.diagnostics.slice(0, 6).join('\n'))}</pre></details>`
            : ''}
    `;
    const chat = document.getElementById('chatHistory');
    if (chat) chat.scrollTop = chat.scrollHeight;
}

async function sendAgentPromptBuffered(payload, prompt, bubble) {
    const res = await fetch('/api/agent', {
        method: 'POST',
        headers: { 'Content-Type': 'application/json' },
        body: JSON.stringify(payload)
    });
    const data = await res.json();
    if (!res.ok || data.success === false) throw new Error(data.error || `Agent request failed (${res.status})`);
    (data.tool_results || []).forEach(event => window.lumexAgentApplyToolEvent(event));
    renderAgentFinal(data, prompt, bubble);
}

let agentRunActive = false;
let agentRunTimerId = null;
let agentRunStartedAt = 0;

function agentRunElapsed() {
    return ((performance.now() - agentRunStartedAt) / 1000).toFixed(1);
}

function setAgentRunLabel(message) {
    const text = document.getElementById('agiStreamText');
    if (text) text.textContent = message || 'Agent is working…';
}

function beginAgentRun() {
    agentRunActive = true;
    agentRunStartedAt = performance.now();
    const bubble = document.getElementById('agiStreamBubble');
    const timer = document.getElementById('agiStreamTimerLabel');
    const button = document.getElementById('agentSendBtn');
    const icon = document.getElementById('agentSendIcon');
    const input = document.getElementById('agentInput');
    const mic = document.getElementById('micBtn');
    if (bubble) {
        bubble.classList.remove('hidden', 'is-done');
        setAgentRunLabel('Starting agent…');
    }
    if (timer) timer.textContent = '0.0s';
    if (button) {
        button.disabled = true;
        button.classList.add('is-running');
        button.setAttribute('aria-busy', 'true');
        button.title = 'Agent is running…';
    }
    if (icon) {
        icon.classList.remove('fa-paper-plane');
        icon.classList.add('fa-circle-notch', 'fa-spin');
    }
    if (input) input.disabled = true;
    if (mic) mic.disabled = true;
    clearInterval(agentRunTimerId);
    agentRunTimerId = setInterval(() => {
        if (timer) timer.textContent = `${agentRunElapsed()}s`;
    }, 100);
}

function finishAgentRun() {
    clearInterval(agentRunTimerId);
    agentRunTimerId = null;
    agentRunActive = false;
    const bubble = document.getElementById('agiStreamBubble');
    if (bubble) {
        bubble.classList.add('is-done');
        setAgentRunLabel(`Agent finished in ${agentRunElapsed()}s`);
    }
    const button = document.getElementById('agentSendBtn');
    const icon = document.getElementById('agentSendIcon');
    const input = document.getElementById('agentInput');
    const mic = document.getElementById('micBtn');
    if (button) {
        button.disabled = false;
        button.classList.remove('is-running');
        button.removeAttribute('aria-busy');
        button.title = 'Send prompt';
    }
    if (icon) {
        icon.classList.remove('fa-circle-notch', 'fa-spin');
        icon.classList.add('fa-paper-plane');
    }
    if (input) { input.disabled = false; input.focus(); }
    if (mic) mic.disabled = false;
}

async function sendAgentPrompt() {
    if (agentRunActive) return;
    const input = document.getElementById('agentInput');
    const prompt = input.value.trim();
    if (!prompt) return;
    const chat = document.getElementById('chatHistory');
    chat.insertAdjacentHTML('beforeend', `
        <div class="bg-indigo-950/60 p-2.5 rounded-lg border border-indigo-800 ml-4">
            <div class="font-bold text-indigo-300 mb-1"><i class="fa-solid fa-user mr-1"></i> You</div>
            <div class="text-slate-200 whitespace-pre-wrap">${escapeHtml(prompt)}</div>
        </div>
    `);
    const bubble = document.createElement('div');
    bubble.className = 'bg-slate-800/80 p-2.5 rounded-lg border border-indigo-700 mr-4 space-y-1';
    bubble.innerHTML = '<div class="font-bold text-indigo-400"><i class="fa-solid fa-robot mr-1"></i> Lumex Coding Agent</div><div id="agentLiveText" class="text-slate-300 whitespace-pre-wrap"></div><div id="agentLiveTools" class="space-y-1"></div><div id="agentLiveStatus" class="text-[10px] text-slate-500"></div>';
    chat.appendChild(bubble);
    input.value = '';
    chat.scrollTop = chat.scrollHeight;
    const payload = agentRequestBody(prompt);
    beginAgentRun();
    if (typeof window.lumexAgiActionChips === 'function') window.lumexAgiActionChips([]);

    const liveText = bubble.querySelector('#agentLiveText');
    const liveTools = bubble.querySelector('#agentLiveTools');
    const liveStatus = bubble.querySelector('#agentLiveStatus');
    let result = null;
    try {
        const res = await fetch('/api/agent/stream', {
            method: 'POST',
            headers: { 'Content-Type': 'application/json' },
            body: JSON.stringify(payload)
        });
        if (!res.ok || !res.body) throw new Error(dataError(res.status));
        const reader = res.body.getReader();
        const decoder = new TextDecoder();
        let buffer = '';
        while (true) {
            const { done, value } = await reader.read();
            buffer += decoder.decode(value || new Uint8Array(), { stream: !done });
            let boundary;
            while ((boundary = buffer.indexOf('\n\n')) >= 0) {
                const frame = buffer.slice(0, boundary);
                buffer = buffer.slice(boundary + 2);
                const line = frame.split('\n').find(part => part.startsWith('data:'));
                if (!line) continue;
                let event;
                try { event = JSON.parse(line.slice(5).trim()); } catch { continue; }
                if (event.type === 'status') {
                    setAgentRunLabel(event.message || 'Agent is working…');
                    if (liveStatus) liveStatus.textContent = `${agentRunElapsed()}s · ${event.message || ''}`;
                }
                else if (event.type === 'delta' && liveText) {
                    liveText.textContent += event.text || '';
                    chat.scrollTop = chat.scrollHeight;
                } else if (event.type === 'tool' && liveTools) {
                    if (typeof window.lumexAgentApplyToolEvent === 'function') window.lumexAgentApplyToolEvent(event);
                    setAgentRunLabel(`Running ${event.tool || 'agentic tool'}…`);
                    const ok = event.result && event.result.success;
                    liveTools.insertAdjacentHTML('beforeend', `<div class="text-[10px] ${ok ? 'text-emerald-400' : 'text-rose-400'}"><i class="fa-solid ${ok ? 'fa-check' : 'fa-xmark'} mr-1"></i>${escapeHtml(event.result?.message || event.result?.error || event.tool || 'tool')}</div>`);
                    chat.scrollTop = chat.scrollHeight;
                } else if (event.type === 'error') {
                    throw new Error(event.error || 'Agent stream failed.');
                } else if (event.type === 'done') {
                    result = event.payload;
                }
            }
            if (done) break;
        }
        if (!result) throw new Error('Agent stream ended without a response.');
        renderAgentFinal(result, prompt, bubble);
    } catch (error) {
        const rateLimited = /429|rate limit/i.test(String(error.message || ''));
        if (!rateLimited) {
            try {
                bubble.innerHTML = '<div class="text-[10px] text-amber-400">Stream unavailable; finishing with buffered response…</div>';
                await sendAgentPromptBuffered(payload, prompt, bubble);
            } catch (fallbackError) {
                bubble.className = 'text-rose-400 text-xs whitespace-pre-wrap mr-4';
                bubble.textContent = `Agent error: ${fallbackError.message}`;
            }
        } else {
            bubble.className = 'text-rose-400 text-xs mr-4';
            bubble.innerHTML = '<div class="font-bold mb-1">AI provider rate limit (429)</div><div class="text-slate-400">Wait a moment or switch provider/key in the manager.</div>';
        }
        chat.scrollTop = chat.scrollHeight;
    } finally {
        finishAgentRun();
    }
}

function dataError(status) {
    return `Agent stream failed (${status})`;
}

function triggerVoiceInput() {
    const SpeechRecognitionApi = window.SpeechRecognition || window.webkitSpeechRecognition;
    if (!SpeechRecognitionApi) {
        const prompts = [
            "Build a 240Hz UI dashboard with reactive store",
            "Write vector embedding RAG retrieval function",
            "Create a database ORM transaction function in Lumex"
        ];
        const randomPrompt = prompts[Math.floor(Math.random() * prompts.length)];
        document.getElementById('agentInput').value = randomPrompt;
        logToConsole(`[Voice Programming] Speech API unavailable; using sample prompt: "${randomPrompt}"`);
        sendAgentPrompt();
        return;
    }
    const recognition = new SpeechRecognitionApi();
    recognition.lang = currentLang === 'bn' ? 'bn-BD' : currentLang === 'zh' ? 'zh-CN' : 'en-US';
    recognition.interimResults = false;
    recognition.maxAlternatives = 1;
    recognition.onresult = event => {
        const transcript = String(event.results[0][0].transcript || '').trim();
        if (!transcript) return;
        document.getElementById('agentInput').value = transcript;
        logToConsole(`[Voice Programming] Recognized spoken intent: "${transcript}"`);
        sendAgentPrompt();
    };
    recognition.onerror = event => logToConsole(`[Voice Programming] Recognition failed: ${event.error}`);
    recognition.start();
    logToConsole('[Voice Programming] Listening…');
}

