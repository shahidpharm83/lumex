function browserKind(profile = currentEmulatorProfile()) {
    const os = String(profile?.os || '').toLowerCase();
    if (['chrome', 'safari', 'firefox', 'edge', 'pwa'].includes(os)) return os;
    const name = String(profile?.name || '').toLowerCase();
    if (name.includes('safari')) return 'safari';
    if (name.includes('firefox')) return 'firefox';
    if (name.includes('edge')) return 'edge';
    return 'chrome';
}

function browserAdapterTarget(profile = currentEmulatorProfile()) {
    const kind = browserKind(profile);
    return kind === 'pwa' ? 'PWA' : kind.charAt(0).toUpperCase() + kind.slice(1);
}

function fallbackNativeTheme(profile = currentEmulatorProfile()) {
    const target = profile?.category === 'web' || profile?.os === 'pwa'
        ? browserAdapterTarget(profile)
        : targetForEmulatorProfile(profile);
    const theme = PlatformAdapter.forTarget(target).toTheme();
    theme.source = 'frontend-platform-adapter';
    return theme;
}

function emuTheme() {
    return LUMEX_EMU_STATE.nativeTheme || fallbackNativeTheme(currentEmulatorProfile());
}

function applyEmulatorNativeTheme(theme, options = {}) {
    const normalized = theme && typeof theme === 'object' ? theme : fallbackNativeTheme();
    LUMEX_EMU_STATE.nativeTheme = normalized;
    const adapter = PlatformAdapter.fromTheme(normalized);
    const frame = document.getElementById('emulatorDeviceFrame');
    adapter.apply(frame);
    if (frame) frame.dataset.nativeSource = String(normalized.source || 'lumex-sdk');
    const badge = document.getElementById('emulatorRendererBadge');
    if (badge) badge.textContent = normalized.engine || adapter.spec.engine || currentEmulatorProfile().engine;
    const appBadge = document.getElementById('emuAppThemeBadge');
    if (appBadge) appBadge.textContent = `240Hz · ${normalized.family || adapter.spec.family || 'lumex'}`;
    if (options.rerender !== false) {
        refreshEmulatorChrome();
        renderEmulatorScreen(LUMEX_EMU_STATE.screen);
    }
    if (!options.silent) {
        logToConsole(`[Native UI] ${normalized.family || adapter.spec.family || 'lumex'} theme from ${normalized.source || 'lumex-sdk'} applied to ${normalized.target || currentEmulatorProfile().name}.`);
    }
}

function populateDeviceSelect(category) {
    const select = document.getElementById('deviceProfileSelect');
    if (!select) return [];
    const profiles = LUMEX_DEVICE_PROFILES.filter(profile => profile.category === category);
    select.innerHTML = profiles.map(profile => `<option value="${profile.id}">${profile.pack ? '[pack] ' : ''}${profile.name} (${profile.width}×${profile.height})</option>`).join('');
    return profiles;
}

function fetchDevices() {
    setDeviceFrame('phone');
}

function deviceStatusHtml(profile, label) {
    const networkIcon = LUMEX_EMU_STATE.network === 'offline' ? 'fa-wifi-slash' : LUMEX_EMU_STATE.network === 'cellular' ? 'fa-signal' : 'fa-wifi';
    const soundIcon = LUMEX_EMU_STATE.sound && LUMEX_EMU_STATE.volume > 0 ? 'fa-volume-high' : 'fa-volume-xmark';
    const location = LUMEX_EMU_STATE.locationFix
        ? `<span class="text-[8px] text-cyan-300">${LUMEX_EMU_STATE.coords.lat.toFixed(3)},${LUMEX_EMU_STATE.coords.lon.toFixed(3)}</span>`
        : '';
    const side = profile.category === 'phone' || profile.category === 'tablet'
        ? '<span class="emu-side-buttons"><i class="emu-side-btn"></i><i class="emu-side-btn" style="height:34px"></i></span>'
        : '';
    const clock = new Date().toLocaleTimeString([], { hour: '2-digit', minute: '2-digit' });
    return `${side}<div class="emu-status-bar" data-emu-control="notification" style="cursor:pointer" title="Notification shade / Control center"><span>${clock}</span>${location}<span class="emu-platform-badge">${label}</span><span class="emu-status-icons"><i class="fa-solid ${soundIcon}"></i><i class="fa-solid ${networkIcon}"></i><i class="fa-brands fa-bluetooth-b ${LUMEX_EMU_STATE.bluetooth ? 'text-sky-300' : 'text-slate-500'}" title="Bluetooth ${LUMEX_EMU_STATE.bluetooth ? 'on' : 'off'}"></i><button type="button" class="emu-ctrl" data-emu-control="camera" title="Camera: ${LUMEX_EMU_STATE.camera}"><i class="fa-solid fa-camera ${LUMEX_EMU_STATE.camera !== 'off' ? 'text-cyan-300' : ''}"></i></button><button type="button" class="emu-ctrl" data-emu-control="mic" title="Mic: ${LUMEX_EMU_STATE.mic ? 'on' : 'off'}"><i class="fa-solid fa-microphone ${LUMEX_EMU_STATE.mic ? 'text-rose-300' : ''}"></i></button><i class="fa-solid fa-battery-three-quarters"></i><button type="button" class="emu-ctrl" data-emu-control="minimize" title="Minimize"><i class="fa-solid fa-minus"></i></button></span></div>`;
}

