const LUMEX_APP_PACKAGE_FORMATS = {
    'Android': { format: 'apk', extension: 'apk', label: 'Android APK', install: 'adb install -r' },
    'iOS': { format: 'ipa', extension: 'ipa', label: 'iOS IPA', install: 'ios-deploy --bundle' },
    'Windows': { format: 'exe', extension: 'exe', label: 'Windows EXE', install: 'lumex-install --target windows' },
    'Linux': { format: 'AppImage', extension: 'AppImage', label: 'Linux AppImage', install: 'chmod +x && ./lumex-app.AppImage' },
    'macOS': { format: 'app', extension: 'app', label: 'macOS App Bundle', install: 'lumex-install --target macos' },
    'Web (WASM)': { format: 'wasm-bundle', extension: 'zip', label: 'Web WASM Bundle', install: 'lumex serve --wasm' },
    'Embedded/IoT': { format: 'firmware', extension: 'bin', label: 'Embedded Firmware', install: 'lumex-flash --port ttyUSB0' },
    'HarmonyOS': { format: 'hap', extension: 'hap', label: 'HarmonyOS HAP', install: 'hdc install -r' },
    'others': { format: 'lumex-bundle', extension: 'lxapp', label: 'Lumex Custom Bundle', install: 'lumex-install --target others' }
};

function packageLumexApp(target, data) {
    const spec = LUMEX_APP_PACKAGE_FORMATS[target] || LUMEX_APP_PACKAGE_FORMATS['others'];
    const sizeKb = Math.max(64, Math.round((Number(data.output_binary_size_bytes) || 24576) / 1024) + 128);
    return {
        target,
        format: spec.format,
        label: spec.label,
        name: `lumex-app.${spec.extension}`,
        sizeKb,
        install: spec.install,
        hotReload: false
    };
}

function installLumexAppInEmulator(packageInfo, hotReload) {
    packageInfo.hotReload = Boolean(hotReload);
    LUMEX_EMU_STATE.installedApp = { ...packageInfo };
    logToConsole(`[Packaging] ${packageInfo.label}: ${packageInfo.name} (${packageInfo.sizeKb} KB).`);
    logToConsole(`[App Install] ${packageInfo.install} ${packageInfo.name} → ${packageInfo.target} emulator.`);
    navigateEmulator('app');
    renderEmulatorScreen('app');
    if (hotReload) {
        const code = document.getElementById('codeEditor').value;
        const lesson = typeof activeLesson !== 'undefined' ? activeLesson : null;
        if (typeof renderLessonEmulatorPreview === 'function') renderLessonEmulatorPreview(code, lesson);
        logToConsole(`[Hot Reload] ${packageInfo.name} installed and refreshed in ${packageInfo.target} emulator at ${timestamp()}.`);
    }
    showEmulatorStatus(
        hotReload ? 'Build & Run · installed' : 'Build · installed',
        `${packageInfo.name} · ${packageInfo.target} · ${packageInfo.sizeKb} KB${hotReload ? ' · hot reload' : ''}`,
        'success'
    );
}

function lumexPlatformForTarget(target) {
    const platforms = {
        'Windows': 'windows',
        'Linux': 'linux',
        'macOS': 'macos',
        'iOS': 'ios',
        'Android': 'android',
        'Web (WASM)': 'web',
        'Embedded/IoT': 'embedded',
        'HarmonyOS': 'harmonyos',
        'others': 'embedded'
    };
    return platforms[target] || String(target || '').toLowerCase();
}

function lumexWorkflowInputs(target, workflowId, operation = 'run') {
    const platform = lumexPlatformForTarget(target);
    const workflow = String(workflowId || '').toLowerCase();
    const mode = operation === 'build' ? 'build' : 'run';
    if (workflow.includes('multi-target')) {
        return { target_os: platform, sdk_version: 'latest', enable_vnc: 'false', enable_ws: 'false', ci_command: '', operation: mode };
    }
    if (workflow.includes('cloud-build')) {
        return { target: platform === 'android' || platform === 'ios' ? platform : 'bundle', enable_vnc: 'false' };
    }
    return { target_os: platform, target: platform, operation: mode };
}

function loadRunCloudConfig() {
    try {
        LUMEX_RUN_TARGET_STATE.cloud = JSON.parse(localStorage.getItem(LUMEX_RUN_CLOUD_STORAGE_KEY) || '{}') || {};
    } catch {
        LUMEX_RUN_TARGET_STATE.cloud = {};
    }
    const config = LUMEX_RUN_TARGET_STATE.cloud;
    const owner = document.getElementById('runCloudOwner');
    const repo = document.getElementById('runCloudRepo');
    const workflow = document.getElementById('runCloudWorkflow');
    const ref = document.getElementById('runCloudRef');
    if (owner) owner.value = config.owner || '';
    if (repo) repo.value = config.repo || '';
    if (workflow) workflow.value = config.workflow_id || '';
    if (ref) ref.value = config.git_ref || 'main';
}

function saveRunCloudConfig() {
    const config = {
        owner: document.getElementById('runCloudOwner')?.value.trim() || '',
        repo: document.getElementById('runCloudRepo')?.value.trim() || '',
        workflow_id: document.getElementById('runCloudWorkflow')?.value.trim() || '',
        git_ref: document.getElementById('runCloudRef')?.value.trim() || 'main'
    };
    LUMEX_RUN_TARGET_STATE.cloud = config;
    try {
        localStorage.setItem(LUMEX_RUN_CLOUD_STORAGE_KEY, JSON.stringify(config));
        logToConsole(`[Cloud Run] Saved ${config.owner}/${config.repo} · ${config.workflow_id || 'workflow not set'} @ ${config.git_ref}.`);
    } catch (error) {
        logToConsole(`[Cloud Run] Could not save configuration locally: ${error.message}`);
    }
}

