const LUMEX_DEVICE_PROFILES = [
    { id: 'android-phone', category: 'phone', os: 'android', name: 'Android Phone', engine: 'Material / Android', width: 393, height: 851, fold: 0 },
    { id: 'ios-phone', category: 'phone', os: 'ios', name: 'iPhone', engine: 'UIKit / iOS', width: 393, height: 852, fold: 0 },
    { id: 'harmony-phone', category: 'phone', os: 'harmony', name: 'HarmonyOS Phone', engine: 'ArkUI / HarmonyOS', width: 392, height: 848, fold: 0 },
    { id: 'android-dual-fold', category: 'phone', os: 'android', name: 'Android Dual Fold', engine: 'Material / Android Fold', width: 780, height: 744, fold: 2 },
    { id: 'android-triple-fold', category: 'phone', os: 'android', name: 'Android Triple Fold', engine: 'Material / Android Fold', width: 1170, height: 720, fold: 3 },
    { id: 'ios-dual-fold', category: 'phone', os: 'ios', name: 'iPhone Dual Fold', engine: 'UIKit / iOS Fold', width: 780, height: 744, fold: 2 },
    { id: 'ios-triple-fold', category: 'phone', os: 'ios', name: 'iPhone Triple Fold', engine: 'UIKit / iOS Fold', width: 1170, height: 720, fold: 3 },
    { id: 'harmony-dual-fold', category: 'phone', os: 'harmony', name: 'HarmonyOS Dual Fold', engine: 'ArkUI / HarmonyOS Fold', width: 780, height: 744, fold: 2 },
    { id: 'harmony-triple-fold', category: 'phone', os: 'harmony', name: 'HarmonyOS Triple Fold', engine: 'ArkUI / HarmonyOS Fold', width: 1170, height: 720, fold: 3 },
    { id: 'android-tablet', category: 'tablet', os: 'android', name: 'Android Tablet', engine: 'Material / Android Tablet', width: 1280, height: 800, fold: 0 },
    { id: 'ios-tablet', category: 'tablet', os: 'ios', name: 'iPad', engine: 'UIKit / iPadOS', width: 1366, height: 1024, fold: 0 },
    { id: 'harmony-tablet', category: 'tablet', os: 'harmony', name: 'HarmonyOS Tablet', engine: 'ArkUI / HarmonyOS Tablet', width: 1280, height: 800, fold: 0 },
    { id: 'windows-desktop', category: 'desktop', os: 'windows', name: 'Windows Desktop', engine: 'WinUI / Windows', width: 1440, height: 900, fold: 0 },
    { id: 'macos-desktop', category: 'desktop', os: 'macos', name: 'macOS Desktop', engine: 'AppKit / macOS', width: 1440, height: 900, fold: 0 },
    { id: 'linux-desktop', category: 'desktop', os: 'linux', name: 'Linux Desktop', engine: 'GTK / Linux', width: 1440, height: 900, fold: 0 },
    { id: 'harmony-desktop', category: 'desktop', os: 'harmony', name: 'HarmonyOS Desktop', engine: 'ArkUI / HarmonyOS Desktop', width: 1440, height: 900, fold: 0 },
    { id: 'web-chrome', category: 'web', os: 'chrome', name: 'Web · Chrome', engine: 'Chromium / Web', width: 1440, height: 900, fold: 0 },
    { id: 'web-safari', category: 'web', os: 'safari', name: 'Web · Safari', engine: 'WebKit / Web', width: 1440, height: 900, fold: 0 },
    { id: 'web-firefox', category: 'web', os: 'firefox', name: 'Web · Firefox', engine: 'Gecko / Web', width: 1440, height: 900, fold: 0 },
    { id: 'web-edge', category: 'web', os: 'edge', name: 'Web · Edge', engine: 'Chromium / Edge Web', width: 1440, height: 900, fold: 0 },
    { id: 'web-pwa', category: 'web', os: 'pwa', name: 'Web · PWA Window', engine: 'PWA Shell / Web', width: 1280, height: 800, fold: 0 },
    { id: 'embedded-device', category: 'embedded', os: 'embedded', name: 'Embedded / IoT Board', engine: 'Zero-GC / Embedded', width: 480, height: 320, fold: 0 }
];
const LUMEX_SELECTED_DEVICE = { phone: 'android-phone', tablet: 'android-tablet', desktop: 'windows-desktop', web: 'web-chrome', embedded: 'embedded-device' };
const LUMEX_TARGET_PROFILES = {
    'Windows': { category: 'desktop', id: 'windows-desktop' },
    'Linux': { category: 'desktop', id: 'linux-desktop' },
    'macOS': { category: 'desktop', id: 'macos-desktop' },
    'iOS': { category: 'phone', id: 'ios-phone' },
    'Android': { category: 'phone', id: 'android-phone' },
    'Web (WASM)': { category: 'web', id: 'web-chrome' },
    'Embedded/IoT': { category: 'embedded', id: 'embedded-device' },
    'HarmonyOS': { category: 'phone', id: 'harmony-phone' },
    'others': { category: 'embedded', id: 'embedded-device' }
};
const LUMEX_RUN_CLOUD_STORAGE_KEY = 'lumex.runCloud.v1';
const LUMEX_RUN_TARGET_STATE = { mode: 'emulator', virtualDevices: [], physicalDevices: [], selectedSerial: '', cloud: {}, githubToken: '', githubAuth: '', githubAuthState: null, githubRepositories: [], githubDeviceCode: '', githubDeviceUserCode: '', githubPollInterval: 5, githubPollTimer: null, hotspot: null, modal: '', qrStream: null, qrFrame: 0, deviceTab: 'usb' };
const LUMEX_GIT_SYNC_STATE = { active: false, minimal: false };
const LUMEX_CI_PROGRESS = { owner: '', repo: '', workflow: '', ref: '', target: '', operation: '', session: '', runId: '', startedAt: 0, updatedAt: 0, timer: null, pollTimer: null, polling: false, done: false, progress: 0, htmlUrl: '' };
const LUMEX_PACK_STORAGE_KEY = 'lumex.devicePacks.v1';
const LUMEX_PACK_STATE = { catalog: [], installed: {}, registryUrl: '', loading: new Set() };

