const LUMEX_SDK_MANAGER_STATE = { platform: 'android', data: null, pollTimer: null, tickTimer: null };
const LUMEX_VDEVICE_FALLBACK = [
    { id: 'android', label: 'Android' },
    { id: 'ios', label: 'iOS' },
    { id: 'macos', label: 'macOS' },
    { id: 'windows', label: 'Windows' },
    { id: 'linux', label: 'Linux' },
    { id: 'harmonyos', label: 'HarmonyOS' },
    { id: 'embedded', label: 'Embedded / IoT' }
];
function vdevValue(id) {
    return document.getElementById(id)?.value.trim() || '';
}

async function vdevPost(route, body = {}) {
    const result = await androidAvdApi(route, 'POST', body);
    if (!result.success) throw new Error(result.error || 'Virtual device manager request failed');
    return result;
}

function sdkManagerOpen() {
    const modal = document.getElementById('sdkManagerModal');
    if (!modal) return;
    modal.classList.add('open');
    void sdkManagerLoad(true);
    sdkManagerStartPolling();
}

function sdkManagerClose() {
    document.getElementById('sdkManagerModal')?.classList.remove('open');
    if (LUMEX_SDK_MANAGER_STATE.pollTimer) clearTimeout(LUMEX_SDK_MANAGER_STATE.pollTimer);
    if (LUMEX_SDK_MANAGER_STATE.tickTimer) clearInterval(LUMEX_SDK_MANAGER_STATE.tickTimer);
    LUMEX_SDK_MANAGER_STATE.pollTimer = null;
    LUMEX_SDK_MANAGER_STATE.tickTimer = null;
}

function sdkManagerStartPolling() {
    if (LUMEX_SDK_MANAGER_STATE.pollTimer) clearTimeout(LUMEX_SDK_MANAGER_STATE.pollTimer);
    if (LUMEX_SDK_MANAGER_STATE.tickTimer) clearInterval(LUMEX_SDK_MANAGER_STATE.tickTimer);
    const poll = async () => {
        if (!document.getElementById('sdkManagerModal')?.classList.contains('open')) return;
        const jobs = LUMEX_SDK_MANAGER_STATE.data?.jobs || [];
        if (!jobs.some(job => ['queued', 'downloading', 'cancelling'].includes(job.status))) return;
        await sdkManagerLoad(false);
        if (document.getElementById('sdkManagerModal')?.classList.contains('open')) {
            LUMEX_SDK_MANAGER_STATE.pollTimer = setTimeout(poll, 1500);
        }
    };
    LUMEX_SDK_MANAGER_STATE.tickTimer = setInterval(() => {
        if (!document.getElementById('sdkManagerModal')?.classList.contains('open')) return;
        const data = LUMEX_SDK_MANAGER_STATE.data;
        if (!data) return;
        vdevRenderTable(data);
        vdevRenderJobs(data.jobs || []);
    }, 1000);
    LUMEX_SDK_MANAGER_STATE.pollTimer = setTimeout(poll, 1500);
}

function sdkManagerSetError(message) {
    const summary = document.getElementById('vdevSummary');
    if (summary) summary.innerHTML = `<span class="text-rose-300">${escapeHtml(String(message))}</span>`;
}

function vdevSelectTab(platform) {
    LUMEX_SDK_MANAGER_STATE.platform = platform;
    void sdkManagerLoad(false);
}

async function sdkManagerLoad(refresh = false) {
    try {
        if (refresh) {
            try {
                await vdevPost('/api/vdevices/catalog/refresh', { force: true });
            } catch (error) {
                showEmulatorStatus('Virtual Device Manager', error.message, 'info');
            }
        }
        const data = await vdevPost('/api/vdevices/status', { platform: LUMEX_SDK_MANAGER_STATE.platform });
        LUMEX_SDK_MANAGER_STATE.data = data;
        sdkManagerRender(data);
        sdkManagerStartPolling();
    } catch (error) {
        sdkManagerSetError(error.message || String(error));
    }
}