function setRunTargetMode(mode) {
    const nextMode = ['emulator', 'cloud', 'device'].includes(mode) ? mode : 'emulator';
    LUMEX_RUN_TARGET_STATE.mode = nextMode;
    document.querySelectorAll('[data-run-target]').forEach(button => {
        const active = button.dataset.runTarget === nextMode;
        button.classList.toggle('bg-indigo-600', active);
        button.classList.toggle('text-white', active);
        button.classList.toggle('shadow', active);
        button.classList.toggle('text-slate-400', !active);
        button.classList.toggle('hover:text-slate-200', !active);
        button.classList.toggle('hover:bg-slate-800', !active);
        button.setAttribute('aria-pressed', String(active));
    });
    const wrappers = {
        emulator: document.getElementById('runEmulatorControls'),
        cloud: document.getElementById('runCloudControls'),
        device: document.getElementById('runDeviceControls')
    };
    Object.entries(wrappers).forEach(([key, element]) => {
        if (!element) return;
        element.classList.toggle('hidden', key !== nextMode);
        element.classList.toggle('flex', key === nextMode);
    });
    if (nextMode === 'emulator') void refreshRunDevices();
    if (nextMode === 'device') void refreshRunDevices();
    if (nextMode === 'cloud') loadRunCloudConfig();
    showEmulatorStatus('Run target', `${nextMode === 'cloud' ? 'GitHub Actions' : nextMode === 'device' ? 'USB/wireless device' : 'Emulator'} selected.`);
}

function onRunTargetModeChange() {
    setRunTargetMode(LUMEX_RUN_TARGET_STATE.mode);
}

function runTargetModalShell(options) {
    return `<div class="ide-modal" role="document" style="width:min(${options.width || 860}px,96vw)">
        <div class="ide-modal-head">
            <div class="ide-modal-icon"><i class="fa-solid ${options.icon}"></i></div>
            <div class="ide-modal-title"><div class="ide-modal-eyebrow">${escapeHtml(options.eyebrow)}</div><h2>${escapeHtml(options.title)}</h2></div>
            <button type="button" class="ide-modal-close" data-run-modal-action="cancel" aria-label="Close"><i class="fa-solid fa-xmark"></i></button>
        </div>
        <div class="ide-modal-body">${options.body}</div>
        <div class="ide-modal-actions">${options.actions || '<button type="button" class="ide-modal-button" data-run-modal-action="cancel">Close</button>'}</div>
    </div>`;
}

function cloudAuthCard(kind, icon, title, description, body) {
    return `<div data-cloud-auth="${kind}" class="rounded-xl border border-slate-700 bg-slate-950/60 p-3 space-y-2 cursor-pointer hover:border-indigo-500 transition">
        <div class="flex items-center gap-2 text-slate-200"><i class="fa-solid ${icon} text-indigo-400"></i><strong class="text-[12px]">${escapeHtml(title)}</strong></div>
        <p class="text-[10px] text-slate-400 leading-relaxed">${escapeHtml(description)}</p>
        ${body}
    </div>`;
}