function formatDevicePackSize(bytes) {
    const value = Number(bytes) || 0;
    return value < 1024 ? `${value} B` : `${(value / 1024).toFixed(1)} KB`;
}

function devicePackProfile(pack) {
    const viewport = pack.viewport || { width: pack.display?.width || 393, height: pack.display?.height || 851 };
    const chrome = pack.chrome || {};
    return {
        id: pack.id,
        category: pack.category || 'phone',
        os: pack.os || 'android',
        name: pack.name || pack.id,
        engine: pack.engine || `${pack.os || 'Lumex'} device profile`,
        width: viewport.width,
        height: viewport.height,
        dpr: pack.display?.dpr || 1,
        refreshHz: pack.display?.refreshHz || 60,
        fold: pack.fold || 0,
        chrome: {
            bezel: chrome.bezel ?? 8,
            radius: chrome.radius ?? 32,
            statusBar: chrome.statusBar ?? 22,
            navBar: chrome.navBar ?? 22,
            cutout: chrome.cutout || null,
            safeArea: chrome.safeArea || null
        },
        hinge: pack.hinge || null,
        vendor: pack.vendor || '',
        pack: true
    };
}

function registerDevicePack(pack) {
    if (!pack?.id) return;
    const profile = devicePackProfile(pack);
    const index = LUMEX_DEVICE_PROFILES.findIndex(item => item.id === profile.id);
    if (index >= 0) LUMEX_DEVICE_PROFILES[index] = profile;
    else LUMEX_DEVICE_PROFILES.push(profile);
}

function unregisterDevicePack(id) {
    const index = LUMEX_DEVICE_PROFILES.findIndex(item => item.id === id);
    if (index < 0) return;
    const [removed] = LUMEX_DEVICE_PROFILES.splice(index, 1);
    if (LUMEX_SELECTED_DEVICE[removed.category] === id) {
        LUMEX_SELECTED_DEVICE[removed.category] = LUMEX_DEVICE_PROFILES.find(item => item.category === removed.category && !item.pack)?.id;
    }
}