function deviceChromeHtml(profile) {
    if (profile.category === 'phone' || profile.category === 'tablet') {
        const cutout = profile.chrome?.cutout;
        const island = cutout
            ? `<div class="emu-cutout ${escapeHtml(cutout.type || 'hole')}"></div>`
            : profile.os === 'ios' ? '<div class="emu-island"></div>' : '';
        const label = emuTheme().platform === 'ios' ? (profile.category === 'tablet' ? 'iPadOS' : 'iOS') : emuTheme().platform === 'harmonyos' ? 'HarmonyOS' : emuTheme().platform === 'android' ? 'Android' : profile.name;
        return `${island}${deviceStatusHtml(profile, label)}`;
    }
    if (profile.category === 'web' || profile.os === 'pwa') {
        const kind = browserKind(profile);
        const url = escapeHtml(LUMEX_EMU_STATE.browserUrl);
        const brand = kind === 'chrome'
            ? '<span class="emu-browser-brand"></span>'
            : kind === 'safari' ? '<i class="fa-solid fa-compass"></i>'
                : kind === 'firefox' ? '<i class="fa-brands fa-firefox-browser"></i>'
                    : kind === 'edge' ? '<i class="fa-brands fa-edge"></i>' : '<i class="fa-solid fa-globe"></i>';
        const tabLabel = profile.os === 'pwa' ? 'Lumex App' : profile.name.replace('Web · ', '') || 'New tab';
        const traffic = kind === 'safari'
            ? '<button type="button" class="emu-traffic" data-emu-control="close" title="Close window"><span style="background:#ef4444"></span><span style="background:#f59e0b"></span><span style="background:#22c55e"></span></button>'
            : '';
        const tabs = `<div class="emu-browser-tabs browser-${kind}">${traffic}<span class="emu-browser-tab active">${brand}<span class="ml-2">${escapeHtml(tabLabel)}</span></span><button type="button" class="emu-ctrl" data-emu-control="browserNewTab" title="New tab"><i class="fa-solid fa-plus"></i></button><button type="button" class="emu-ctrl" data-emu-control="close" title="Close tab"><i class="fa-solid fa-xmark"></i></button></div>`;
        const nav = `<button type="button" class="emu-ctrl" data-emu-control="browserBack" title="Back"><i class="fa-solid fa-arrow-left"></i></button><button type="button" class="emu-ctrl" data-emu-control="browserForward" title="Forward"><i class="fa-solid fa-arrow-right"></i></button><button type="button" class="emu-ctrl" data-emu-control="browserReload" title="Reload"><i class="fa-solid fa-rotate-right"></i></button><button type="button" class="emu-ctrl" data-emu-control="browserHome" title="Home"><i class="fa-solid fa-house"></i></button>`;
        const address = `<span class="emu-url"><i class="fa-solid fa-lock mr-2"></i><input id="emuBrowserAddress" value="${url}" aria-label="Browser address" placeholder="Search or enter URL" onkeydown="if(event.key==='Enter'){event.preventDefault();handleEmuControl('browserNavigate')}"></span><button type="button" class="emu-ctrl" data-emu-control="browserNavigate" title="Go"><i class="fa-solid fa-arrow-right"></i></button>`;
        const actions = `<button type="button" class="emu-ctrl" data-emu-control="browserBookmark" title="Bookmark"><i class="fa-regular fa-bookmark"></i></button><span class="emu-platform-badge">${escapeHtml(kind.toUpperCase())}</span>`;
        return `${tabs}<div class="emu-browser-bar browser-${kind}">${nav}${address}${actions}</div>`;
    }
    if (profile.category === 'embedded') {
        return `<div class="emu-window-bar"><span><i class="fa-solid fa-microchip mr-2"></i>${profile.name}</span><span class="emu-status-icons"><i class="fa-solid ${LUMEX_EMU_STATE.sound ? 'fa-volume-high' : 'fa-volume-xmark'}"></i><button type="button" class="emu-ctrl" data-emu-control="minimize" title="Minimize"><i class="fa-solid fa-minus"></i></button><button type="button" class="emu-ctrl" data-emu-control="close" title="Reset board"><i class="fa-solid fa-power-off"></i></button></span></div><div class="emu-menu-strip"><span>UART0</span><span>3.3V</span><span>${LUMEX_EMU_STATE.network}</span><span>${LUMEX_EMU_STATE.location ? 'GNSS FIX' : 'GNSS OFF'}</span></div>`;
    }
    const icon = profile.os === 'windows' ? 'fa-brands fa-windows' : profile.os === 'macos' ? 'fa-brands fa-apple' : profile.os === 'linux' ? 'fa-brands fa-linux' : 'fa-solid fa-circle-nodes';
    const traffic = profile.os === 'macos'
        ? '<button type="button" class="emu-traffic" data-emu-control="close" title="Close"><span style="background:#ef4444"></span><span style="background:#f59e0b"></span><span style="background:#22c55e"></span></button>'
        : '';
    const controls = `<button type="button" class="emu-ctrl" data-emu-control="minimize" title="Minimize"><i class="fa-solid fa-minus"></i></button><button type="button" class="emu-ctrl" data-emu-control="maximize" title="Maximize"><i class="fa-solid fa-expand"></i></button><button type="button" class="emu-ctrl" data-emu-control="close" title="Close"><i class="fa-solid fa-xmark"></i></button>`;
    return `<div class="emu-window-bar">${traffic}<span><i class="${icon} mr-2"></i>Lumex App</span><span class="emu-window-controls">${controls}</span></div><div class="emu-menu-strip"><span>${escapeHtml(emuTheme().engine || profile.engine)}</span><span>File</span><span>View</span><span>Build</span><span>Help</span></div>`;
}