function cloudModalMarkup() {
    return runTargetModalShell({
        icon: 'fa-cloud',
        eyebrow: 'Cloud run target',
        title: 'GitHub sign-in and project repository',
        width: 920,
        body: `<div class="rounded-xl border border-slate-700 bg-slate-950/60 p-3 space-y-2">
            <div class="flex items-center justify-between gap-2"><strong class="text-[12px] text-slate-200">GitHub authentication</strong><span id="cloudAuthBadge" class="text-[9px] rounded-full px-2 py-0.5 bg-slate-800 text-slate-400">Checking</span></div>
            <div id="cloudAuthLoggedOutView" class="space-y-2">
                <p class="text-[10px] text-slate-400 leading-relaxed">Enter only your GitHub email. GitHub will ask for your password and, if enabled, two-factor authentication. Lumex never collects those credentials.</p>
                <label class="block text-[10px] text-slate-400">GitHub email<input id="cloudLoginEmail" class="ide-modal-input mt-1" type="email" placeholder="you@example.com" autocomplete="username" spellcheck="false"></label>
                <div class="flex flex-wrap gap-2"><button type="button" class="ide-modal-button primary" data-cloud-action="oauth-start"><i class="fa-solid fa-right-to-bracket mr-1"></i>Continue to GitHub</button><button type="button" class="ide-modal-button" data-cloud-action="session-check">Refresh sign-in</button></div>
            </div>
            <div id="cloudAuthLoggedInView" class="hidden space-y-1">
                <div class="text-[11px] text-slate-300">Signed in as <strong id="cloudLoggedInEmail" class="text-emerald-300">GitHub account</strong></div>
                <div class="text-[10px] text-slate-400">Selected repository: <strong id="cloudLoggedInRepo" class="text-slate-200">--</strong></div>
                <div id="cloudAuthToken" class="text-[10px] text-slate-400"></div>
            </div>
            <div class="flex flex-wrap gap-2"><button type="button" class="ide-modal-button" data-cloud-action="logout"><i class="fa-solid fa-right-from-bracket mr-1"></i>Log out</button></div>
            <div id="cloudDeviceCode" class="mt-2 rounded-lg border border-indigo-900/70 bg-indigo-950/30 p-2 text-[10px] text-slate-300"></div>
            <div id="cloudDeviceStatus" class="text-[10px] text-slate-400"></div>
        </div>
        <div class="mt-4 rounded-xl border border-slate-700 bg-slate-950/60 p-3 space-y-2">
            <div class="flex items-center justify-between gap-2"><strong class="text-[12px] text-slate-200">Project repository</strong><span id="cloudRepoBadge" class="text-[9px] rounded-full px-2 py-0.5 bg-slate-800 text-slate-400">Checking</span></div>
            <p class="text-[10px] text-slate-400 leading-relaxed">Lumex checks the repository named after the current project. Select an existing repository or create a new one with CI/CD initialized.</p>
            <div class="text-[10px] text-slate-400">Current project: <strong id="cloudProjectName" class="text-slate-200"></strong></div>
            <div class="text-[10px] text-slate-400">Current repository: <strong id="cloudCurrentRepo" class="text-slate-200">--</strong></div>
            <label class="block text-[10px] text-slate-400">Existing repositories<select id="cloudRepoSelect" class="ide-modal-input mt-1" aria-label="Existing GitHub repository"><option value="">No repository detected</option></select></label>
            <div class="flex flex-wrap items-center gap-2">
                <button type="button" class="ide-modal-button" data-cloud-action="repo-check"><i class="fa-solid fa-magnifying-glass mr-1"></i>Check name</button>
                <button type="button" class="ide-modal-button primary" data-cloud-action="repo-create"><i class="fa-solid fa-plus mr-1"></i>Create new repository</button>
            </div>
            <div id="cloudCreateRepoPanel" class="hidden rounded-lg border border-indigo-900/70 bg-indigo-950/20 p-2 space-y-2">
                <div class="grid grid-cols-1 md:grid-cols-2 gap-2">
                    <label class="text-[10px] text-slate-400">New repository name<input id="cloudNewRepoName" class="ide-modal-input mt-1" type="text" placeholder="project-repository" autocomplete="off" spellcheck="false"></label>
                    <label class="flex items-center gap-2 text-[10px] text-slate-300 self-end pb-2"><input id="cloudRepoPrivate" type="checkbox" class="accent-indigo-500">Private repository</label>
                </div>
                <div class="flex flex-wrap gap-2">
                    <button type="button" class="ide-modal-button primary" data-cloud-action="repo-create-confirm"><i class="fa-solid fa-plus mr-1"></i>Create repository now</button>
                    <button type="button" class="ide-modal-button" data-cloud-action="repo-create-cancel">Cancel</button>
                </div>
            </div>
            <div id="cloudRepoStatus" class="text-[10px] text-slate-400"></div>
            <div id="cloudRepoUrl" class="text-[10px] text-indigo-300 break-all"></div>
            <div id="cloudSyncProgress" class="hidden rounded-lg border border-slate-700 bg-slate-900/70 p-2 space-y-2">
                <div class="flex items-center justify-between gap-2"><strong class="text-[11px] text-slate-200">GitHub sync progress</strong><span data-sync-role="badge" class="text-[9px] rounded-full px-2 py-0.5 bg-indigo-950 text-indigo-300">Idle</span></div>
                <div class="h-1.5 overflow-hidden rounded-full bg-slate-800"><div data-sync-role="bar" class="h-full w-0 rounded-full bg-gradient-to-r from-indigo-500 to-emerald-400 transition-all duration-300"></div></div>
                <div data-sync-role="status" class="text-[10px] text-slate-300"></div>
                <div data-sync-role="log" class="h-24 overflow-y-auto rounded border border-slate-800 bg-black/40 p-2 font-mono text-[10px] leading-relaxed text-slate-300"></div>
            </div>
            <div class="mt-2 grid grid-cols-1 md:grid-cols-2 gap-2">
                <label class="text-[10px] text-slate-400">Commit message<input id="cloudCommitMessage" class="ide-modal-input mt-1" type="text" placeholder="Update project files" autocomplete="off" spellcheck="false"></label>
                <label class="flex items-center gap-2 text-[10px] text-slate-300 self-end pb-2"><input id="cloudAutoPushBeforeRun" type="checkbox" class="accent-indigo-500" checked>Commit &amp; push before run/build</label>
            </div>
            <div class="flex flex-wrap gap-2">
                <button type="button" class="ide-modal-button" data-cloud-action="project-commit" title="Commit current workspace files to the selected branch"><i class="fa-solid fa-check mr-1"></i>Commit</button>
                <button type="button" class="ide-modal-button" data-cloud-action="project-push" title="Commit and push current workspace files to the selected branch"><i class="fa-solid fa-arrow-up mr-1"></i>Push</button>
                <button type="button" class="ide-modal-button" data-cloud-action="project-pull" title="Pull selected branch files into this workspace"><i class="fa-solid fa-arrow-down mr-1"></i>Pull</button>
            </div>
        </div>
        <div class="mt-4 grid grid-cols-2 md:grid-cols-4 gap-2">
            <label class="text-[10px] text-slate-400">Owner<input id="cloudModalOwner" class="ide-modal-input mt-1" type="text" placeholder="owner" readonly></label>
            <label class="text-[10px] text-slate-400">Repository<input id="cloudModalRepo" class="ide-modal-input mt-1" type="text" placeholder="repo" readonly></label>
            <label class="text-[10px] text-slate-400">Workflow file<input id="cloudModalWorkflow" class="ide-modal-input mt-1" type="text" placeholder="lumex-multi-target-ci.yml"></label>
            <label class="text-[10px] text-slate-400">Git ref<input id="cloudModalRef" class="ide-modal-input mt-1" type="text" placeholder="main"></label>
        </div>
        <div id="cloudModalStatus" class="mt-3 rounded-lg border border-slate-700 bg-slate-900/70 p-2 text-[10px] text-slate-300"></div>`,
        actions: `<button type="button" class="ide-modal-button" data-run-modal-action="cancel">Cancel</button>
            <button type="button" class="ide-modal-button" data-run-modal-action="save">Save configuration</button>
            <button type="button" class="ide-modal-button" data-run-modal-action="save-run"><i class="fa-solid fa-play mr-1"></i>Save and run</button>
            <button type="button" class="ide-modal-button primary" data-run-modal-action="run-ci"><i class="fa-solid fa-rocket mr-1"></i>Run CI/CD workflow</button>`
    });
}