function sdkManagerRender(data) {
    const platforms = [
        { id: 'all', label: 'All platforms', note: 'Every platform in one table; actions use each row\'s own platform.' },
        ...(data.platforms?.length ? data.platforms : LUMEX_VDEVICE_FALLBACK)
    ];
    const tabs = document.getElementById('vdevTabs');
    if (tabs) {
        tabs.innerHTML = platforms.map(platform => {
            const active = platform.id === LUMEX_SDK_MANAGER_STATE.platform;
            return `<button type="button" onclick="vdevSelectTab(${escapeAttr(platform.id)})" class="rounded px-2 py-1 text-[10px] ${active ? 'bg-indigo-700 text-white' : 'bg-slate-800 text-slate-300 hover:bg-slate-700'}">${escapeHtml(platform.label || platform.id)}</button>`;
        }).join('');
    }
    const active = platforms.find(platform => platform.id === LUMEX_SDK_MANAGER_STATE.platform);
    const note = document.getElementById('vdevPlatformNote');
    if (note) note.textContent = active?.note || '';
    const summary = document.getElementById('vdevSummary');
    if (summary) {
        const bytes = Number(data.max_download_bytes || 0);
        const feeds = data.catalog_sources?.android;
        const source = Array.isArray(feeds)
            ? `${feeds.length} official Android sys-img feeds · ${feeds[0] || ''}`
            : feeds || 'official Android sys-img feeds';
        const fetched = data.catalog_sources?.fetched ? 'cached online catalog' : 'online catalog not refreshed yet';
        summary.innerHTML = `<div class="grid grid-cols-1 md:grid-cols-3 gap-1">
            <div><span class="text-slate-500">Storage:</span> ${escapeHtml(String(data.storage || 'not configured'))}</div>
            <div><span class="text-slate-500">Images:</span> ${(data.images || []).length} · <span class="text-slate-500">Devices:</span> ${(data.devices || []).length}</div>
            <div><span class="text-slate-500">Max artifact:</span> ${bytes ? `${Math.round(bytes / (1024 * 1024 * 1024))} GiB` : '—'} · <span class="text-slate-500">Vendor CLIs:</span> none</div>
            <div><span class="text-slate-500">Host CPU:</span> ${escapeHtml(String(data.host_arch || 'unknown'))} · <span class="text-slate-500">Image ABI:</span> ${escapeHtml(String(data.host_abi || 'auto'))}</div>
            <div class="md:col-span-3 text-[9px]"><span class="text-slate-500">Source:</span> ${escapeHtml(String(source))} · ${escapeHtml(fetched)}</div>
        </div>`;
    }
    vdevRenderTable(data);
    vdevRenderJobs(data.jobs || []);
}

function vdevDuration(seconds) {
    const total = Math.max(0, Math.floor(Number(seconds) || 0));
    if (total < 60) return `${total}s`;
    const minutes = Math.floor(total / 60);
    const rest = total % 60;
    if (minutes < 60) return `${minutes}m ${rest}s`;
    return `${Math.floor(minutes / 60)}h ${minutes % 60}m`;
}

function vdevApiVersion(source) {
    if (source?.api_version) return String(source.api_version);
    const match = String(source?.name || '').match(/system-images;android-(\d+);/);
    if (match) return match[1];
    return source?.version ? String(source.version) : '—';
}

function vdevOsVersion(source) {
    if (source?.os_version) return String(source.os_version);
    const api = vdevApiVersion(source);
    const map = {
        '36': 'Android 16', '35': 'Android 15', '34': 'Android 14',
        '33': 'Android 13', '32': 'Android 12L', '31': 'Android 12',
        '30': 'Android 11', '29': 'Android 10', '28': 'Android 9',
        '27': 'Android 8.1', '26': 'Android 8', '25': 'Android 7.1',
        '24': 'Android 7', '23': 'Android 6', '22': 'Android 5.1',
        '21': 'Android 5'
    };
    return map[api] || (api === '—' ? '—' : `API ${api}`);
}

function vdevDisplayName(image) {
    const parts = String(image?.name || image?.id || '').split(';');
    if (parts.length >= 4) {
        return `android-${parts[1].replace('android-', '')}-${parts[2]}-${parts[3]}`;
    }
    return String(image?.name || image?.id || 'device').replace(/[^a-zA-Z0-9_-]+/g, '_');
}

function vdevProgressCell(job, image) {
    const active = ['queued', 'downloading', 'cancelling'].includes(job?.status);
    const progress = Math.max(0, Math.min(100, Number(job?.progress || 0)));
    if (job) {
        const started = Number(job.started_at || 0) * 1000;
        const elapsed = started ? Math.max(0, (Date.now() - started) / 1000) : 0;
        const remaining = active && progress > 0 ? elapsed * (100 - progress) / progress : 0;
        const label = active
            ? `${progress.toFixed(0)}% · ${vdevDuration(elapsed)} elapsed · ~${vdevDuration(remaining)} left`
            : job.status === 'complete'
                ? `100% · ready`
                : `Failed · ${progress.toFixed(0)}%`;
        return `<div class="text-[9px] ${active ? 'text-amber-300' : job.status === 'complete' ? 'text-emerald-300' : 'text-rose-300'}">${escapeHtml(label)}</div>
            <div class="h-1 mt-1 bg-slate-800 rounded"><div class="h-1 ${active ? 'bg-amber-500' : job.status === 'complete' ? 'bg-emerald-500' : 'bg-rose-500'} rounded" style="width:${progress}%"></div></div>`;
    }
    if (image?.path) return '<div class="text-[9px] text-emerald-300">Installed · ready</div>';
    if (!image?.url) return '<div class="text-[9px] text-indigo-300">Version catalog · import URL</div>';
    return '<div class="text-[9px] text-slate-500">Not downloaded</div>';
}