function deviceFooterHtml(profile) {
    if (profile.category === 'phone' || profile.category === 'tablet') {
        if (profile.os === 'ios') return '<button type="button" class="emu-home-indicator" data-emu-control="home" title="Home"></button>';
        if (profile.os === 'harmony') return '<button type="button" class="emu-harmony-indicator" data-emu-control="home" title="Home"></button>';
        return '<div class="emu-android-nav"><button type="button" class="emu-nav-btn" data-emu-control="back" title="Back"><i class="fa-solid fa-angle-left"></i></button><button type="button" class="emu-nav-btn" data-emu-control="home" title="Home"><i class="fa-solid fa-circle"></i></button><button type="button" class="emu-nav-btn" data-emu-control="recents" title="Recents"><i class="fa-solid fa-square"></i></button></div>';
    }
    if (profile.category === 'web') return `<div class="emu-status-bar" style="height:22px"><button type="button" class="emu-ctrl" data-emu-control="back" title="Back"><i class="fa-solid fa-arrow-left"></i></button><span>Web runtime · ${profile.engine}</span><span>${LUMEX_EMU_STATE.network === 'offline' ? 'OFFLINE' : 'SECURE'} · ${LUMEX_EMU_STATE.volume}%</span></div>`;
    if (profile.category === 'embedded') return '<div class="emu-taskbar"><button type="button" class="emu-ctrl" data-emu-control="back" title="Back"><i class="fa-solid fa-arrow-left"></i></button><button type="button" class="emu-ctrl" data-emu-control="home" title="Home"><i class="fa-solid fa-house"></i></button><span>ttyUSB0 · 115200</span><button type="button" class="emu-ctrl" data-emu-control="reload" title="Reboot"><i class="fa-solid fa-rotate-right"></i></button></div>';
    const home = '<button type="button" class="emu-ctrl" data-emu-control="home" title="Home"><i class="fa-solid fa-house"></i></button>';
    const taskIcon = profile.os === 'macos' ? 'fa-brands fa-apple' : profile.os === 'harmony' ? 'fa-solid fa-circle-nodes' : profile.os === 'windows' ? 'fa-brands fa-windows' : 'fa-brands fa-linux';
    if (profile.os === 'macos' || profile.os === 'harmony') return `<div class="emu-dock">${home}<i class="fa-solid ${taskIcon}"></i><i class="fa-solid fa-terminal"></i><i class="fa-solid fa-folder"></i></div>`;
    return `<div class="emu-taskbar"><i class="fa-brands ${taskIcon === 'fa-brands fa-windows' ? 'fa-windows' : 'fa-linux'}"></i>${home}<i class="fa-solid fa-terminal"></i><i class="fa-solid fa-folder"></i><span>Lumex</span></div>`;
}