function ciProgressModalMarkup() {
    return runTargetModalShell({
        icon: 'fa-rocket',
        eyebrow: 'Cloud CI/CD execution',
        title: 'GitHub Actions live progress',
        width: 960,
        body: `<div class="rounded-xl border border-slate-700 bg-slate-950/60 p-3 space-y-3">
            <div class="flex items-center justify-between gap-3"><strong class="text-[12px] text-slate-200">Run status</strong><span id="ciStatusBadge" class="text-[9px] rounded-full px-2 py-0.5 bg-indigo-950 text-indigo-300">Starting</span></div>
            <div class="flex items-end justify-between gap-3"><div><div id="ciProgressPercent" class="text-3xl font-bold text-indigo-200">0%</div><div id="ciProgressLabel" class="text-[10px] text-slate-400">Preparing cloud target</div></div><div class="text-right text-[10px] text-slate-400"><div>Elapsed <strong id="ciElapsed" class="text-slate-200">00:00</strong></div><div>Remaining <strong id="ciRemaining" class="text-slate-200">--:--</strong></div></div></div>
            <div class="h-2 overflow-hidden rounded-full bg-slate-800"><div id="ciProgressBar" class="h-full w-0 rounded-full bg-gradient-to-r from-indigo-500 to-emerald-400 transition-all duration-500"></div></div>
            <div class="grid grid-cols-2 md:grid-cols-4 gap-2 text-[10px] text-slate-400">
                <div>Repository<div id="ciRepo" class="text-slate-200 break-all">--</div></div>
                <div>Workflow<div id="ciWorkflow" class="text-slate-200 break-all">--</div></div>
                <div>Target<div id="ciTarget" class="text-slate-200">--</div></div>
                <div>Operation<div id="ciOperation" class="text-slate-200">--</div></div>
            </div>
        </div>
        <div class="mt-4 rounded-xl border border-slate-700 bg-slate-950/60 p-3">
            <div class="flex items-center justify-between gap-2"><strong class="text-[12px] text-slate-200">Process log</strong><span id="ciUpdated" class="text-[9px] text-slate-500">updated --</span></div>
            <div id="ciLogLines" class="mt-2 h-72 overflow-y-auto rounded-lg border border-slate-800 bg-black/40 p-2 font-mono text-[10px] leading-relaxed text-slate-300"></div>
        </div>
        <div id="ciGithubLink" class="mt-3 text-[10px] text-indigo-300 break-all"></div>`,
        actions: `<button type="button" class="ide-modal-button" data-ci-action="close">Close</button>
            <button type="button" class="ide-modal-button" data-ci-action="github"><i class="fa-brands fa-github mr-1"></i>Open on GitHub</button>
            <button type="button" class="ide-modal-button primary" data-ci-action="refresh"><i class="fa-solid fa-rotate mr-1"></i>Refresh now</button>`
    });
}