function vdevRenderTable(data) {
    const body = document.getElementById('vdevTableBody');
    if (!body) return;
    const images = data.images || [];
    const devices = data.devices || [];
    const jobs = data.jobs || [];
    const rows = [];
    devices.forEach(device => {
        const image = {
            id: device.image_id,
            platform: device.platform,
            name: device.image_name || device.name,
            path: device.image_path || 'installed',
            api_version: device.api_version,
            os_version: device.os_version,
            version: device.api_version
        };
        rows.push({ image, device });
    });
    images.forEach(image => {
        if (!devices.some(device => device.image_id === image.id)) rows.push({ image, device: null });
    });

    if (!rows.length) {
        body.innerHTML = '<tr><td colspan="6" class="px-2 py-3 text-center text-slate-500">No real images yet. Refresh the catalog or register a licensed bundle/URL.</td></tr>';
        return;
    }
    body.innerHTML = rows.map(({ image, device }) => {
        const job = jobs.find(item => item.image_id === image.id) || null;
        const rowPlatform = image.platform || device?.platform || LUMEX_SDK_MANAGER_STATE.platform;
        const activeJob = ['queued', 'downloading', 'cancelling'].includes(job?.status);
        const actions = [];
        if (device) {
            const useLabel = rowPlatform === 'android' ? 'Boot' : 'Use';
            const useAction = rowPlatform === 'android' ? 'vdevBootAndroidDevice' : 'vdevUseDevice';
            actions.push(`<button type="button" onclick="${useAction}(${escapeAttr(device.name)}, ${escapeAttr(rowPlatform)})" class="bg-indigo-700 hover:bg-indigo-600 text-white rounded px-2 py-1">${useLabel}</button>`);
            actions.push(`<button type="button" onclick="vdevDeleteDevice(${escapeAttr(device.name)}, ${escapeAttr(rowPlatform)})" class="bg-slate-800 hover:bg-rose-900 text-slate-200 rounded px-2 py-1">Delete</button>`);
        } else if (image.path) {
            actions.push(`<button type="button" onclick="vdevInstallDownloaded(${escapeAttr(image.id)})" class="bg-emerald-700 hover:bg-emerald-600 text-white rounded px-2 py-1">Install</button>`);
            actions.push(`<button type="button" onclick="vdevRemoveImage(${escapeAttr(image.id)})" class="bg-slate-800 hover:bg-rose-900 text-slate-200 rounded px-2 py-1">Remove</button>`);
        } else if (activeJob) {
            actions.push(`<button type="button" onclick="vdevCancelJob(${escapeAttr(job.id)})" class="bg-slate-800 hover:bg-rose-900 text-slate-200 rounded px-2 py-1">Cancel</button>`);
        } else if (image.url) {
            actions.push(`<button type="button" onclick="vdevInstallImage(${escapeAttr(image.id)})" class="bg-emerald-700 hover:bg-emerald-600 text-white rounded px-2 py-1">Download</button>`);
            actions.push(`<button type="button" onclick="vdevRemoveImage(${escapeAttr(image.id)})" class="bg-slate-800 hover:bg-rose-900 text-slate-200 rounded px-2 py-1">Remove</button>`);
        } else {
            actions.push(`<button type="button" onclick="vdevInstallLicensed(${escapeAttr(image.id)})" class="bg-indigo-700 hover:bg-indigo-600 text-white rounded px-2 py-1">Import URL</button>`);
            actions.push(`<button type="button" onclick="vdevRemoveImage(${escapeAttr(image.id)})" class="bg-slate-800 hover:bg-rose-900 text-slate-200 rounded px-2 py-1">Remove</button>`);
        }
        const status = device
            ? `<button type="button" onclick="vdevSetActive(${escapeAttr(device.name)}, ${escapeAttr(rowPlatform)}, ${!device.active})" class="rounded px-2 py-1 ${device.active ? 'bg-emerald-800 text-emerald-100' : 'bg-slate-800 text-slate-400'}">${device.active ? 'Active' : 'Inactive'}</button>`
            : '<span class="text-slate-500">Not installed</span>';
        return `<tr class="odd:bg-slate-900 even:bg-slate-950/60">
            <td class="px-2 py-1.5">
                <div class="font-semibold text-slate-200">${escapeHtml(vdevDisplayName(image))}</div>
                <div class="text-[9px] text-slate-500">${escapeHtml(String(rowPlatform))} · ${escapeHtml(String(image.arch || device?.profile || 'universal'))}</div>
            </td>
            <td class="px-2 py-1.5 text-slate-300">${escapeHtml(vdevApiVersion(image))}</td>
            <td class="px-2 py-1.5 text-slate-300">${escapeHtml(vdevOsVersion(image))}</td>
            <td class="px-2 py-1.5">${vdevProgressCell(job, image)}</td>
            <td class="px-2 py-1.5"><div class="flex flex-wrap gap-1">${actions.join('')}</div></td>
            <td class="px-2 py-1.5">${status}</td>
        </tr>`;
    }).join('');
}