function currentEmulatorProfile() {
    const frame = document.getElementById('emulatorDeviceFrame');
    const os = frame?.dataset.os || 'android';
    return LUMEX_DEVICE_PROFILES.find(item => item.id === LUMEX_SELECTED_DEVICE[frame?.dataset.category] && item.os === os)
        || LUMEX_DEVICE_PROFILES.find(item => item.os === os)
        || LUMEX_DEVICE_PROFILES[0];
}

function emuBeep(frequency = 660) {
    if (!LUMEX_EMU_STATE.sound || LUMEX_EMU_STATE.volume <= 0) return;
    try {
        const AudioContextClass = window.AudioContext || window.webkitAudioContext;
        if (!AudioContextClass) return;
        emuAudioContext ||= new AudioContextClass();
        const oscillator = emuAudioContext.createOscillator();
        const gain = emuAudioContext.createGain();
        oscillator.type = 'sine';
        oscillator.frequency.value = frequency;
        gain.gain.value = Math.max(0.001, LUMEX_EMU_STATE.volume / 1000);
        oscillator.connect(gain).connect(emuAudioContext.destination);
        oscillator.start();
        oscillator.stop(emuAudioContext.currentTime + 0.06);
    } catch (e) {
        logToConsole(`[Emulator Sound] ${e.message}`);
    }
}

function setEmuHardwareButton(button, enabled, title, kind = '') {
    if (!button) return;
    button.title = title;
    button.setAttribute('aria-label', title);
    button.setAttribute('aria-pressed', String(enabled));
    button.className = `emu-hardware-btn ${kind} ${enabled ? 'is-active' : 'is-disabled'}`.trim();
}