function deviceModalMarkup() {
    return runTargetModalShell({
        icon: 'fa-plug',
        eyebrow: 'Real device run target',
        title: 'Connect a USB or wireless device',
        width: 900,
        body: `<div class="flex gap-1 border-b border-slate-700 pb-2" role="tablist" aria-label="Device connection type">
            <button type="button" data-device-tab="usb" class="px-3 py-1.5 rounded-md text-[11px] font-semibold transition" aria-selected="true"><i class="fa-solid fa-usb mr-1"></i>USB</button>
            <button type="button" data-device-tab="wireless" class="px-3 py-1.5 rounded-md text-[11px] font-semibold transition" aria-selected="false"><i class="fa-solid fa-wifi mr-1"></i>Wireless</button>
        </div>
        <div id="deviceUsbPanel" class="pt-3 space-y-2">
            <div class="flex items-center justify-between gap-2"><span class="text-[11px] text-slate-300">Detected USB devices</span><button type="button" class="ide-modal-button" data-device-action="usb-scan"><i class="fa-solid fa-rotate mr-1"></i>Scan</button></div>
            <select id="deviceModalList" class="ide-modal-input" aria-label="USB device"><option value="">Auto-select ready device</option></select>
            <div id="deviceUsbStatus" class="text-[10px] text-slate-400"></div>
        </div>
        <div id="deviceWirelessPanel" class="hidden pt-3 space-y-3">
            <div class="rounded-xl border border-slate-700 bg-slate-950/60 p-3 grid grid-cols-1 md:grid-cols-2 gap-3">
                <div class="space-y-2">
                    <div class="flex items-center justify-between"><strong class="text-[11px] text-slate-200">Host Wi-Fi hotspot</strong><span id="hotspotBadge" class="text-[9px] rounded-full px-2 py-0.5 bg-slate-800 text-slate-400">Checking</span></div>
                    <label class="block text-[10px] text-slate-400">SSID<input id="hotspotSsid" class="ide-modal-input mt-1" type="text"></label>
                    <label class="block text-[10px] text-slate-400">Password<input id="hotspotPassword" class="ide-modal-input mt-1" type="text"></label>
                    <label class="block text-[10px] text-slate-400">Interface (optional)<input id="hotspotInterface" class="ide-modal-input mt-1" type="text" placeholder="wlan0"></label>
                    <div class="flex gap-2"><button type="button" class="ide-modal-button primary" data-device-action="hotspot-start">Start hotspot</button><button type="button" class="ide-modal-button" data-device-action="hotspot-stop">Stop</button></div>
                    <div id="hotspotStatus" class="text-[10px] text-slate-400"></div>
                </div>
                <div class="space-y-2 flex flex-col items-center justify-center">
                    <canvas id="hotspotQrCanvas" class="rounded-lg bg-white p-2" width="220" height="220" aria-label="Hotspot QR code"></canvas>
                    <div id="hotspotQrText" class="text-[9px] text-slate-400 break-all text-center"></div>
                </div>
            </div>
            <div class="rounded-xl border border-slate-700 bg-slate-950/60 p-3 space-y-2">
                <div class="flex items-center justify-between gap-2"><strong class="text-[11px] text-slate-200">Scan device QR or paste pairing details</strong><button type="button" class="ide-modal-button" data-device-action="qr-scan"><i class="fa-solid fa-qrcode mr-1"></i>Scan QR</button></div>
                <video id="deviceQrVideo" class="hidden w-full rounded-lg border border-slate-700" autoplay playsinline muted></video>
                <input id="deviceQrPaste" class="ide-modal-input" type="text" placeholder="Paste QR payload: 192.168.137.2:5555, JSON, or lumex://device?ip=...&port=...">
                <button type="button" class="ide-modal-button" data-device-action="qr-parse">Use pasted details</button>
                <div id="deviceQrStatus" class="text-[10px] text-slate-400"></div>
            </div>
            <div class="grid grid-cols-2 gap-2">
                <label class="text-[10px] text-slate-400">Device IP<input id="deviceModalIp" class="ide-modal-input mt-1" type="text" placeholder="192.168.137.2"></label>
                <label class="text-[10px] text-slate-400">Debugging port<input id="deviceModalPort" class="ide-modal-input mt-1" type="number" min="1" max="65535" placeholder="5555"></label>
            </div>
            <div class="flex gap-2"><button type="button" class="ide-modal-button success" data-device-action="wireless-connect"><i class="fa-solid fa-link mr-1"></i>Connect wirelessly</button><button type="button" class="ide-modal-button" data-device-action="hotspot-refresh">Refresh hotspot status</button></div>
            <div id="deviceWirelessStatus" class="text-[10px] text-slate-400"></div>
        </div>
        <div class="mt-4 grid grid-cols-1 md:grid-cols-2 gap-2">
            <label class="text-[10px] text-slate-400">Bundle path (optional)<input id="deviceModalBundle" class="ide-modal-input mt-1" type="text" placeholder="build/app.lxb"></label>
            <label class="text-[10px] text-slate-400">Package name (optional)<input id="deviceModalPackage" class="ide-modal-input mt-1" type="text" placeholder="com.example.app"></label>
        </div>`,
        actions: `<button type="button" class="ide-modal-button" data-run-modal-action="cancel">Cancel</button>
            <button type="button" class="ide-modal-button primary" data-run-modal-action="use-device"><i class="fa-solid fa-play mr-1"></i>Use device and run</button>`
    });
}