function vdevRenderJobs(jobs) {
    const list = document.getElementById('vdevJobList');
    if (!list) return;
    if (!jobs.length) {
        list.innerHTML = '<div class="text-[10px] text-slate-500">No download jobs yet.</div>';
        return;
    }
    list.innerHTML = jobs.map(job => {
        const active = ['queued', 'downloading', 'cancelling'].includes(job.status);
        const progress = Math.max(0, Math.min(100, Number(job.progress || 0)));
        const started = Number(job.started_at || 0) * 1000;
        const elapsed = started ? Math.max(0, (Date.now() - started) / 1000) : 0;
        const remaining = active && progress > 0 ? elapsed * (100 - progress) / progress : 0;
        const tone = job.status === 'failed' ? 'text-rose-300' : job.status === 'complete' ? 'text-emerald-300' : 'text-amber-300';
        const timer = active || job.status === 'complete'
            ? ` · ${vdevDuration(elapsed)}${active ? ` · ~${vdevDuration(remaining)} left` : ''}`
            : '';
        const lastLog = job.log?.length ? job.log[job.log.length - 1] : '';
        return `<div class="rounded-lg border border-slate-700 bg-slate-900 p-2 text-[10px]">
            <div class="flex items-center justify-between gap-2">
                <span class="font-semibold text-slate-200">${escapeHtml(String(job.name || job.image_id))}</span>
                <span class="${tone}">${escapeHtml(String(job.status))} · ${progress.toFixed(0)}%${escapeHtml(timer)}</span>
            </div>
            <div class="h-1 my-1 bg-slate-800 rounded"><div class="h-1 bg-indigo-500 rounded" style="width:${progress}%"></div></div>
            ${lastLog ? `<div class="text-slate-500">${escapeHtml(String(lastLog))}</div>` : ''}
            ${job.error ? `<div class="text-rose-300">${escapeHtml(String(job.error))}</div>` : ''}
            ${active ? `<button type="button" onclick="vdevCancelJob(${escapeAttr(job.id)})" class="mt-1 bg-slate-800 hover:bg-rose-900 text-slate-200 rounded px-2 py-0.5">Cancel</button>` : ''}
        </div>`;
    }).join('');
}

function sdkManagerReportError(error) {
    const message = error?.message || String(error);
    sdkManagerSetError(message);
    showEmulatorStatus('Virtual Device Manager', message, 'error');
}

async function vdevRefreshCatalog() {
    await sdkManagerLoad(true);
}

async function vdevRegisterImage() {
    if (LUMEX_SDK_MANAGER_STATE.platform === 'all') {
        showEmulatorStatus('Virtual Device Manager', 'Select a platform tab before registering an image.', 'error');
        return;
    }
    const name = vdevValue('vdevImageName');
    const path = vdevValue('vdevImagePath');
    const url = vdevValue('vdevImageUrl');
    if (!name || (!path && !url)) {
        showEmulatorStatus('Virtual Device Manager', 'Enter an image name and a licensed bundle path or download URL.', 'error');
        return;
    }
    const body = {
        platform: LUMEX_SDK_MANAGER_STATE.platform,
        name,
        version: vdevValue('vdevImageVersion'),
        arch: vdevValue('vdevImageArch'),
        sha256: vdevValue('vdevImageSha'),
        path,
        url
    };
    try {
        await vdevPost('/api/vdevices/images/register', body);
        showEmulatorStatus('Virtual Device Manager', `Registered image ${name}.`, 'success');
        await sdkManagerLoad(false);
    } catch (error) {
        sdkManagerReportError(error);
    }
}

async function vdevInstallUrl() {
    if (LUMEX_SDK_MANAGER_STATE.platform === 'all') {
        showEmulatorStatus('Virtual Device Manager', 'Select a platform tab before adding a download URL.', 'error');
        return;
    }
    const name = vdevValue('vdevImageName');
    const url = vdevValue('vdevImageUrl');
    if (!name || !url) {
        showEmulatorStatus('Virtual Device Manager', 'Enter an image name and download URL.', 'error');
        return;
    }
    try {
        await vdevPost('/api/vdevices/images/install', {
            platform: LUMEX_SDK_MANAGER_STATE.platform,
            name,
            version: vdevValue('vdevImageVersion'),
            arch: vdevValue('vdevImageArch'),
            sha256: vdevValue('vdevImageSha'),
            url
        });
        showEmulatorStatus('Virtual Device Manager', `Downloading ${name}; track progress below.`);
        await sdkManagerLoad(false);
    } catch (error) {
        sdkManagerReportError(error);
    }
}