function updateEmulatorControlUi() {
    const soundBtn = document.getElementById('emuSoundBtn');
    const soundIcon = document.getElementById('emuSoundIcon');
    const soundEnabled = LUMEX_EMU_STATE.sound && LUMEX_EMU_STATE.volume > 0;
    setEmuHardwareButton(soundBtn, soundEnabled, `Sound: ${LUMEX_EMU_STATE.sound ? 'on' : 'off'} · volume ${LUMEX_EMU_STATE.volume}%`, 'is-sound');
    if (soundIcon) soundIcon.className = `fa-solid ${LUMEX_EMU_STATE.sound && LUMEX_EMU_STATE.volume > 0 ? 'fa-volume-high' : 'fa-volume-xmark'}`;
    const networkBtn = document.getElementById('emuNetworkBtn');
    const networkIcon = document.getElementById('emuNetworkIcon');
    const networkLabels = { wifi: 'Wi-Fi', cellular: 'Cellular', offline: 'Offline' };
    const networkIcons = { wifi: 'fa-wifi', cellular: 'fa-signal', offline: 'fa-wifi-slash' };
    setEmuHardwareButton(networkBtn, LUMEX_EMU_STATE.network !== 'offline', `Network: ${networkLabels[LUMEX_EMU_STATE.network]}`, 'is-network');
    if (networkIcon) networkIcon.className = `fa-solid ${networkIcons[LUMEX_EMU_STATE.network]}`;
    const locationBtn = document.getElementById('emuLocationBtn');
    const locationIcon = document.getElementById('emuLocationIcon');
    setEmuHardwareButton(locationBtn, LUMEX_EMU_STATE.location, `GPS: ${LUMEX_EMU_STATE.location ? 'on' : 'off'}`, 'is-location');
    if (locationIcon) locationIcon.className = `fa-solid ${LUMEX_EMU_STATE.location ? 'fa-location-crosshairs' : 'fa-location-slash'}`;
    const volume = document.getElementById('emuVolumeRange');
    if (volume) volume.value = String(LUMEX_EMU_STATE.volume);
    const cameraBtn = document.getElementById('emuCameraBtn');
    const cameraEnabled = LUMEX_EMU_STATE.camera !== 'off';
    setEmuHardwareButton(cameraBtn, cameraEnabled, `Camera: ${LUMEX_EMU_STATE.camera}`, 'is-camera');
    const micBtn = document.getElementById('emuMicBtn');
    setEmuHardwareButton(micBtn, LUMEX_EMU_STATE.mic, `Microphone: ${LUMEX_EMU_STATE.mic ? 'on' : 'off'}`, 'is-mic');
    const inputBtn = document.getElementById('emuInputBtn');
    if (inputBtn) {
        const inputIcons = { swipe: 'fa-hand-pointer', pinch: 'fa-arrows-left-right', rotate: 'fa-rotate' };
        const gesture = LUMEX_EMU_STATE.gesture;
        setEmuHardwareButton(inputBtn, true, `Input mode: ${gesture}`, 'is-gesture');
        inputBtn.innerHTML = `<i id="emuInputIcon" class="fa-solid ${inputIcons[gesture] || inputIcons.swipe}"></i>`;
    }
    const keyboardBtn = document.getElementById('emuKeyboardBtn');
    setEmuHardwareButton(keyboardBtn, LUMEX_EMU_STATE.keyboard, `Keyboard: ${LUMEX_EMU_STATE.keyboard ? 'on' : 'off'}`, 'is-keyboard');
    const foldBtn = document.getElementById('emuFoldBtn');
    const foldIcon = document.getElementById('emuFoldIcon');
    const foldable = (currentEmulatorProfile().fold || 0) > 0;
    if (foldBtn) {
        foldBtn.disabled = !foldable;
        foldBtn.classList.toggle('is-disabled', !foldable);
        foldBtn.classList.toggle('is-active', foldable && LUMEX_EMU_STATE.foldMode !== 'flat');
        foldBtn.classList.toggle('is-fold', true);
        foldBtn.title = foldable ? `Fold posture: ${LUMEX_EMU_STATE.foldMode}` : 'Device is not foldable';
        foldBtn.setAttribute('aria-pressed', String(foldable && LUMEX_EMU_STATE.foldMode !== 'flat'));
    }
    if (foldIcon) foldIcon.className = `fa-solid ${LUMEX_EMU_STATE.foldMode === 'cover' ? 'fa-mobile-screen-button' : foldable ? 'fa-clone' : 'fa-clone'}`;
    const keyboardPanel = document.getElementById('emuKeyboardPanel');
    if (keyboardPanel) keyboardPanel.classList.toggle('hidden', !LUMEX_EMU_STATE.keyboard);
    const keyboardText = document.getElementById('emuKeyboardText');
    if (keyboardText) {
        keyboardText.classList.toggle('hidden', !LUMEX_EMU_STATE.keyboard);
        keyboardText.textContent = LUMEX_EMU_STATE.keyboardText || 'Type here…';
    }
}

function refreshEmulatorChrome() {
    const profile = currentEmulatorProfile();
    const chrome = document.getElementById('emuDeviceChrome');
    const footer = document.getElementById('emuDeviceFooter');
    if (chrome) chrome.innerHTML = deviceChromeHtml(profile);
    if (footer) footer.innerHTML = deviceFooterHtml(profile);
    updateEmulatorControlUi();
}

function showEmulatorStatus(title, detail = '', tone = 'info') {
    const bar = document.getElementById('emuSystemBar');
    const pane = document.getElementById('paneEmulator');
    if (pane?.classList.contains('hidden')) switchRightTab('emulator');
    if (!bar) return;
    bar.className = `emu-system-bar ${tone}`;
    bar.innerHTML = `<strong>${title}</strong>${detail ? `<span>${detail}</span>` : ''}`;
    clearTimeout(emuStatusTimer);
    emuStatusTimer = setTimeout(() => bar.classList.add('hidden'), 4500);
}

function simCurrentOs() {
    return currentEmulatorProfile().os || 'android';
}

function simUpdateControlUi() {
    const shell = document.getElementById('simDeviceShell');
    if (shell) shell.className = `sim-device-shell os-${simCurrentOs()}`;
}