function openRunTargetModal(kind) {
    const root = document.getElementById('runTargetModalRoot');
    if (!root) return;
    stopDeviceQrScan();
    LUMEX_RUN_TARGET_STATE.modal = kind;
    root.innerHTML = kind === 'cloud' ? cloudModalMarkup() : (kind === 'ci' ? ciProgressModalMarkup() : deviceModalMarkup());
    root.classList.add('open');
    root.onmousedown = event => { if (event.target === root) closeRunTargetModal(); };
    LUMEX_RUN_TARGET_STATE.modalKeyHandler = event => {
        if (event.key === 'Escape') closeRunTargetModal();
    };
    document.addEventListener('keydown', LUMEX_RUN_TARGET_STATE.modalKeyHandler);
    root.querySelectorAll('[data-run-modal-action]').forEach(button => {
        button.addEventListener('click', () => {
            const action = button.dataset.runModalAction;
            if (action === 'cancel') closeRunTargetModal();
            if (action === 'save') void saveCloudRunConfigFromModal(false);
            if (action === 'save-run') void saveCloudRunConfigFromModal(true);
            if (action === 'run-ci') void saveCloudRunConfigFromModal(true, true);
            if (action === 'use-device') void useDeviceFromModal();
        });
    });
    root.querySelectorAll('[data-cloud-action]').forEach(button => {
        button.addEventListener('click', () => {
            const action = button.dataset.cloudAction;
            if (action === 'oauth-start') void cloudOpenGithubLogin();
            if (action === 'session-check') void cloudRefreshSignIn();
            if (action === 'repo-check') void cloudCheckRepository();
            if (action === 'repo-create') toggleCloudCreateRepoPanel(true);
            if (action === 'repo-create-confirm') void cloudCreateRepository();
            if (action === 'repo-create-cancel') toggleCloudCreateRepoPanel(false);
            if (action === 'project-commit') void cloudCommitProject();
            if (action === 'project-push') void cloudPushProject();
            if (action === 'project-pull') void cloudPullProject();
            if (action === 'logout') void cloudLogout();
        });
    });
    root.querySelector('#cloudRepoSelect')?.addEventListener('change', event => {
        void cloudSelectRepository(event.target.value);
    });
    root.querySelectorAll('[data-ci-action]').forEach(button => {
        button.addEventListener('click', () => {
            const action = button.dataset.ciAction;
            if (action === 'close') closeRunTargetModal();
            if (action === 'github') openCiProgressOnGithub();
            if (action === 'refresh') void ciPollWorkflowRun(true);
        });
    });
    root.querySelectorAll('[data-device-tab]').forEach(button => {
        button.addEventListener('click', () => switchDeviceModalTab(button.dataset.deviceTab));
    });
    root.querySelectorAll('[data-device-action]').forEach(button => {
        button.addEventListener('click', () => {
            const action = button.dataset.deviceAction;
            if (action === 'usb-scan') void refreshDeviceModalList();
            if (action === 'hotspot-start') void startHotspotFromModal();
            if (action === 'hotspot-stop') void stopHotspotFromModal();
            if (action === 'hotspot-refresh') void ensureHotspot(true);
            if (action === 'qr-scan') void startDeviceQrScan();
            if (action === 'qr-parse') parsePastedDeviceQr();
            if (action === 'wireless-connect') void connectWirelessFromModal();
        });
    });
    if (kind === 'cloud') void initCloudModal();
    else if (kind === 'ci') initCiProgressModal();
    else initDeviceModal();
}

function closeRunTargetModal() {
    stopDeviceQrScan();
    stopGithubSessionPolling();
    stopCiProgressPolling();
    const root = document.getElementById('runTargetModalRoot');
    if (!root) return;
    root.classList.remove('open');
    root.innerHTML = '';
    root.onmousedown = null;
    if (LUMEX_RUN_TARGET_STATE.modalKeyHandler) {
        document.removeEventListener('keydown', LUMEX_RUN_TARGET_STATE.modalKeyHandler);
        LUMEX_RUN_TARGET_STATE.modalKeyHandler = null;
    }
    LUMEX_RUN_TARGET_STATE.modal = '';
}

function modalText(id, value) {
    const element = document.getElementById(id);
    if (element) element.textContent = value;
}

function ciFormatDuration(milliseconds) {
    const total = Math.max(0, Math.floor((Number(milliseconds) || 0) / 1000));
    const hours = Math.floor(total / 3600);
    const minutes = Math.floor((total % 3600) / 60);
    const seconds = total % 60;
    return hours > 0
        ? `${String(hours).padStart(2, '0')}:${String(minutes).padStart(2, '0')}:${String(seconds).padStart(2, '0')}`
        : `${String(minutes).padStart(2, '0')}:${String(seconds).padStart(2, '0')}`;
}

function ciSetStatus(text, variant = 'info') {
    const badge = document.getElementById('ciStatusBadge');
    if (!badge) return;
    const styles = {
        info: 'bg-indigo-950 text-indigo-300',
        success: 'bg-emerald-950 text-emerald-300',
        warning: 'bg-amber-950 text-amber-300',
        error: 'bg-rose-950 text-rose-300'
    };
    badge.textContent = text;
    badge.className = `text-[9px] rounded-full px-2 py-0.5 ${styles[variant] || styles.info}`;
}

function ciLog(message, level = 'info') {
    const area = document.getElementById('ciLogLines');
    if (!area) return;
    const colors = {
        info: 'text-slate-300',
        success: 'text-emerald-300',
        warning: 'text-amber-300',
        error: 'text-rose-300'
    };
    const line = document.createElement('div');
    line.innerHTML = `<span class="text-slate-500">${escapeHtml(new Date().toLocaleTimeString())}</span> <span class="${colors[level] || colors.info}">${escapeHtml(String(message))}</span>`;
    area.appendChild(line);
    while (area.childElementCount > 300) area.removeChild(area.firstElementChild);
    area.scrollTop = area.scrollHeight;
}

function ciSetProgress(percent, label) {
    const value = Math.max(0, Math.min(100, Math.round(Number(percent) || 0)));
    LUMEX_CI_PROGRESS.progress = value;
    modalText('ciProgressPercent', `${value}%`);
    modalText('ciProgressLabel', label || 'Running workflow');
    const bar = document.getElementById('ciProgressBar');
    if (bar) bar.style.width = `${value}%`;
    ciRenderTimer();
}