async function vdevInstallLicensed(id) {
    const url = prompt('Paste a licensed image URL for this version:');
    if (!url || !url.trim()) return;
    try {
        await vdevPost('/api/vdevices/images/install', { id, url: url.trim() });
        showEmulatorStatus('Virtual Device Manager', 'Licensed download started; track progress below.');
        await sdkManagerLoad(false);
    } catch (error) {
        sdkManagerReportError(error);
    }
}

async function vdevInstallImage(id) {
    try {
        await vdevPost('/api/vdevices/images/install', { id });
        showEmulatorStatus('Virtual Device Manager', 'Download started; track progress below.');
        await sdkManagerLoad(false);
    } catch (error) {
        sdkManagerReportError(error);
    }
}

async function vdevInstallDownloaded(id) {
    const image = (LUMEX_SDK_MANAGER_STATE.data?.images || []).find(item => item.id === id);
    if (!image) {
        showEmulatorStatus('Virtual Device Manager', 'Image not found in catalog.', 'error');
        return;
    }
    const name = vdevDisplayName(image);
    const platform = image.platform || LUMEX_SDK_MANAGER_STATE.platform;
    const profile = String(image.name || '').split(';')[2] || image.arch || 'phone';
    try {
        await vdevPost('/api/vdevices/create', {
            platform,
            image_id: id,
            name,
            profile
        });
        showEmulatorStatus('Virtual Device Manager', `Installed ${name}. Opening real device viewport.`, 'success');
        await sdkManagerLoad(false);
        vdevUseDevice(name, platform);
    } catch (error) {
        sdkManagerReportError(error);
    }
}

async function vdevSetActive(name, platform, active) {
    try {
        await vdevPost('/api/vdevices/set-active', {
            platform,
            name,
            active: Boolean(active)
        });
        showEmulatorStatus('Virtual Device Manager', `${name} is now ${active ? 'active' : 'inactive'}.`, 'success');
        await sdkManagerLoad(false);
        if (active) vdevUseDevice(name, platform);
    } catch (error) {
        sdkManagerReportError(error);
    }
}

async function vdevCancelJob(id) {
    try {
        await vdevPost('/api/vdevices/cancel', { id });
        await sdkManagerLoad(false);
    } catch (error) {
        sdkManagerReportError(error);
    }
}

async function vdevRemoveImage(id) {
    if (!window.confirm('Remove this image and its virtual devices? Local artifact files are kept.')) return;
    try {
        await vdevPost('/api/vdevices/images/remove', { id });
        await sdkManagerLoad(false);
    } catch (error) {
        sdkManagerReportError(error);
    }
}

async function vdevDeleteDevice(name, platform) {
    if (!window.confirm(`Delete virtual device "${name}"?`)) return;
    try {
        await vdevPost('/api/vdevices/delete', { platform: platform || LUMEX_SDK_MANAGER_STATE.platform, name });
        await sdkManagerLoad(false);
    } catch (error) {
        sdkManagerReportError(error);
    }
}

function vdevUseDevice(name, platform) {
    const device = (LUMEX_SDK_MANAGER_STATE.data?.devices || []).find(item => item.name === name);
    if (!device) {
        if (typeof loadDeviceProfile === 'function') loadDeviceProfile(name);
        return;
    }
    if (platform === 'android') {
        void vdevBootAndroidDevice(name, platform);
        return;
    }
    stopAndroidAvdPolling();
    LUMEX_ANDROID_STATE.enabled = false;
    const os = device.os || (platform === 'ios' ? 'ios' : platform === 'harmonyos' ? 'harmony' : platform === 'embedded' ? 'embedded' : platform);
    const category = device.category || (platform === 'windows' || platform === 'macos' || platform === 'linux' ? 'desktop' : platform === 'embedded' ? 'embedded' : 'phone');
    const profile = {
        id: `vdev-${device.id}`,
        category,
        os,
        name: device.name,
        engine: `${device.image_name || 'Licensed image'} · ${platform}`,
        width: device.width || 393,
        height: device.height || 851,
        dpr: device.dpr || 1,
        refreshHz: device.refresh_hz || 60,
        fold: 0,
        pack: true,
        chrome: { bezel: 8, radius: 32, statusBar: 22, navBar: 22, cutout: null, safeArea: null },
        virtualDevice: true
    };
    const existing = LUMEX_DEVICE_PROFILES.findIndex(item => item.id === profile.id);
    if (existing >= 0) LUMEX_DEVICE_PROFILES[existing] = profile;
    else LUMEX_DEVICE_PROFILES.push(profile);
    LUMEX_SELECTED_DEVICE[category] = profile.id;
    if (platform === 'android') LUMEX_ANDROID_STATE.avd = name;
    sdkManagerClose();
    document.getElementById('simDeviceShell')?.classList.add('is-real-device');
    document.getElementById('emuScreen')?.classList.add('real-android-active');
    document.getElementById('emuAndroidCanvas')?.classList.add('hidden');
    const rustCanvas = document.getElementById('emuRustCanvas');
    rustCanvas?.classList.remove('hidden');
    LUMEX_RUST_EMU_STATE.enabled = true;
    document.getElementById('emuRustBtn')?.classList.add('is-active');
    applyDeviceProfile(profile.id);
    const frame = document.getElementById('emulatorDeviceFrame');
    if (frame) {
        frame.dataset.vdevice = device.id;
        frame.dataset.vdeviceImage = device.image_name || '';
    }
    void requestRustEmulatorFrame('/api/emulator/frame', {}, `Rust device UI · ${name}`);
    showEmulatorStatus(String(platform).toUpperCase(), `Using SDK Manager device ${name} · ${device.image_name || 'licensed image'}. Rust viewport active.`);
}