function saveInstalledDevicePacks() {
    try {
        localStorage.setItem(LUMEX_PACK_STORAGE_KEY, JSON.stringify({ installed: LUMEX_PACK_STATE.installed, registryUrl: LUMEX_PACK_STATE.registryUrl }));
    } catch (error) {
        logToConsole(`[Device Packs] Local cache unavailable: ${error.message}`);
    }
}

function loadInstalledDevicePacks() {
    try {
        const cached = JSON.parse(localStorage.getItem(LUMEX_PACK_STORAGE_KEY) || '{}');
        LUMEX_PACK_STATE.installed = cached.installed && typeof cached.installed === 'object' ? cached.installed : {};
        LUMEX_PACK_STATE.registryUrl = typeof cached.registryUrl === 'string' ? cached.registryUrl : '';
    } catch {
        LUMEX_PACK_STATE.installed = {};
        LUMEX_PACK_STATE.registryUrl = '';
    }
    Object.values(LUMEX_PACK_STATE.installed).forEach(registerDevicePack);
}

function devicePackUrl(meta) {
    const base = String(LUMEX_PACK_STATE.registryUrl || '').trim().replace(/\/+$/, '');
    const file = meta.file || `${meta.id}.json`;
    return base ? `${base}/${file}` : `/device-packs/${file}`;
}

async function fetchDevicePackCatalog(announce = false) {
    const savedRegistry = LUMEX_PACK_STATE.registryUrl;
    try {
        let data = null;
        const res = await fetch('/api/device-packs/catalog');
        if (res.ok) {
            const payload = await res.json();
            if (payload.success) data = payload;
        }
        if (!data) {
            const staticRes = await fetch('/device-packs/catalog.json', { cache: 'no-store' });
            if (!staticRes.ok) throw new Error(`Catalog unavailable (${staticRes.status})`);
            data = { success: true, ...(await staticRes.json()) };
        }
        LUMEX_PACK_STATE.catalog = Array.isArray(data.packs) ? data.packs : [];
        LUMEX_PACK_STATE.registryUrl = savedRegistry || data.registryUrl || '';
        if (announce) logToConsole(`[Device Packs] Catalog loaded · ${LUMEX_PACK_STATE.catalog.length} profiles · ${LUMEX_PACK_STATE.registryUrl || 'bundled registry'}.`);
    } catch (error) {
        if (announce) logToConsole(`[Device Packs] Catalog load failed: ${error.message}`);
    }
    renderDevicePackModal();
}

function saveDevicePackRegistry() {
    const input = document.getElementById('devicePackRegistry');
    LUMEX_PACK_STATE.registryUrl = String(input?.value || '').trim().replace(/\/+$/, '');
    saveInstalledDevicePacks();
    fetchDevicePackCatalog(true);
}

async function installDevicePack(id, options = {}) {
    if (LUMEX_PACK_STATE.installed[id] && !options.force) return LUMEX_PACK_STATE.installed[id];
    if (LUMEX_PACK_STATE.loading.has(id)) return null;
    const meta = LUMEX_PACK_STATE.catalog.find(item => item.id === id);
    if (!meta && !options.url) throw new Error(`Unknown device pack '${id}'`);
    LUMEX_PACK_STATE.loading.add(id);
    renderDevicePackModal();
    try {
        const res = await fetch(options.url || devicePackUrl(meta), { cache: 'no-store' });
        if (!res.ok) throw new Error(`Download failed (${res.status})`);
        const payload = await res.json();
        const pack = payload.pack || payload;
        if (pack.schema !== 'lumex-device-pack/1') throw new Error('Unsupported device pack schema');
        if (pack.id !== id) throw new Error(`Device pack id mismatch: ${pack.id}`);
        LUMEX_PACK_STATE.installed[id] = pack;
        saveInstalledDevicePacks();
        registerDevicePack(pack);
        logToConsole(`[Device Packs] Installed ${pack.name} · ${formatDevicePackSize(JSON.stringify(pack).length)} cached locally.`);
        return pack;
    } finally {
        LUMEX_PACK_STATE.loading.delete(id);
        renderDevicePackModal();
        refreshDeviceProfileSelect();
    }
}