function ciRenderTimer() {
    const elapsed = Date.now() - LUMEX_CI_PROGRESS.startedAt;
    modalText('ciElapsed', ciFormatDuration(elapsed));
    const progress = LUMEX_CI_PROGRESS.progress;
    if (progress >= 100) modalText('ciRemaining', '00:00');
    else if (progress > 0) modalText('ciRemaining', ciFormatDuration(elapsed * (100 - progress) / progress));
    else modalText('ciRemaining', '--:--');
}

function stopCiProgressPolling() {
    if (LUMEX_CI_PROGRESS.timer) clearInterval(LUMEX_CI_PROGRESS.timer);
    if (LUMEX_CI_PROGRESS.pollTimer) clearTimeout(LUMEX_CI_PROGRESS.pollTimer);
    LUMEX_CI_PROGRESS.timer = null;
    LUMEX_CI_PROGRESS.pollTimer = null;
    LUMEX_CI_PROGRESS.polling = false;
}

function openCiProgressOnGithub() {
    const url = LUMEX_CI_PROGRESS.htmlUrl;
    if (!url) {
        ciLog('The GitHub run URL is not available yet.', 'warning');
        return;
    }
    try {
        window.open(url, '_blank', 'noopener,noreferrer');
    } catch (error) {
        ciLog(error.message, 'error');
    }
}

function initCiProgressModal() {
    modalText('ciRepo', `${LUMEX_CI_PROGRESS.owner}/${LUMEX_CI_PROGRESS.repo}`);
    modalText('ciWorkflow', LUMEX_CI_PROGRESS.workflow);
    modalText('ciTarget', LUMEX_CI_PROGRESS.target);
    modalText('ciOperation', LUMEX_CI_PROGRESS.operation);
    ciSetStatus('Starting', 'info');
    ciRenderTimer();
}

function openCiProgressModal(config) {
    stopCiProgressPolling();
    Object.assign(LUMEX_CI_PROGRESS, {
        owner: config.owner || '',
        repo: config.repo || '',
        workflow: config.workflow || '',
        ref: config.ref || 'main',
        target: config.target || '',
        operation: config.operation || 'run',
        session: config.session || '',
        runId: '',
        htmlUrl: '',
        startedAt: Date.now(),
        updatedAt: Date.now(),
        done: false,
        progress: 0,
        seenSteps: {},
        timer: null,
        pollTimer: null,
        polling: false
    });
    openRunTargetModal('ci');
    ciSetProgress(2, 'Preparing cloud target');
    LUMEX_CI_PROGRESS.timer = setInterval(ciRenderTimer, 1000);
}

function scheduleCiPoll(delay) {
    if (LUMEX_CI_PROGRESS.done || LUMEX_RUN_TARGET_STATE.modal !== 'ci') return;
    if (LUMEX_CI_PROGRESS.pollTimer) clearTimeout(LUMEX_CI_PROGRESS.pollTimer);
    LUMEX_CI_PROGRESS.pollTimer = setTimeout(() => {
        LUMEX_CI_PROGRESS.pollTimer = null;
        void ciPollWorkflowRun();
    }, Math.max(3000, Number(delay) || 5000));
}

async function ciPollWorkflowRun(manual = false) {
    if (LUMEX_CI_PROGRESS.polling || LUMEX_CI_PROGRESS.done) return;
    LUMEX_CI_PROGRESS.polling = true;
    try {
        const query = `owner=${encodeURIComponent(LUMEX_CI_PROGRESS.owner)}&repo=${encodeURIComponent(LUMEX_CI_PROGRESS.repo)}&workflow_id=${encodeURIComponent(LUMEX_CI_PROGRESS.workflow)}`;
        if (!LUMEX_CI_PROGRESS.runId) {
            const runsResult = await androidAvdApi(`/api/github/workflow/runs?${query}&per_page=5`);
            if (!runsResult.success) throw new Error(runsResult.error || 'Workflow run list could not be loaded.');
            const runs = Array.isArray(runsResult.runs) ? runsResult.runs : [];
            const run = runs.find(item => Date.parse(item.created_at || item.run_started_at || '') >= LUMEX_CI_PROGRESS.startedAt - 120000) || runs[0];
            if (!run) {
                ciLog('Waiting for GitHub to register the workflow run...', 'info');
                scheduleCiPoll(5000);
                return;
            }
            LUMEX_CI_PROGRESS.runId = String(run.id);
            LUMEX_CI_PROGRESS.htmlUrl = run.html_url || '';
            ciLog(`GitHub run #${run.id} registered.`, 'success');
        }
        const detailUrl = `/api/github/workflow/run?owner=${encodeURIComponent(LUMEX_CI_PROGRESS.owner)}&repo=${encodeURIComponent(LUMEX_CI_PROGRESS.repo)}&run_id=${encodeURIComponent(LUMEX_CI_PROGRESS.runId)}`;
        const detail = await androidAvdApi(detailUrl);
        if (!detail.success) throw new Error(detail.error || 'Workflow run status could not be loaded.');
        LUMEX_CI_PROGRESS.updatedAt = Date.now();
        modalText('ciUpdated', `updated ${new Date().toLocaleTimeString()}`);
        const progress = detail.progress || {};
        ciSetProgress(progress.percent || 0, progress.current_step || detail.run?.display_title || detail.run?.name || 'Running workflow');
        for (const job of detail.jobs || []) {
            for (const step of job.steps || []) {
                const key = `${job.id}:${step.number}:${step.name}`;
                const state = `${step.status || ''}:${step.conclusion || ''}`;
                if (LUMEX_CI_PROGRESS.seenSteps[key] === state) continue;
                LUMEX_CI_PROGRESS.seenSteps[key] = state;
                const label = step.conclusion || step.status || 'queued';
                const level = step.conclusion === 'success' ? 'success' : ['failure', 'cancelled', 'timed_out'].includes(step.conclusion) ? 'error' : 'info';
                ciLog(`${job.name || 'job'} / ${step.name || 'step'} → ${label}`, level);
            }
        }
        const status = detail.run?.status || '';
        const conclusion = detail.run?.conclusion || '';
        if (status === 'completed') {
            LUMEX_CI_PROGRESS.done = true;
            stopCiProgressPolling();
            ciSetProgress(100, conclusion === 'success' ? 'Workflow completed successfully' : `Workflow ${conclusion || 'finished'}`);
            ciSetStatus(conclusion === 'success' ? 'Completed' : 'Failed', conclusion === 'success' ? 'success' : 'error');
            ciLog(`Workflow ${conclusion || 'finished'}.`, conclusion === 'success' ? 'success' : 'error');
            showEmulatorStatus('Cloud CI/CD', `${LUMEX_CI_PROGRESS.owner}/${LUMEX_CI_PROGRESS.repo} · ${conclusion || status}`, conclusion === 'success' ? 'success' : 'error');
            return;
        }
        ciSetStatus(status === 'in_progress' ? 'Running' : 'Queued', status === 'in_progress' ? 'info' : 'warning');
        scheduleCiPoll(5000);
    } catch (error) {
        const message = error instanceof Error ? error.message : String(error);
        ciLog(message, 'error');
        if (manual) ciSetStatus('Refresh failed', 'error');
        scheduleCiPoll(7000);
    } finally {
        LUMEX_CI_PROGRESS.polling = false;
    }
}