function activateAndroidAvdViewport(device, avd, image, booted) {
    LUMEX_ANDROID_STATE.enabled = true;
    LUMEX_ANDROID_STATE.avd = avd || device.name;
    LUMEX_ANDROID_STATE.running = true;
    LUMEX_ANDROID_STATE.booted = !!booted;
    LUMEX_RUST_EMU_STATE.enabled = false;
    sdkManagerClose();
    document.getElementById('simDeviceShell')?.classList.add('is-real-device');
    document.getElementById('emuScreen')?.classList.add('real-android-active');
    document.getElementById('emuRustCanvas')?.classList.add('hidden');
    document.getElementById('emuRustBtn')?.classList.remove('is-active');
    document.getElementById('emuAndroidBtn')?.classList.add('is-active');
    document.getElementById('emuAndroidCanvas')?.classList.remove('hidden');
    const profile = {
        id: `vdev-${device.id}`,
        category: device.category || 'phone',
        os: 'android',
        name: device.name,
        engine: `${device.image_name || image || 'Android image'} · Android AVD`,
        width: device.width || 393,
        height: device.height || 851,
        dpr: device.dpr || 1,
        refreshHz: device.refresh_hz || 60,
        fold: 0,
        pack: true,
        chrome: { bezel: 8, radius: 32, statusBar: 0, navBar: 0, cutout: null, safeArea: null },
        virtualDevice: true
    };
    const existing = LUMEX_DEVICE_PROFILES.findIndex(item => item.id === profile.id);
    if (existing >= 0) LUMEX_DEVICE_PROFILES[existing] = profile;
    else LUMEX_DEVICE_PROFILES.push(profile);
    applyDeviceProfile(profile.id);
    const frame = document.getElementById('emulatorDeviceFrame');
    if (frame) {
        frame.dataset.vdevice = device.id;
        frame.dataset.vdeviceImage = device.image_name || image || '';
    }
    setAndroidAvdStatus(booted ? 'Android AVD live' : 'Booting Android AVD', avd || device.name);
    showEmulatorStatus('Android AVD', `${avd || device.name} is ${booted ? 'running' : 'booting'} from the SDK Manager image.`, 'success');
    startAndroidAvdPolling();
}

async function adoptRunningAndroidAvd() {
    if (LUMEX_ANDROID_STATE.enabled) return;
    try {
        const status = await androidAvdApi('/api/android/status');
        if (!status.running) return;
        const devices = LUMEX_SDK_MANAGER_STATE.data?.devices || [];
        const device = devices.find(item => item.platform === 'android' && item.active)
            || devices.find(item => item.platform === 'android')
            || {
                id: 'active-android',
                name: status.active_avd || 'Android AVD',
                image_name: '',
                category: 'phone',
                platform: 'android',
                width: 393,
                height: 851,
                dpr: 1,
                refresh_hz: 60
            };
        activateAndroidAvdViewport(device, status.active_avd || device.name, device.image_name || '', status.boot_completed);
    } catch (error) {
        setAndroidAvdStatus('AVD bridge offline', error.message, true);
    }
}