function uninstallDevicePack(id) {
    const pack = LUMEX_PACK_STATE.installed[id];
    if (!pack) return;
    const wasActive = currentEmulatorProfile().id === id;
    delete LUMEX_PACK_STATE.installed[id];
    unregisterDevicePack(id);
    saveInstalledDevicePacks();
    if (wasActive) {
        const fallback = LUMEX_DEVICE_PROFILES.find(item => item.category === 'phone' && !item.pack);
        if (fallback) loadDeviceProfile(fallback.id);
    }
    refreshDeviceProfileSelect();
    renderDevicePackModal();
    logToConsole(`[Device Packs] Removed ${pack.name} from local cache.`);
}

function openDevicePackModal() {
    const modal = document.getElementById('devicePackModal');
    if (!modal) return;
    modal.classList.add('open');
    const input = document.getElementById('devicePackRegistry');
    if (input) input.value = LUMEX_PACK_STATE.registryUrl;
    renderDevicePackModal();
    fetchDevicePackCatalog();
}

function renderDevicePackModal() {
    const list = document.getElementById('devicePackList');
    if (!list) return;
    if (!LUMEX_PACK_STATE.catalog.length) {
        list.innerHTML = '<div class="text-[11px] text-slate-500">No device packs in registry.</div>';
        return;
    }
    list.innerHTML = LUMEX_PACK_STATE.catalog.map(meta => {
        const installed = Boolean(LUMEX_PACK_STATE.installed[meta.id]);
        const loading = LUMEX_PACK_STATE.loading.has(meta.id);
        const badge = installed ? '<span class="text-emerald-400">Installed</span>' : loading ? '<span class="text-amber-400"><i class="fa-solid fa-spinner fa-spin mr-1"></i>Downloading…</span>' : '<span class="text-slate-500">On demand</span>';
        const details = `${meta.viewport?.width || '?'}×${meta.viewport?.height || '?'} · @${meta.dpr || 1}x · ${meta.refreshHz || 60}Hz${meta.fold ? ` · ${meta.fold}-fold` : ''} · ~${formatDevicePackSize(meta.sizeBytes)}`;
        const actions = installed
            ? `<button type="button" onclick="loadDeviceProfile('${meta.id}'); document.getElementById('devicePackModal').classList.remove('open')" class="bg-indigo-700 hover:bg-indigo-600 text-white rounded px-2 py-1 text-[10px]">Use</button><button type="button" onclick="uninstallDevicePack('${meta.id}')" class="bg-slate-800 hover:bg-rose-900 text-slate-300 rounded px-2 py-1 text-[10px]">Remove</button>`
            : `<button type="button" ${loading ? 'disabled' : ''} onclick="installDevicePack('${meta.id}')" class="bg-indigo-700 hover:bg-indigo-600 disabled:opacity-50 text-white rounded px-2 py-1 text-[10px]">Download & install</button>`;
        return `<div class="flex items-center gap-3 rounded-lg border border-slate-700 bg-slate-900 p-2">
            <div class="min-w-0 flex-1">
                <div class="text-[11px] font-semibold text-slate-200">${escapeHtml(meta.name || meta.id)} <span class="ml-1 text-[9px] font-normal text-indigo-400">${escapeHtml(meta.group || meta.category || '')}</span></div>
                <div class="emu-frame-meta text-[10px] text-slate-500">${escapeHtml(details)}</div>
            </div>
            <div class="text-[10px] shrink-0">${badge}</div>
            <div class="flex gap-1 shrink-0">${actions}</div>
        </div>`;
    }).join('');
}

function refreshDeviceProfileSelect() {
    const select = document.getElementById('deviceProfileSelect');
    if (!select) return;
    const profiles = populateDeviceSelect(currentEmulatorProfile().category);
    const active = currentEmulatorProfile();
    if (profiles.some(item => item.id === active.id)) select.value = active.id;
}

loadInstalledDevicePacks();