async function runCloudCiWorkflow(options = {}) {
    const target = options.target || document.getElementById('targetSelect')?.value || targetForEmulatorProfile();
    const operation = options.operation || 'run';
    const config = {
        owner: document.getElementById('runCloudOwner')?.value.trim() || LUMEX_RUN_TARGET_STATE.cloud.owner || '',
        repo: document.getElementById('runCloudRepo')?.value.trim() || LUMEX_RUN_TARGET_STATE.cloud.repo || '',
        workflow: document.getElementById('runCloudWorkflow')?.value.trim() || LUMEX_RUN_TARGET_STATE.cloud.workflow_id || 'lumex-multi-target-ci.yml',
        ref: document.getElementById('runCloudRef')?.value.trim() || LUMEX_RUN_TARGET_STATE.cloud.git_ref || 'main'
    };
    const platform = lumexPlatformForTarget(target);
    const session = `gh-${Date.now()}-${platform}`;
    openCiProgressModal({ ...config, target: platform, operation, session });
    try {
        if (!config.owner || !config.repo || !config.workflow) {
            throw new Error('Open the Cloud run target modal and select a GitHub repository and workflow first.');
        }
        if (document.getElementById('cloudAutoPushBeforeRun')?.checked !== false) {
            ciSetProgress(8, 'Syncing project files');
            const pushed = await cloudPushProject({ quiet: true, minimal: true, log: ciLog });
            if (!pushed.success) throw new Error(pushed.error || 'Workspace files could not be pushed to GitHub.');
        }
        ciLog(`Preparing ${platform} cloud target.`, 'info');
        const init = await androidAvdApi('/api/ci/provision/init', 'POST', { target: platform, session_id: session });
        if (!init.success) throw new Error(init.error || 'Cloud target preparation failed.');
        ciSetProgress(16, 'Cloud target prepared');
        ciLog('Cloud target prepared.', 'success');
        const ready = await androidAvdApi('/api/ci/provision/ready', 'POST', {});
        if (!ready.success) throw new Error(ready.error || 'Cloud target readiness check failed.');
        ciSetProgress(28, 'Workflow dispatch next');
        ciLog('Cloud target readiness confirmed.', 'success');
        ciSetProgress(32, 'Updating CI workflow');
        ciLog('Updating Lumex CI workflow in repository...', 'info');
        const installed = await androidAvdApi('/api/github/workflow/install', 'POST', {
            owner: config.owner,
            repo: config.repo,
            branch: config.ref
        });
        if (!installed.success) throw new Error(installed.error || 'Lumex CI workflow could not be updated.');
        ciLog('Lumex CI workflow is up to date.', 'success');
        const result = await androidAvdApi('/api/deploy/github/trigger', 'POST', {
            owner: config.owner,
            repo: config.repo,
            workflow_id: config.workflow,
            git_ref: config.ref,
            inputs_json: JSON.stringify(lumexWorkflowInputs(target, config.workflow, operation))
        });
        if (!result.success) throw new Error(result.error || 'GitHub Actions workflow could not be triggered.');
        ciSetProgress(36, 'Waiting for GitHub run');
        ciLog('GitHub Actions workflow dispatched.', 'success');
        void ciPollWorkflowRun();
        return { success: true, message: result.message || `GitHub Actions ${config.workflow} triggered.` };
    } catch (error) {
        const message = error instanceof Error ? error.message : String(error);
        LUMEX_CI_PROGRESS.done = true;
        stopCiProgressPolling();
        ciSetStatus('Failed', 'error');
        ciLog(message, 'error');
        showEmulatorStatus('Cloud CI/CD', message, 'error');
        return { success: false, message };
    }
}