async function vdevBootAndroidDevice(name, platform) {
    const device = (LUMEX_SDK_MANAGER_STATE.data?.devices || []).find(item => item.name === name);
    if (!device) {
        showEmulatorStatus('Android AVD', `Device "${name}" is not installed in SDK Manager.`, 'error');
        return;
    }
    setAndroidAvdStatus('Preparing Android AVD', device.name || name);
    try {
        const current = await androidAvdApi('/api/android/status');
        const result = current.running
            ? { success: true, avd: current.active_avd || name, image: device.image_name || '', booted: !!current.boot_completed }
            : await androidAvdApi('/api/android/boot-device', 'POST', {
                name,
                platform: platform || device.platform || 'android'
            });
        if (!result.success) throw new Error(result.error || 'Could not boot the Android virtual device.');
        const avd = result.avd || LUMEX_ANDROID_STATE.avd;
        activateAndroidAvdViewport(device, avd, result.image, result.booted);
    } catch (error) {
        setAndroidAvdStatus('Boot failed', error.message, true);
        showEmulatorStatus('Android AVD', error.message, 'error');
    }
}

function setAndroidAvdStatus(text, detail = '', error = false) {
    const panel = document.getElementById('emuAndroidStatus');
    const label = document.getElementById('emuAndroidStatusText');
    if (label) label.textContent = detail ? `${text} · ${detail}` : text;
    panel?.classList.toggle('error', !!error);
    panel?.classList.remove('hidden');
}

function hideAndroidAvdStatus() {
    document.getElementById('emuAndroidStatus')?.classList.add('hidden');
}

function paintAndroidAvdFrame(data) {
    const canvas = document.getElementById('emuAndroidCanvas');
    if (!canvas || !data?.png_base64) return;
    const image = new Image();
    image.onload = () => {
        if (!LUMEX_ANDROID_STATE.enabled) return;
        canvas.width = image.naturalWidth || data.width_px || 1080;
        canvas.height = image.naturalHeight || data.height_px || 2400;
        const context = canvas.getContext('2d');
        if (context) context.drawImage(image, 0, 0, canvas.width, canvas.height);
    };
    image.src = `data:image/png;base64,${data.png_base64}`;
}

function androidAvdPoint(event) {
    const canvas = document.getElementById('emuAndroidCanvas');
    if (!canvas || !canvas.width || !canvas.height) return null;
    const rect = canvas.getBoundingClientRect();
    if (!rect.width || !rect.height) return null;
    return {
        x: Math.max(0, Math.min(canvas.width - 1, Math.floor((event.clientX - rect.left) * canvas.width / rect.width))),
        y: Math.max(0, Math.min(canvas.height - 1, Math.floor((event.clientY - rect.top) * canvas.height / rect.height)))
    };
}

async function sendAndroidAvdInput(kind, extra = {}) {
    if (!LUMEX_ANDROID_STATE.booted) return;
    try {
        const result = await androidAvdApi('/api/android/input', 'POST', { kind, ...extra });
        if (!result.success) setAndroidAvdStatus('Input failed', result.error || 'ADB rejected the command.', true);
    } catch (error) {
        setAndroidAvdStatus('Input failed', error.message, true);
    }
}

async function refreshAndroidAvdStatus() {
    if (!LUMEX_ANDROID_STATE.enabled) return;
    try {
        const status = await androidAvdApi('/api/android/status');
        LUMEX_ANDROID_STATE.running = !!status.running;
        LUMEX_ANDROID_STATE.booted = !!status.boot_completed;
        LUMEX_ANDROID_STATE.serial = status.serial || '';
        if (status.active_avd) LUMEX_ANDROID_STATE.avd = status.active_avd;
        if (status.error) setAndroidAvdStatus('AVD warning', status.error, true);
        if (LUMEX_ANDROID_STATE.booted) {
            const frame = await androidAvdApi('/api/android/frame', 'POST', { avd: LUMEX_ANDROID_STATE.avd });
            if (frame.success && frame.png_base64) {
                paintAndroidAvdFrame(frame);
                setAndroidAvdStatus('Android AVD live', `${LUMEX_ANDROID_STATE.avd || 'AVD'} · ${frame.width_px}×${frame.height_px}`);
            } else if (frame.error) {
                setAndroidAvdStatus('Frame unavailable', frame.error, true);
            }
        } else {
            setAndroidAvdStatus('Booting Android AVD', LUMEX_ANDROID_STATE.avd || 'starting Android OS…');
        }
    } catch (error) {
        setAndroidAvdStatus('AVD bridge offline', error.message, true);
    }
}

function stopAndroidAvdPolling() {
    if (LUMEX_ANDROID_STATE.pollTimer) clearTimeout(LUMEX_ANDROID_STATE.pollTimer);
    LUMEX_ANDROID_STATE.pollTimer = null;
}

async function pollAndroidAvd() {
    if (!LUMEX_ANDROID_STATE.enabled) return;
    if (!LUMEX_ANDROID_STATE.polling) {
        LUMEX_ANDROID_STATE.polling = true;
        try {
            await refreshAndroidAvdStatus();
        } finally {
            LUMEX_ANDROID_STATE.polling = false;
        }
    }
    LUMEX_ANDROID_STATE.pollTimer = setTimeout(pollAndroidAvd, 850);
}