function showSimHud(icon, title, value) {
    const hud = document.getElementById('simHud');
    if (!hud) return;
    document.getElementById('simHudIcon').className = `fa-solid ${icon}`;
    document.getElementById('simHudTitle').textContent = title;
    document.getElementById('simHudBar').style.width = `${Math.max(0, Math.min(100, value ?? 0))}%`;
    hud.classList.add('visible');
    clearTimeout(LUMEX_SIM_STATE.hudTimer);
    LUMEX_SIM_STATE.hudTimer = setTimeout(() => hud.classList.remove('visible'), 1100);
}

function applySimViewportSize(profile) {
    const frame = document.getElementById('emulatorDeviceFrame');
    if (!frame || !profile) return;
    const base = { width: profile.width, height: profile.height };
    const landscape = LUMEX_SIM_STATE.orientation === 'landscape';
    const viewport = landscape ? { width: base.height, height: base.width } : base;
    frame.dataset.orientation = landscape ? 'landscape' : 'portrait';
    if (profile.fold) {
        frame.style.width = '100%';
        frame.style.height = landscape ? '320px' : profile.fold === 3 ? '380px' : '430px';
    } else if (profile.category === 'phone' || profile.category === 'tablet' || profile.category === 'embedded') {
        const scale = Math.min(1, (landscape ? 480 : 320) / viewport.width, (landscape ? 320 : 520) / viewport.height);
        frame.style.width = `${Math.max(180, Math.round(viewport.width * scale))}px`;
        frame.style.height = `${Math.max(280, Math.round(viewport.height * scale))}px`;
    } else {
        frame.style.width = '100%';
        frame.style.height = landscape ? '320px' : '420px';
    }
    const meta = document.getElementById('emuDeviceMeta');
    if (meta) meta.textContent = `${viewport.width}×${viewport.height} · @${profile.dpr || 1}x · ${profile.refreshHz || 60}Hz${landscape ? ' · landscape' : ''}`;
}

function saveEmulatorZoomPrefs() {
    try { localStorage.setItem(LUMEX_ZOOM_STORAGE_KEY, JSON.stringify(LUMEX_ZOOM_STATE.values)); } catch (_) {}
}

function emulatorZoomKey() {
    return currentEmulatorProfile()?.id || 'default';
}

function updateEmulatorZoomUi() {
    const percent = Math.round(LUMEX_ZOOM_STATE.applied * 100);
    const range = document.getElementById('emuZoomRange');
    const label = document.getElementById('emuZoomLabel');
    const fit = document.getElementById('emuZoomFitBtn');
    if (range) range.value = String(Math.max(35, Math.min(250, percent)));
    if (label) label.textContent = `${percent}%`;
    if (fit) fit.classList.toggle('is-active', LUMEX_ZOOM_STATE.mode === 'fit');
}

function applyEmulatorZoom(profile, options = {}) {
    const frame = document.getElementById('emulatorDeviceFrame');
    const shell = document.getElementById('simDeviceShell');
    if (!frame || !shell) return;
    const key = (profile || currentEmulatorProfile()).id || 'default';
    const saved = LUMEX_ZOOM_STATE.values[key] || { mode: 'fit', scale: 1 };
    if (!options.keepSaved) {
        LUMEX_ZOOM_STATE.mode = saved.mode || 'fit';
        LUMEX_ZOOM_STATE.scale = Number(saved.scale) || 1;
    }
    if (LUMEX_EMU_STATE.maximized) {
        frame.style.transform = '';
        frame.style.transformOrigin = '';
        shell.style.removeProperty('width');
        shell.style.removeProperty('height');
        LUMEX_ZOOM_STATE.applied = 1;
        updateEmulatorZoomUi();
        return;
    }
    let scale;
    if (LUMEX_ZOOM_STATE.mode === 'fit') {
        scale = 1;
    } else {
        scale = LUMEX_ZOOM_STATE.scale;
    }
    scale = Math.max(0.35, Math.min(2.5, scale || 1));
    if (LUMEX_ZOOM_STATE.mode === 'manual') LUMEX_ZOOM_STATE.scale = scale;
    LUMEX_ZOOM_STATE.applied = scale;
    frame.style.transformOrigin = 'top left';
    frame.style.transform = `scale(${scale})`;
    shell.style.width = `${Math.ceil((frame.offsetWidth || 300) * scale + 18)}px`;
    shell.style.height = `${Math.ceil((frame.offsetHeight || 500) * scale)}px`;
    updateEmulatorZoomUi();
}

function setEmulatorZoom(action, value, silent = false) {
    if (action === 'fit') {
        LUMEX_ZOOM_STATE.mode = 'fit';
        LUMEX_ZOOM_STATE.scale = 1;
    } else if (action === 'manual') {
        LUMEX_ZOOM_STATE.mode = 'manual';
        LUMEX_ZOOM_STATE.scale = Number(value) / 100;
    } else {
        const current = LUMEX_ZOOM_STATE.mode === 'fit' ? LUMEX_ZOOM_STATE.applied : LUMEX_ZOOM_STATE.scale;
        LUMEX_ZOOM_STATE.mode = 'manual';
        LUMEX_ZOOM_STATE.scale = current + (action === 'in' ? 0.15 : -0.15);
    }
    LUMEX_ZOOM_STATE.scale = Math.max(0.35, Math.min(2.5, LUMEX_ZOOM_STATE.scale || 1));
    LUMEX_ZOOM_STATE.values[emulatorZoomKey()] = { mode: LUMEX_ZOOM_STATE.mode, scale: LUMEX_ZOOM_STATE.scale };
    saveEmulatorZoomPrefs();
    applyEmulatorZoom(undefined, { keepSaved: true });
    if (!silent) showEmulatorStatus('Zoom', LUMEX_ZOOM_STATE.mode === 'fit' ? 'Device zoom reset to 100%' : `${Math.round(LUMEX_ZOOM_STATE.applied * 100)}%`);
}

function initEmulatorZoomObserver() {
    const stage = document.getElementById('emuStage') || document.getElementById('simDeviceShell')?.parentElement;
    if (!stage || typeof ResizeObserver === 'undefined') return;
    if (LUMEX_ZOOM_STATE.observer) LUMEX_ZOOM_STATE.observer.disconnect();
    LUMEX_ZOOM_STATE.observer = new ResizeObserver(() => {
        if (LUMEX_ZOOM_STATE.mode === 'fit') applyEmulatorZoom(undefined, { keepSaved: true });
    });
    LUMEX_ZOOM_STATE.observer.observe(stage);
}

function rustEmulatorPosture(profile, foldMode) {
    if (profile.fold === 2) return 'fold2';
    if (profile.fold === 3) return foldMode === 'dual' ? 'grid' : 'fold3';
    return 'single';
}

function rustEmulatorPlatform(os) {
    const platforms = {
        android: 'android', ios: 'ios', harmony: 'harmonyos', harmonyos: 'harmonyos',
        macos: 'macos', windows: 'windows', linux: 'linux',
        web: 'web', chrome: 'web', safari: 'web', firefox: 'web', edge: 'web', pwa: 'web',
        embedded: 'embedded'
    };
    return platforms[os] || 'android';
}

function rustEmulatorConfig() {
    const profile = currentEmulatorProfile();
    const fit = Math.min(1, 320 / profile.width, 520 / profile.height);
    const width = Math.max(80, Math.round(profile.width * fit));
    const height = Math.max(120, Math.round(profile.height * fit));
    const safe = profile.chrome?.safeArea || {};
    return {
        width_px: width,
        height_px: height,
        scale: Math.max(0.75, Math.min(2, (profile.dpr || 1) * Math.max(0.6, fit))),
        safe_top_dp: Number(safe.top || 0),
        safe_bottom_dp: Number(safe.bottom || 0),
        posture: rustEmulatorPosture(profile, LUMEX_EMU_STATE.foldMode),
        platform: rustEmulatorPlatform(profile.os),
        dark_mode: !!LUMEX_EMU_STATE.darkMode
    };
}

function paintRustEmulatorFrame(data) {
    const canvas = document.getElementById('emuRustCanvas');
    if (!canvas || !data?.rgba_base64 || !data.width_px || !data.height_px) return;
    const binary = atob(data.rgba_base64);
    const bytes = new Uint8ClampedArray(binary.length);
    for (let index = 0; index < binary.length; index += 1) bytes[index] = binary.charCodeAt(index);
    canvas.width = data.width_px;
    canvas.height = data.height_px;
    const context = canvas.getContext('2d');
    if (context) context.putImageData(new ImageData(bytes, data.width_px, data.height_px), 0, 0);
}