function startAndroidAvdPolling() {
    stopAndroidAvdPolling();
    void pollAndroidAvd();
}

async function startAndroidAvd() {
    try {
        setAndroidAvdStatus('Starting Android AVD', 'Rust is launching the emulator through ADB.');
        const current = await androidAvdApi('/api/android/status');
        if (current.avds?.length && !LUMEX_ANDROID_STATE.avd) {
            LUMEX_ANDROID_STATE.avd = current.active_avd || current.avds[0];
        }
        const result = current.running && current.boot_completed
            ? { success: true, avd: current.active_avd || LUMEX_ANDROID_STATE.avd }
            : await androidAvdApi('/api/android/start', 'POST', { avd: LUMEX_ANDROID_STATE.avd || undefined });
        if (!result.success) throw new Error(result.error || 'Could not start the AVD.');
        LUMEX_ANDROID_STATE.avd = result.avd || LUMEX_ANDROID_STATE.avd;
        showEmulatorStatus('Android AVD', `${LUMEX_ANDROID_STATE.avd || 'AVD'} is booting through the Rust bridge.`, 'success');
        startAndroidAvdPolling();
    } catch (error) {
        setAndroidAvdStatus('Start failed', error.message, true);
        showEmulatorStatus('Android AVD', error.message, 'error');
    }
}

async function stopAndroidAvd() {
    stopAndroidAvdPolling();
    LUMEX_ANDROID_STATE.running = false;
    LUMEX_ANDROID_STATE.booted = false;
    try {
        const result = await androidAvdApi('/api/android/stop', 'POST', {});
        if (!result.success) throw new Error(result.error || 'Could not stop the AVD.');
        setAndroidAvdStatus('Android AVD stopped', 'Press Start to boot it again.');
        showEmulatorStatus('Android AVD', 'AVD stopped through the Rust bridge.', 'success');
    } catch (error) {
        setAndroidAvdStatus('Stop failed', error.message, true);
    }
}

async function toggleAndroidAvd() {
    const state = LUMEX_ANDROID_STATE;
    state.enabled = !state.enabled;
    const canvas = document.getElementById('emuAndroidCanvas');
    const screen = document.getElementById('emuScreen');
    canvas?.classList.toggle('hidden', !state.enabled);
    screen?.classList.toggle('real-android-active', state.enabled);
    document.getElementById('emuAndroidBtn')?.classList.toggle('is-active', state.enabled);
    if (!state.enabled) {
        stopAndroidAvdPolling();
        hideAndroidAvdStatus();
        showEmulatorStatus('Android AVD', 'Real AVD viewport disabled; the AVD keeps running in the background.');
        return;
    }
    setAndroidAvdStatus('Connecting to Android AVD', 'Checking the Rust ADB bridge.');
    try {
        const status = await androidAvdApi('/api/android/status');
        if (status.avds?.length) state.avd = status.active_avd || status.avds[0];
        if (!status.running || !status.boot_completed) await startAndroidAvd();
        else startAndroidAvdPolling();
    } catch (error) {
        setAndroidAvdStatus('AVD bridge offline', error.message, true);
    }
}

function handleAndroidAvdPointerDown(event) {
    if (!LUMEX_ANDROID_STATE.enabled) return;
    event.preventDefault();
    event.stopPropagation();
    const point = androidAvdPoint(event);
    if (!point) return;
    LUMEX_ANDROID_STATE.pointerStart = point;
    event.currentTarget?.setPointerCapture?.(event.pointerId);
}

function handleAndroidAvdPointerUp(event) {
    const start = LUMEX_ANDROID_STATE.pointerStart;
    LUMEX_ANDROID_STATE.pointerStart = null;
    if (!start || !LUMEX_ANDROID_STATE.enabled) return;
    event.preventDefault();
    event.stopPropagation();
    const end = androidAvdPoint(event) || start;
    const distance = Math.hypot(end.x - start.x, end.y - start.y);
    if (distance > 18) {
        void sendAndroidAvdInput('swipe', { x: start.x, y: start.y, x2: end.x, y2: end.y });
    } else {
        void sendAndroidAvdInput('tap', { x: end.x, y: end.y });
    }
}

function downloadAndroidAvdScreenshot() {
    const canvas = document.getElementById('emuAndroidCanvas');
    if (!canvas) return;
    canvas.toBlob(blob => {
        if (!blob) return;
        const url = URL.createObjectURL(blob);
        const link = document.createElement('a');
        link.href = url;
        link.download = `android-avd-${Date.now()}.png`;
        link.click();
        setTimeout(() => URL.revokeObjectURL(url), 1000);
    });
}