async function requestRustEmulatorFrame(route, extra = {}, message = 'Rust frame') {
    if (LUMEX_RUST_EMU_STATE.loading) return;
    LUMEX_RUST_EMU_STATE.loading = true;
    try {
        const response = await fetch(route, {
            method: 'POST',
            headers: { 'Content-Type': 'application/json' },
            body: JSON.stringify({
                config: rustEmulatorConfig(),
                active_panel: LUMEX_RUST_EMU_STATE.activePanel,
                tap_count: LUMEX_RUST_EMU_STATE.tapCount,
                ...extra
            })
        });
        const data = await response.json();
        if (!response.ok || !data.rgba_base64) throw new Error(data.error || `HTTP ${response.status}`);
        LUMEX_RUST_EMU_STATE.activePanel = data.active_panel || 0;
        LUMEX_RUST_EMU_STATE.tapCount = data.tap_count || 0;
        paintRustEmulatorFrame(data);
        showEmulatorStatus(message, `${data.width_px}×${data.height_px} · panel ${LUMEX_RUST_EMU_STATE.activePanel} · taps ${LUMEX_RUST_EMU_STATE.tapCount}`, 'success');
    } catch (error) {
        showEmulatorStatus('Rust engine offline', error.message, 'error');
    } finally {
        LUMEX_RUST_EMU_STATE.loading = false;
    }
}

function refreshRustEmulatorFrame() {
    if (LUMEX_RUST_EMU_STATE.enabled) void requestRustEmulatorFrame('/api/emulator/frame', {}, 'Rust frame ready');
}

function toggleRustEmulator() {
    const state = LUMEX_RUST_EMU_STATE;
    state.enabled = !state.enabled;
    document.getElementById('emuRustCanvas')?.classList.toggle('hidden', !state.enabled);
    document.getElementById('emuRustBtn')?.classList.toggle('is-active', state.enabled);
    if (state.enabled) {
        showEmulatorStatus('Rust RGBA engine', 'LumexEmulatorEngine viewport enabled', 'success');
        refreshRustEmulatorFrame();
    } else {
        showEmulatorStatus('Rust RGBA engine', 'Canvas viewport hidden');
    }
}

function handleRustEmulatorPointer(event) {
    if (!LUMEX_RUST_EMU_STATE.enabled) return;
    const canvas = document.getElementById('emuRustCanvas');
    if (!canvas || !canvas.width || !canvas.height) return;
    const rect = canvas.getBoundingClientRect();
    const x = Math.max(0, Math.min(canvas.width - 1, Math.floor((event.clientX - rect.left) * canvas.width / rect.width)));
    const y = Math.max(0, Math.min(canvas.height - 1, Math.floor((event.clientY - rect.top) * canvas.height / rect.height)));
    void requestRustEmulatorFrame('/api/emulator/tap', { x, y }, 'Panel tapped');
}

window.lumexHandleHotReloadNotification = function (message) {
    try {
        const notification = typeof message === 'string' ? JSON.parse(message) : message;
        if (!notification || notification.jsonrpc !== '2.0' || notification.id !== undefined) return false;
        const method = String(notification.method || '');
        if (!method.startsWith('lumex.hotReload.')) return false;
        const params = notification.params || {};
        if (method === 'lumex.hotReload.timing') {
            showEmulatorStatus('Hot reload', params.reload_detail || `build=${params.build_ms ?? 0} ms | push=${params.push_ms ?? 0} ms | broadcast=${params.broadcast_ms ?? 0} ms | total=${params.total_ms ?? 0} ms`, 'success');
            return true;
        }
        if (method === 'lumex.hotReload.error') {
            const elapsed = params.elapsed_ms === undefined ? '' : ` · ${params.elapsed_ms} ms`;
            showEmulatorStatus(`Hot reload · ${params.stage || 'error'}`, `${params.message || 'Unknown hot reload error'}${elapsed}`, 'error');
            return true;
        }
        return false;
    } catch (error) {
        return false;
    }
};

async function androidAvdApi(route, method = 'GET', body = {}) {
    const options = { method, headers: {} };
    if (method !== 'GET' && method !== 'HEAD') {
        options.headers['Content-Type'] = 'application/json';
        options.body = JSON.stringify(body);
    }
    const response = await fetch(route, options);
    const data = await response.json().catch(() => ({}));
    if (data && data.notification) window.lumexHandleHotReloadNotification?.(data.notification);
    if (!response.ok && !data.error) throw new Error(`HTTP ${response.status}`);
    return data;
}

