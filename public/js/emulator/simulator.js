function updateSimLockClock() {
    const now = new Date();
    const clock = document.getElementById('simLockClock');
    const date = document.getElementById('simLockDate');
    if (clock) clock.textContent = now.toLocaleTimeString([], { hour: '2-digit', minute: '2-digit' });
    if (date) date.textContent = now.toLocaleDateString([], { weekday: 'long', day: 'numeric', month: 'long' });
}

function renderSimShade() {
    const shade = document.getElementById('simShade');
    if (!shade) return;
    if (!LUMEX_SIM_STATE.shadeOpen) {
        shade.classList.add('hidden');
        return;
    }
    const s = LUMEX_EMU_STATE;
    const tiles = [
        ['wifi', 'fa-wifi', 'Wi-Fi', s.wifiEnabled],
        ['bluetooth', 'fa-bluetooth-b', 'Bluetooth', s.bluetooth],
        ['location', 'fa-location-arrow', 'Location', s.location],
        ['sound', 'fa-volume-high', 'Sound', s.sound],
        ['brightness', 'fa-sun', `Bright ${LUMEX_SIM_STATE.brightness}%`, LUMEX_SIM_STATE.brightness >= 70],
        ['network', 'fa-satellite-dish', s.network === 'offline' ? 'Offline' : s.network === 'cellular' ? 'Cellular' : 'Wi-Fi', s.network !== 'offline'],
        ['rotate', 'fa-rotate', 'Rotate', LUMEX_SIM_STATE.orientation === 'landscape'],
        ['lock', 'fa-lock', 'Lock', LUMEX_SIM_STATE.locked]
    ].map(([action, icon, label, on]) => `<button type="button" class="sim-shade-tile ${on ? 'is-on' : ''}" data-sim-action="${action}"><i class="fa-solid ${icon}"></i><span>${label}</span></button>`).join('');
    const isIos = simCurrentOs() === 'ios';
    shade.innerHTML = `<div style="display:flex;justify-content:space-between;align-items:center"><strong style="font-size:10px">${isIos ? 'Control Center' : 'Quick settings'}</strong><button type="button" class="emu-ctrl" data-emu-control="notification" title="Close"><i class="fa-solid fa-xmark"></i></button></div><div class="sim-shade-grid">${tiles}</div><div style="font-size:9px;color:#94a3b8;margin-bottom:5px">Notifications</div><div class="sim-shade-notif"><strong>Lumex Build</strong><br><span style="color:#94a3b8">Device snapshot is ready · just now</span></div><div class="sim-shade-notif"><strong>System</strong><br><span style="color:#94a3b8">${currentEmulatorProfile().name} · ${currentEmulatorProfile().engine}</span></div>`;
    shade.classList.remove('hidden');
}

function simToggleShade() {
    if (!LUMEX_SIM_STATE.powered || !LUMEX_SIM_STATE.booted || LUMEX_SIM_STATE.locked) return;
    LUMEX_SIM_STATE.shadeOpen = !LUMEX_SIM_STATE.shadeOpen;
    renderSimShade();
    simUpdateControlUi();
}

function handleSimShadeAction(action) {
    if (action === 'wifi') {
        LUMEX_EMU_STATE.wifiEnabled = !LUMEX_EMU_STATE.wifiEnabled;
        LUMEX_EMU_STATE.network = LUMEX_EMU_STATE.wifiEnabled ? 'wifi' : 'offline';
        updateEmulatorControlUi();
        refreshEmulatorChrome();
    }
    else if (action === 'bluetooth') { toggleEmuBluetooth(); }
    else if (action === 'location') { toggleEmuLocation(); }
    else if (action === 'sound') { toggleEmuSound(); }
    else if (action === 'brightness') { simCycleBrightness(); }
    else if (action === 'network') { cycleEmuNetwork(); }
    else if (action === 'rotate') { simRotate(); }
    else if (action === 'lock') { simToggleLock(); return; }
    renderSimShade();
    updateEmulatorControlUi();
}

function simBoot() {
    clearTimeout(LUMEX_SIM_STATE.bootTimer);
    LUMEX_SIM_STATE.powered = true;
    LUMEX_SIM_STATE.booted = false;
    LUMEX_SIM_STATE.locked = false;
    LUMEX_SIM_STATE.shadeOpen = false;
    const boot = document.getElementById('simBootOverlay');
    if (boot) {
        boot.classList.remove('hidden');
        const progress = boot.querySelector('.sim-boot-progress span');
        if (progress) { progress.style.animation = 'none'; void progress.offsetWidth; progress.style.animation = ''; }
    }
    document.getElementById('simLockOverlay')?.classList.add('hidden');
    renderSimShade();
    simUpdateControlUi();
    showEmulatorStatus('Booting device', currentEmulatorProfile().name);
    LUMEX_SIM_STATE.bootTimer = setTimeout(() => {
        LUMEX_SIM_STATE.booted = true;
        boot?.classList.add('hidden');
        navigateEmulator('home');
        simUpdateControlUi();
        showEmulatorStatus('Device ready', currentEmulatorProfile().name, 'success');
    }, 1500);
}

function simShutdown() {
    clearTimeout(LUMEX_SIM_STATE.bootTimer);
    LUMEX_SIM_STATE.powered = false;
    LUMEX_SIM_STATE.booted = false;
    LUMEX_SIM_STATE.shadeOpen = false;
    document.getElementById('simBootOverlay')?.classList.add('hidden');
    renderSimShade();
    const lock = document.getElementById('simLockOverlay');
    lock?.classList.remove('hidden');
    const hint = lock?.querySelector('.sim-lock-hint');
    if (hint) hint.textContent = 'Press the power button to boot this device';
    updateSimLockClock();
    simUpdateControlUi();
    showEmulatorStatus('Device powered off', currentEmulatorProfile().name);
}

function simToggleLock() {
    if (!LUMEX_SIM_STATE.powered) return simBoot();
    if (!LUMEX_SIM_STATE.booted) return;
    LUMEX_SIM_STATE.locked = !LUMEX_SIM_STATE.locked;
    const lock = document.getElementById('simLockOverlay');
    lock?.classList.toggle('hidden', !LUMEX_SIM_STATE.locked);
    if (LUMEX_SIM_STATE.locked) {
        updateSimLockClock();
        const hint = lock?.querySelector('.sim-lock-hint');
        if (hint) hint.textContent = 'Swipe up to unlock · Power button to wake';
    }
    simUpdateControlUi();
}

function simRotate() {
    LUMEX_SIM_STATE.orientation = LUMEX_SIM_STATE.orientation === 'landscape' ? 'portrait' : 'landscape';
    applySimViewportSize(currentEmulatorProfile());
    applyEmulatorZoom(undefined, { keepSaved: true });
    refreshRustEmulatorFrame();
    simUpdateControlUi();
    showEmulatorStatus('Device rotated', LUMEX_SIM_STATE.orientation);
}

function simVolume(delta) {
    const value = Math.max(0, Math.min(100, LUMEX_EMU_STATE.volume + delta));
    setEmuVolume(value);
    showSimHud(value ? 'fa-volume-high' : 'fa-volume-xmark', `Volume ${value}%`, value);
}

function simCycleBrightness() {
    const steps = [25, 50, 75, 100];
    const next = steps[(steps.indexOf(LUMEX_SIM_STATE.brightness) + 1) % steps.length] || 75;
    LUMEX_SIM_STATE.brightness = next;
    const glass = document.getElementById('simGlass');
    if (glass) glass.style.opacity = String(0.45 + next / 220);
    showSimHud('fa-sun', `Brightness ${next}%`, next);
}

function simSaveSnapshot() {
    try {
        localStorage.setItem(LUMEX_SIM_SNAPSHOT_KEY, JSON.stringify({
            screen: LUMEX_EMU_STATE.screen,
            orientation: LUMEX_SIM_STATE.orientation,
            volume: LUMEX_EMU_STATE.volume,
            brightness: LUMEX_SIM_STATE.brightness,
            device: currentEmulatorProfile().id,
            time: Date.now()
        }));
        showEmulatorStatus('Snapshot saved', currentEmulatorProfile().name, 'success');
    } catch (error) {
        showEmulatorStatus('Snapshot failed', error.message, 'error');
    }
}

function simRestoreSnapshot() {
    try {
        const raw = localStorage.getItem(LUMEX_SIM_SNAPSHOT_KEY);
        if (!raw) return showEmulatorStatus('No snapshot', 'Save one with the floppy button', 'error');
        const snapshot = JSON.parse(raw);
        if (snapshot.orientation) LUMEX_SIM_STATE.orientation = snapshot.orientation;
        if (Number.isFinite(snapshot.brightness)) LUMEX_SIM_STATE.brightness = snapshot.brightness;
        if (Number.isFinite(snapshot.volume)) setEmuVolume(snapshot.volume);
        applySimViewportSize(currentEmulatorProfile());
        if (!LUMEX_SIM_STATE.powered || !LUMEX_SIM_STATE.booted) simBoot();
        navigateEmulator(snapshot.screen || 'home');
        simUpdateControlUi();
        showEmulatorStatus('Snapshot restored', currentEmulatorProfile().name, 'success');
    } catch (error) {
        showEmulatorStatus('Restore failed', error.message, 'error');
    }
}

function simScreenshot() {
    const profile = currentEmulatorProfile();
    const canvas = document.createElement('canvas');
    canvas.width = 360;
    canvas.height = 640;
    const ctx = canvas.getContext('2d');
    if (!ctx) return showEmulatorStatus('Screenshot failed', 'Canvas unavailable', 'error');
    const gradient = ctx.createLinearGradient(0, 0, 360, 640);
    gradient.addColorStop(0, '#1e1b4b');
    gradient.addColorStop(0.55, '#0f172a');
    gradient.addColorStop(1, '#083344');
    ctx.fillStyle = gradient;
    ctx.fillRect(0, 0, 360, 640);
    ctx.strokeStyle = '#334155';
    ctx.lineWidth = 14;
    if (typeof ctx.roundRect === 'function') ctx.roundRect(7, 7, 346, 626, 30); else ctx.rect(7, 7, 346, 626);
    ctx.stroke();
    ctx.fillStyle = '#e2e8f0';
    ctx.font = '600 17px sans-serif';
    ctx.fillText('Lumex Emulator', 26, 46);
    ctx.font = '11px sans-serif';
    ctx.fillStyle = '#94a3b8';
    ctx.fillText(`${profile.name} · ${profile.width}×${profile.height} · ${profile.engine}`, 26, 68);
    ctx.fillStyle = '#a5b4fc';
    ctx.font = '800 40px sans-serif';
    ctx.fillText('LUMEX', 26, 330);
    ctx.font = '11px sans-serif';
    ctx.fillStyle = '#64748b';
    ctx.fillText(new Date().toLocaleString(), 26, 354);
    const link = document.createElement('a');
    link.download = `lumex-${profile.id}-${Date.now()}.png`;
    link.href = canvas.toDataURL('image/png');
    link.click();
    showSimHud('fa-camera', 'Screenshot saved', 100);
}

function emuHomeScreenHtml() {
    const now = new Date();
    const apps = [
        { name: 'Lumex', icon: 'fa-bolt', app: 'app', color: 'linear-gradient(135deg,#6366f1,#312e81)' },
        { name: 'Files', icon: 'fa-folder', app: 'files', color: 'linear-gradient(135deg,#38bdf8,#0369a1)' },
        { name: 'Camera', icon: 'fa-camera', app: 'camera', color: 'linear-gradient(135deg,#fb7185,#9f1239)' },
        { name: 'Maps', icon: 'fa-map', app: 'map', color: 'linear-gradient(135deg,#34d399,#065f46)' },
        { name: 'GPS', icon: 'fa-satellite-dish', app: 'gps', color: 'linear-gradient(135deg,#a78bfa,#5b21b6)' },
        { name: 'Settings', icon: 'fa-gear', app: 'settings', color: 'linear-gradient(135deg,#94a3b8,#334155)' },
        { name: 'Browser', icon: 'fa-globe', app: 'browser', color: 'linear-gradient(135deg,#60a5fa,#1d4ed8)' },
        { name: 'Album', icon: 'fa-images', app: 'album', color: 'linear-gradient(135deg,#fbbf24,#b45309)' },
        { name: 'Wi-Fi', icon: 'fa-wifi', app: 'wifi', color: 'linear-gradient(135deg,#22d3ee,#0e7490)' },
        { name: 'Bluetooth', icon: 'fa-bluetooth-b', app: 'bluetooth', color: 'linear-gradient(135deg,#818cf8,#3730a3)' },
        { name: 'Terminal', icon: 'fa-terminal', app: 'app', color: 'linear-gradient(135deg,#4ade80,#166534)' },
        { name: 'Sound', icon: 'fa-volume-high', app: 'app', color: 'linear-gradient(135deg,#f472b6,#9d174d)' }
    ];
    const tile = item => `<button type="button" class="emu-app-tile" data-emu-app="${item.app}" data-emu-app-name="${item.name}" title="Open ${item.name}"><span class="emu-app-glyph" style="background:${item.color}"><i class="fa-solid ${item.icon}"></i></span><span>${item.name}</span></button>`;
    const dockIds = ['app', 'browser', 'camera', 'settings'];
    const dock = dockIds.map(id => apps.find(item => item.app === id)).filter(Boolean).map(tile).join('');
    return `<div class="emu-home"><div class="emu-home-wallpaper" style="cursor:pointer" data-emu-control="notification" title="Open notification shade / control center"><div style="display:flex;justify-content:space-between;align-items:flex-start"><div><div class="emu-home-clock">${now.toLocaleTimeString([], { hour: '2-digit', minute: '2-digit' })}</div><div class="emu-home-date">${now.toLocaleDateString([], { weekday: 'long', day: 'numeric', month: 'short' })}</div></div><div style="text-align:right"><i class="fa-solid fa-cloud-sun text-sky-200"></i><div style="font-size:9px;color:#e2e8f0">26° C</div></div></div><div class="emu-home-grid">${apps.map(tile).join('')}</div><div class="emu-page-dots"><i class="active"></i><i></i><i></i></div><div class="emu-home-dock">${dock}</div></div></div>`;
}

function showEmuSensorOverlay(icon, title, detail) {
    const overlay = document.getElementById('emuSensorOverlay');
    if (!overlay) return;
    overlay.classList.remove('hidden');
    const iconEl = document.getElementById('emuSensorIcon');
    const titleEl = document.getElementById('emuSensorTitle');
    const detailEl = document.getElementById('emuSensorDetail');
    if (iconEl) iconEl.className = `fa-solid ${icon} text-lg text-indigo-300`;
    if (titleEl) titleEl.textContent = title;
    if (detailEl) detailEl.textContent = detail;
}

function hideEmuSensorOverlay() {
    document.getElementById('emuSensorOverlay')?.classList.add('hidden');
    document.getElementById('emuCameraVideo')?.classList.add('hidden');
    document.getElementById('emuCameraFallback')?.classList.add('hidden');
    document.getElementById('emuMicCanvas')?.classList.add('hidden');
}

function stopEmuCamera() {
    if (emuCameraTimer) clearTimeout(emuCameraTimer);
    emuCameraTimer = null;
    emuCameraStream?.getTracks().forEach(track => track.stop());
    emuCameraStream = null;
    const video = document.getElementById('emuCameraVideo');
    if (video) {
        video.pause();
        video.srcObject = null;
        video.classList.add('hidden');
    }
    const appVideo = document.getElementById('emuCameraAppVideo');
    if (appVideo) {
        appVideo.pause();
        appVideo.srcObject = null;
        appVideo.classList.add('hidden');
    }
    document.getElementById('emuCameraFallback')?.classList.add('hidden');
    document.getElementById('emuCameraAppFallback')?.classList.add('hidden');
}

function stopEmuMic() {
    if (emuMicTimer) clearTimeout(emuMicTimer);
    emuMicTimer = null;
    emuMicStream?.getTracks().forEach(track => track.stop());
    emuMicStream = null;
    emuMicAnalyser = null;
    document.getElementById('emuMicCanvas')?.classList.add('hidden');
}

function drawEmuCameraFallback() {
    const canvas = document.getElementById('emuCameraFallback');
    if (!canvas) return;
    canvas.width = 320;
    canvas.height = 240;
    const ctx = canvas.getContext('2d');
    if (!ctx) return;
    canvas.classList.remove('hidden');
    const label = LUMEX_EMU_STATE.camera === 'front' ? 'FRONT CAMERA' : 'REAR CAMERA';
    const draw = () => {
        const gradient = ctx.createLinearGradient(0, 0, 320, 240);
        gradient.addColorStop(0, '#0f172a');
        gradient.addColorStop(1, LUMEX_EMU_STATE.camera === 'front' ? '#1e3a8a' : '#064e3b');
        ctx.fillStyle = gradient;
        ctx.fillRect(0, 0, 320, 240);
        ctx.strokeStyle = '#334155aa';
        for (let x = 0; x < 320; x += 32) {
            ctx.beginPath();
            ctx.moveTo(x, 0);
            ctx.lineTo(x, 240);
            ctx.stroke();
        }
        for (let y = 0; y < 240; y += 32) {
            ctx.beginPath();
            ctx.moveTo(0, y);
            ctx.lineTo(320, y);
            ctx.stroke();
        }
        ctx.fillStyle = '#e2e8f0';
        ctx.font = 'bold 16px monospace';
        ctx.textAlign = 'center';
        ctx.fillText(label, 160, 116);
        ctx.font = '11px monospace';
        ctx.fillText(new Date().toLocaleTimeString(), 160, 138);
        emuCameraTimer = setTimeout(draw, 120);
    };
    draw();
}

function drawEmuMicWaveform() {
    const canvas = document.getElementById('emuMicCanvas');
    if (!canvas) return;
    canvas.width = 320;
    canvas.height = 240;
    const ctx = canvas.getContext('2d');
    if (!ctx) return;
    canvas.classList.remove('hidden');
    const data = emuMicAnalyser ? new Uint8Array(emuMicAnalyser.frequencyBinCount) : null;
    const draw = () => {
        ctx.fillStyle = '#020617';
        ctx.fillRect(0, 0, 320, 240);
        ctx.strokeStyle = '#fb7185';
        ctx.lineWidth = 2;
        ctx.beginPath();
        if (data && emuMicAnalyser) emuMicAnalyser.getByteTimeDomainData(data);
        for (let x = 0; x < 320; x += 2) {
            const sample = data ? (data[Math.floor(x / 2) % data.length] - 128) / 128 : Math.sin((x + Date.now() / 12) / 18) * 0.45;
            const y = 120 + sample * 80;
            if (x === 0) ctx.moveTo(x, y);
            else ctx.lineTo(x, y);
        }
        ctx.stroke();
        ctx.fillStyle = '#fda4af';
        ctx.font = 'bold 13px monospace';
        ctx.textAlign = 'center';
        ctx.fillText(emuMicStream ? 'LIVE MICROPHONE' : 'SIMULATED MICROPHONE', 160, 32);
        emuMicTimer = setTimeout(draw, 60);
    };
    draw();
}

function syncEmuCameraAppPreview() {
    const video = document.getElementById('emuCameraAppVideo');
    const canvas = document.getElementById('emuCameraAppFallback');
    if (!video || !canvas) return;
    if (LUMEX_EMU_STATE.camera === 'off') {
        video.classList.add('hidden');
        canvas.classList.add('hidden');
        return;
    }
    if (emuCameraStream) {
        video.srcObject = emuCameraStream;
        video.classList.remove('hidden');
        canvas.classList.add('hidden');
        video.play().catch(() => {});
        return;
    }
    video.classList.add('hidden');
    canvas.classList.remove('hidden');
    canvas.width = 320;
    canvas.height = 240;
    const ctx = canvas.getContext('2d');
    if (!ctx) return;
    const gradient = ctx.createLinearGradient(0, 0, 320, 240);
    gradient.addColorStop(0, '#0f172a');
    gradient.addColorStop(1, LUMEX_EMU_STATE.camera === 'front' ? '#1e3a8a' : '#064e3b');
    ctx.fillStyle = gradient;
    ctx.fillRect(0, 0, 320, 240);
    ctx.fillStyle = '#cbd5e1';
    ctx.font = 'bold 13px monospace';
    ctx.textAlign = 'center';
    ctx.fillText(`${LUMEX_EMU_STATE.camera.toUpperCase()} CAMERA PREVIEW`, 160, 116);
    ctx.font = '10px monospace';
    ctx.fillText(new Date().toLocaleTimeString(), 160, 134);
}

async function setEmuCameraMode(mode) {
    if (mode === 'off') {
        stopEmuCamera();
        LUMEX_EMU_STATE.camera = 'off';
        if (!LUMEX_EMU_STATE.mic) hideEmuSensorOverlay();
        updateEmulatorControlUi();
        refreshEmulatorChrome();
        syncEmuCameraAppPreview();
        showEmulatorStatus('Camera', 'Camera disabled.');
        return false;
    }
    if (LUMEX_EMU_STATE.camera === mode && emuCameraStream) {
        syncEmuCameraAppPreview();
        return true;
    }

    stopEmuCamera();
    LUMEX_EMU_STATE.camera = mode;
    updateEmulatorControlUi();
    refreshEmulatorChrome();
    const modeLabel = mode === 'front' ? 'Front' : 'Back';
    const appIsOpen = LUMEX_EMU_STATE.screen === 'camera' && !LUMEX_EMU_STATE.cameraGalleryOpen;
    if (appIsOpen) hideEmuSensorOverlay();
    else showEmuSensorOverlay('fa-camera', `Camera · ${modeLabel}`, 'Requesting camera permission…');
    let live = false;
    let failure = '';
    try {
        if (!navigator.mediaDevices?.getUserMedia) {
            failure = 'Camera capture is unavailable in this browser context.';
        } else {
            const facing = mode === 'front' ? 'user' : 'environment';
            emuCameraStream = await navigator.mediaDevices.getUserMedia({ video: { facingMode: facing }, audio: false });
            const video = document.getElementById('emuCameraVideo');
            if (video) {
                video.srcObject = emuCameraStream;
                video.classList.remove('hidden');
                await video.play();
                live = true;
            }
        }
    } catch (error) {
        failure = error.message || 'Camera permission was denied.';
        logToConsole(`[Emulator Camera] ${failure}`);
        stopEmuCamera();
    }
    if (!live) drawEmuCameraFallback();
    syncEmuCameraAppPreview();
    const appIsVisible = LUMEX_EMU_STATE.screen === 'camera';
    if (appIsVisible) hideEmuSensorOverlay();
    if (appIsVisible && !LUMEX_EMU_STATE.cameraGalleryOpen) renderEmulatorScreen('camera');
    const detailEl = document.getElementById('emuSensorDetail');
    if (!appIsVisible) {
        showEmuSensorOverlay('fa-camera', `Camera · ${modeLabel}`, `${live ? 'Live' : 'Simulated'} ${mode} camera${failure ? ` · ${failure}` : ''}`);
        if (detailEl) detailEl.textContent = `${live ? 'Live' : 'Simulated'} ${mode} camera${failure ? ` · ${failure}` : ''}`;
    }
    showEmulatorStatus('Camera', live ? `${modeLabel} camera is live.` : `Showing simulated ${modeLabel.toLowerCase()} preview${failure ? `: ${failure}` : ' because camera access is unavailable.'}`, failure ? 'error' : 'success');
    return live;
}

async function cycleEmuCamera() {
    const modes = ['off', 'front', 'back'];
    const nextMode = modes[(modes.indexOf(LUMEX_EMU_STATE.camera) + 1) % modes.length];
    return setEmuCameraMode(nextMode);
}

async function toggleEmuMic() {
    if (LUMEX_EMU_STATE.mic) {
        stopEmuMic();
        LUMEX_EMU_STATE.mic = false;
        if (LUMEX_EMU_STATE.camera !== 'off') showEmuSensorOverlay('fa-camera', `Camera · ${LUMEX_EMU_STATE.camera}`, 'Camera preview active');
        else hideEmuSensorOverlay();
        updateEmulatorControlUi();
        refreshEmulatorChrome();
        showEmulatorStatus('Mic', 'Microphone disabled.');
        return;
    }
    LUMEX_EMU_STATE.mic = true;
    updateEmulatorControlUi();
    refreshEmulatorChrome();
    showEmuSensorOverlay('fa-microphone', 'Microphone', 'Requesting microphone access…');
    let live = false;
    try {
        if (navigator.mediaDevices?.getUserMedia) {
            emuMicStream = await navigator.mediaDevices.getUserMedia({ audio: true, video: false });
            const AudioContextClass = window.AudioContext || window.webkitAudioContext;
            if (AudioContextClass) {
                emuAudioContext ||= new AudioContextClass();
                const source = emuAudioContext.createMediaStreamSource(emuMicStream);
                emuMicAnalyser = emuAudioContext.createAnalyser();
                emuMicAnalyser.fftSize = 1024;
                source.connect(emuMicAnalyser);
                live = true;
            }
        }
    } catch (e) {
        logToConsole(`[Emulator Mic] ${e.message}`);
    }
    drawEmuMicWaveform();
    const detailEl = document.getElementById('emuSensorDetail');
    if (detailEl) detailEl.textContent = `${live ? 'Live' : 'Simulated'} input · waveform visible`;
    showEmulatorStatus('Mic', `${live ? 'Live' : 'Simulated'} microphone input active.`);
}

function closeEmuSensor() {
    stopEmuCamera();
    stopEmuMic();
    LUMEX_EMU_STATE.camera = 'off';
    LUMEX_EMU_STATE.mic = false;
    hideEmuSensorOverlay();
    syncEmuCameraAppPreview();
    updateEmulatorControlUi();
    refreshEmulatorChrome();
    showEmulatorStatus('Sensors', 'Camera and microphone disabled.');
}

function cycleEmuInputMode() {
    const modes = ['swipe', 'pinch', 'rotate'];
    LUMEX_EMU_STATE.gesture = modes[(modes.indexOf(LUMEX_EMU_STATE.gesture) + 1) % modes.length];
    LUMEX_EMU_STATE.touch = true;
    updateEmulatorControlUi();
    emuBeep(560);
    showEmulatorStatus('Input', `Mode: ${LUMEX_EMU_STATE.gesture}. Drag or touch the screen.`);
}

function cycleEmuGesture() {
    cycleEmuInputMode();
}

function simulateEmuGesture(type, detail) {
    LUMEX_EMU_STATE.lastGesture = type;
    const marker = document.getElementById('emuTouchMarker');
    if (marker) {
        marker.style.left = '50%';
        marker.style.top = '50%';
        marker.classList.add('active');
        setTimeout(() => marker.classList.remove('active'), 280);
    }
    emuBeep(740);
    showEmulatorStatus('Gesture', `${type}: ${detail}`);
}

function toggleEmuKeyboard() {
    LUMEX_EMU_STATE.keyboard = !LUMEX_EMU_STATE.keyboard;
    updateEmulatorControlUi();
    if (LUMEX_EMU_STATE.keyboard) showEmulatorStatus('Keyboard', 'On-screen and physical keyboard input enabled.');
}

function emuType(value) {
    if (LUMEX_ANDROID_STATE.enabled && LUMEX_ANDROID_STATE.booted) {
        if (value === 'Shift' || /^\d{3}$/.test(value)) return;
        if (value === 'backspace') void sendAndroidAvdInput('key', { key: 'KEYCODE_DEL' });
        else if (value === 'enter' || value === 'Enter') void sendAndroidAvdInput('key', { key: 'KEYCODE_ENTER' });
        else if (value === 'space') void sendAndroidAvdInput('text', { text: ' ' });
        else void sendAndroidAvdInput('text', { text: String(value) });
        return;
    }
    if (value === 'backspace') LUMEX_EMU_STATE.keyboardText = LUMEX_EMU_STATE.keyboardText.slice(0, -1);
    else if (value === 'enter' || value === 'Enter') LUMEX_EMU_STATE.keyboardText += '\n';
    else if (value === 'space') LUMEX_EMU_STATE.keyboardText += ' ';
    else if (value === 'Shift' || /^\d{3}$/.test(value)) return;
    else LUMEX_EMU_STATE.keyboardText += value;
    updateEmulatorControlUi();
    showEmulatorStatus('Keyboard', `Input: ${LUMEX_EMU_STATE.keyboardText.replace(/\n/g, '↵') || 'empty'}`);
}

function emuMapScreenHtml() {
    const place = LUMEX_EMU_STATE.mapPlace || { name: 'Lumex HQ', ...LUMEX_EMU_STATE.coords };
    const coords = `${place.lat.toFixed(4)}, ${place.lon.toFixed(4)}`;
    const scale = (1 + (LUMEX_EMU_STATE.mapZoom - 1) * 0.075).toFixed(2);
    const pan = LUMEX_EMU_STATE.mapPan || { x: 0, y: 0 };
    const route = LUMEX_EMU_STATE.mapRoute;
    const theme = emuTheme();
    const layerClass = LUMEX_EMU_STATE.mapLayer === 'satellite' ? 'emu-map-satellite' : LUMEX_EMU_STATE.mapLayer === 'transit' ? 'emu-map-transit' : '';
    return `<div class="flex flex-col gap-2">
        <div class="emu-panel">
            <div class="emu-panel-title flex items-center justify-between"><span>Maps · ${escapeHtml(theme.family)}</span><span class="emu-chip"><i class="fa-solid fa-layer-group"></i>${escapeHtml(LUMEX_EMU_STATE.mapLayer)}</span></div>
            <div class="flex gap-1.5"><input id="emuMapSearch" class="emu-field" placeholder="Search places or lat,lon" value="${escapeHtml(LUMEX_EMU_STATE.mapSearchQuery)}" onkeydown="if(event.key==='Enter'){event.preventDefault();runEmuAppAction('mapSearch',this)}"><button type="button" data-emu-app-action="mapSearch" class="emu-native-btn" title="Search"><i class="fa-solid fa-magnifying-glass"></i></button></div>
            <div class="mt-2 flex flex-wrap gap-1">${LUMEX_EMU_STATE.mapFavorites.map(favorite => `<button type="button" data-emu-app-action="mapSearch" data-emu-map-query="${escapeHtml(favorite)}" class="emu-chip"><i class="fa-regular fa-bookmark"></i>${escapeHtml(favorite)}</button>`).join('')}</div>
        </div>
        <div id="emuMapCanvas" class="emu-map-canvas ${layerClass}" data-emu-map-canvas="true">
            <div class="emu-map-layer" style="transform:translate(${pan.x}px,${pan.y}px) scale(${scale})">
                <span class="emu-map-road" style="left:12%;top:44%;width:76%;height:8px;transform:rotate(-14deg)"></span>
                <span class="emu-map-road" style="left:48%;top:8%;width:8px;height:84%;transform:rotate(9deg)"></span>
                <span class="emu-map-road" style="left:4%;top:76%;width:66%;height:5px;transform:rotate(8deg)"></span>
                ${route ? '<span class="emu-map-route"></span>' : ''}
                <i id="emuMapPin" class="fa-solid fa-location-dot emu-map-pin"></i>
            </div>
            <span class="emu-map-compass">N ↑</span>
            <span id="emuMapPlaceLabel" class="emu-map-place-label">${escapeHtml(place.name)}</span>
            <span class="emu-map-zoom-controls"><button type="button" data-emu-app-action="mapZoomIn" class="emu-secondary-btn" title="Zoom in">+</button><button type="button" data-emu-app-action="mapZoomOut" class="emu-secondary-btn" title="Zoom out">−</button></span>
        </div>
        <div class="emu-panel">
            <div class="flex items-center justify-between text-[9px]"><span id="emuMapCoordinates" class="text-slate-300"><i class="fa-solid fa-location-crosshairs mr-1 text-cyan-300"></i>${coords}</span><span class="emu-panel-subtle">Zoom ${LUMEX_EMU_STATE.mapZoom} · drag to pan</span></div>
            ${route ? `<div class="mt-2 rounded border border-emerald-800 bg-emerald-950/50 p-2 text-[9px] text-emerald-200"><i class="fa-solid fa-route mr-1"></i>${escapeHtml(route.from)} → ${escapeHtml(route.to)} · ${route.distance} km · ${route.duration} min</div>` : ''}
            <div class="mt-2 flex gap-1.5"><input id="emuMapDestination" class="emu-field" placeholder="Destination" onkeydown="if(event.key==='Enter'){event.preventDefault();runEmuAppAction('mapDirections',this)}"><button type="button" data-emu-app-action="mapDirections" class="emu-native-btn"><i class="fa-solid fa-route mr-1"></i>Go</button></div>
            <div class="mt-2 grid grid-cols-3 gap-1.5">
                <button type="button" data-emu-app-action="mapLocate" class="emu-secondary-btn"><i class="fa-solid fa-crosshairs mr-1"></i>Locate</button>
                <button type="button" data-emu-app-action="mapLayer" class="emu-secondary-btn"><i class="fa-solid fa-layer-group mr-1"></i>Layer</button>
                <button type="button" data-emu-app-action="mapSaveFavorite" class="emu-secondary-btn"><i class="fa-regular fa-bookmark mr-1"></i>Save</button>
            </div>
        </div>
        <a href="https://www.openstreetmap.org/?mlat=${place.lat}&amp;mlon=${place.lon}#map=${LUMEX_EMU_STATE.mapZoom}/${place.lat}/${place.lon}" target="_blank" rel="noopener noreferrer" class="text-center text-[9px] text-indigo-300 hover:underline">Open this location in OpenStreetMap</a>
    </div>`;
}

function emulatorFileEntries(path) {
    const root = '/storage/emulated/0';
    const sampleImage = title => `data:image/svg+xml;utf8,${encodeURIComponent(`<svg xmlns="http://www.w3.org/2000/svg" width="640" height="480"><defs><linearGradient id="g" x1="0" y1="0" x2="1" y2="1"><stop stop-color="#312e81"/><stop offset="1" stop-color="#0ea5e9"/></linearGradient></defs><rect width="640" height="480" fill="url(#g)"/><circle cx="480" cy="120" r="54" fill="#fde68a" opacity=".85"/><path d="M0 360 L180 210 L320 330 L440 250 L640 400 V480 H0Z" fill="#020617" opacity=".72"/><text x="32" y="60" fill="#e0e7ff" font-family="sans-serif" font-size="28">${title}</text></svg>`)}`;
    const folders = {
        [root]: ['DCIM', 'Documents', 'Downloads', 'Lumex', 'Pictures', 'Bluetooth'],
        [`${root}/DCIM`]: ['Camera'],
        [`${root}/Lumex`]: ['Assets']
    };
    const files = {
        [`${root}/Documents`]: [
            { name: 'notes.txt', content: 'Notes\n\nFiles in this emulator are stored in a simulated device filesystem.' },
            { name: 'readme.md', content: '# Documents\n\nThis folder is part of the Lumex emulator.' },
            { name: 'contacts.vcf', content: 'BEGIN:VCARD\nFN:Lumex Support\nTEL:+880-0000\nEND:VCARD' }
        ],
        [`${root}/Downloads`]: [
            { name: 'build.log', content: '[Build] Lumex target preview\n[Status] Ready' },
            { name: 'sample.json', content: '{\n  "device": "Lumex Emulator",\n  "status": "ready"\n}' },
            { name: 'lumex-app.apk', content: 'Simulated Android package · 24.6 MB' }
        ],
        [`${root}/Lumex`]: [
            { name: 'main.lumex', content: 'app LumexPreview {\n    screen Home {\n        text "Hello from Lumex"\n    }\n}' },
            { name: 'app_data.lumexdb', content: 'Lumex emulator database preview\nTables: settings, recent_files' }
        ],
        [`${root}/Lumex/Assets`]: [
            { name: 'theme.lumex', content: 'screen ThemePreview {\n  Container("Lumex native theme")\n}' }
        ],
        [`${root}/Pictures`]: [
            { name: 'wallpaper.jpg', kind: 'image', content: 'Sample wallpaper image.', dataUrl: sampleImage('Lumex Wallpaper') },
            { name: 'gradient.png', kind: 'image', content: 'Sample gradient image.', dataUrl: sampleImage('Gradient') }
        ],
        [`${root}/Bluetooth`]: [
            { name: 'pairing.log', content: 'Bluetooth pairing log\nNo paired devices in this session.' }
        ]
    };
    const deleted = new Set(LUMEX_EMU_STATE.deletedFilePaths);
    const folderNames = [...(folders[path] || []), ...(LUMEX_EMU_STATE.virtualFolders[path] || [])]
        .filter((name, index, all) => all.indexOf(name) === index && !deleted.has(`${path}/${name}`));
    const fileEntries = [...(files[path] || []), ...(LUMEX_EMU_STATE.virtualFiles[path] || [])]
        .filter((file, index, all) => all.findIndex(item => item.name === file.name) === index && !deleted.has(`${path}/${file.name}`));
    const entries = folderNames.map(name => ({ name, type: 'folder', modified: 'now' }));
    const currentFiles = fileEntries.map(file => ({ ...file, type: 'file', modified: file.modified || 'today' }));
    if (path === `${root}/DCIM/Camera`) {
        LUMEX_EMU_STATE.cameraPhotos.forEach(photo => {
            if (!currentFiles.some(file => file.name === photo.name)) currentFiles.unshift({
                name: photo.name,
                type: 'file',
                kind: 'image',
                content: `${photo.simulated ? 'Simulated' : 'Camera'} capture · ${photo.createdAt}`,
                dataUrl: photo.dataUrl,
                modified: photo.createdAt
            });
        });
    }
    const sort = LUMEX_EMU_STATE.filesSort;
    const compare = (a, b) => {
        if (a.type !== b.type) return a.type === 'folder' ? -1 : 1;
        if (sort === 'size') return (a.size || 0) - (b.size || 0);
        if (sort === 'modified') return String(a.modified).localeCompare(String(b.modified));
        return a.name.localeCompare(b.name);
    };
    return [...entries, ...currentFiles].sort(compare);
}

function emulatorFileByPath(path) {
    const separator = path.lastIndexOf('/');
    if (separator <= 0) return null;
    const parent = path.slice(0, separator);
    const name = path.slice(separator + 1);
    return emulatorFileEntries(parent).find(entry => entry.name === name) || null;
}

function emuFilesScreenHtml() {
    const root = '/storage/emulated/0';
    const path = LUMEX_EMU_STATE.filesPath;
    const selectedPath = LUMEX_EMU_STATE.selectedFilePath;
    const theme = emuTheme();
    const header = `<div class="emu-panel">
        <div class="emu-panel-title flex items-center justify-between"><span>File Manager · ${escapeHtml(theme.family)}</span><span class="emu-chip"><i class="fa-solid fa-database"></i>Emulator storage</span></div>
        <div class="flex items-center gap-1.5"><button type="button" data-emu-app-action="fileHome" class="emu-secondary-btn" title="Storage root"><i class="fa-solid fa-house"></i></button><button type="button" data-emu-app-action="fileUp" class="emu-secondary-btn" title="Up" ${path === root ? 'disabled' : ''}><i class="fa-solid fa-arrow-up"></i></button><span class="emu-field flex-1 font-mono">${escapeHtml(path)}</span></div>
        <div class="mt-2 flex gap-1.5"><input id="emuFilesSearch" class="emu-field" placeholder="Filter this folder" value="${escapeHtml(LUMEX_EMU_STATE.filesQuery)}" onkeydown="if(event.key==='Enter'){event.preventDefault();runEmuAppAction('fileSearch',this)}"><button type="button" data-emu-app-action="fileSearch" class="emu-native-btn"><i class="fa-solid fa-magnifying-glass"></i></button></div>
        <div class="mt-2 flex flex-wrap gap-1.5"><button type="button" data-emu-app-action="fileNewFolder" class="emu-secondary-btn"><i class="fa-regular fa-folder-plus mr-1"></i>New folder</button><button type="button" data-emu-app-action="fileSort" class="emu-secondary-btn"><i class="fa-solid fa-arrow-down-a-z mr-1"></i>${escapeHtml(LUMEX_EMU_STATE.filesSort)}</button><button type="button" data-emu-app-action="fileViewToggle" class="emu-secondary-btn"><i class="fa-solid fa-grip mr-1"></i>${escapeHtml(LUMEX_EMU_STATE.filesView)}</button><button type="button" data-emu-app-action="filePaste" class="emu-secondary-btn" ${LUMEX_EMU_STATE.fileClipboard ? '' : 'disabled'}><i class="fa-solid fa-paste mr-1"></i>Paste</button></div>
    </div>`;
    if (selectedPath) {
        const file = emulatorFileByPath(selectedPath);
        if (!file) {
            LUMEX_EMU_STATE.selectedFilePath = '';
            return emuFilesScreenHtml();
        }
        const photoIndex = LUMEX_EMU_STATE.cameraPhotos.findIndex(photo => photo.name === file.name);
        const viewer = file.dataUrl && photoIndex >= 0
            ? `<div class="emu-photo-viewer"><img src="${file.dataUrl}" alt="${escapeHtml(file.name)}"><div class="flex items-center justify-between"><button type="button" data-emu-app-action="albumPrev" class="emu-secondary-btn"><i class="fa-solid fa-angle-left mr-1"></i>Prev</button><span class="emu-chip">${photoIndex + 1} / ${LUMEX_EMU_STATE.cameraPhotos.length}</span><button type="button" data-emu-app-action="albumNext" class="emu-secondary-btn">Next<i class="fa-solid fa-angle-right ml-1"></i></button></div></div>`
            : file.dataUrl
                ? `<div class="emu-photo-viewer"><img src="${file.dataUrl}" alt="${escapeHtml(file.name)}"></div>`
                : file.kind === 'image'
                    ? '<div class="emu-panel text-center text-slate-400"><i class="fa-regular fa-image text-3xl"></i><div class="mt-2">Image placeholder</div></div>'
                    : `<pre class="emu-panel whitespace-pre-wrap break-words text-[10px]">${escapeHtml(file.content || 'No preview available.')}</pre>`;
        return `${header}<div class="emu-panel flex flex-col gap-2">
            <div class="flex items-center gap-2"><button type="button" data-emu-app-action="fileClosePreview" class="emu-secondary-btn"><i class="fa-solid fa-arrow-left mr-1"></i>Files</button><div class="min-w-0 flex-1 truncate font-mono text-[10px]">${escapeHtml(file.name)}</div></div>
            <div class="emu-panel-subtle">${escapeHtml(selectedPath)} · ${file.kind === 'image' ? 'image' : escapeHtml(file.name.split('.').pop().toUpperCase())}</div>
            ${viewer}
            <div class="flex flex-wrap gap-1.5"><button type="button" data-emu-app-action="fileProperties" class="emu-secondary-btn"><i class="fa-solid fa-circle-info mr-1"></i>Details</button><button type="button" data-emu-app-action="fileCopy" class="emu-secondary-btn"><i class="fa-regular fa-copy mr-1"></i>Copy</button><button type="button" data-emu-app-action="fileShare" class="emu-secondary-btn"><i class="fa-solid fa-share-nodes mr-1"></i>Share</button><button type="button" data-emu-app-action="fileDelete" class="emu-secondary-btn"><i class="fa-solid fa-trash mr-1"></i>Delete</button>${file.dataUrl ? '<button type="button" data-emu-app-action="albumOpen" class="emu-secondary-btn"><i class="fa-regular fa-images mr-1"></i>Album</button>' : ''}</div>
        </div>`;
    }
    const entries = emulatorFileEntries(path);
    const query = LUMEX_EMU_STATE.filesQuery.trim().toLowerCase();
    const visible = query ? entries.filter(entry => entry.name.toLowerCase().includes(query)) : entries;
    const folders = visible.filter(entry => entry.type === 'folder');
    const files = visible.filter(entry => entry.type === 'file');
    const folderHtml = LUMEX_EMU_STATE.filesView === 'grid'
        ? `<div class="emu-album-grid">${folders.map(folder => `<button type="button" class="emu-album-item flex flex-col items-center justify-center py-4" data-emu-app-action="fileOpenFolder" data-emu-file-path="${escapeHtml(`${path}/${folder.name}`)}"><i class="fa-solid fa-folder text-2xl text-amber-400"></i><span>${escapeHtml(folder.name)}</span></button>`).join('')}</div>`
        : `<div class="flex flex-col gap-1">${folders.map(folder => `<button type="button" class="emu-list-row" data-emu-app-action="fileOpenFolder" data-emu-file-path="${escapeHtml(`${path}/${folder.name}`)}"><i class="fa-solid fa-folder text-amber-400"></i><span class="flex-1 truncate">${escapeHtml(folder.name)}</span><span class="emu-panel-subtle">folder</span></button>`).join('')}</div>`;
    const fileHtml = LUMEX_EMU_STATE.filesView === 'grid'
        ? `<div class="emu-album-grid">${files.map(file => `<button type="button" class="emu-album-item" data-emu-app-action="fileOpen" data-emu-file-path="${escapeHtml(`${path}/${file.name}`)}">${file.dataUrl ? `<img src="${file.dataUrl}" alt="${escapeHtml(file.name)}">` : '<div class="flex h-[62px] items-center justify-center text-2xl text-indigo-300"><i class="fa-solid fa-file-lines"></i></div>'}<span>${escapeHtml(file.name)}</span></button>`).join('')}</div>`
        : `<div class="flex flex-col gap-1">${files.map(file => `<button type="button" class="emu-list-row" data-emu-app-action="fileOpen" data-emu-file-path="${escapeHtml(`${path}/${file.name}`)}"><i class="fa-solid ${file.kind === 'image' ? 'fa-image text-emerald-400' : 'fa-file-lines text-indigo-400'}"></i><span class="flex-1 truncate">${escapeHtml(file.name)}</span><span class="emu-panel-subtle">${escapeHtml(file.name.split('.').pop().toUpperCase())}</span></button>`).join('')}</div>`;
    return `${header}<div class="emu-panel flex flex-col gap-2">
        ${folders.length ? folderHtml : ''}
        ${files.length ? fileHtml : ''}
        ${visible.length ? '' : '<div class="emu-panel-subtle text-center">No matching files in this folder.</div>'}
        <div class="emu-panel-subtle">${folders.length} folders · ${files.length} files${query ? ' · filtered' : ''}</div>
    </div>`;
}

function emuCameraScreenHtml() {
    if (LUMEX_EMU_STATE.cameraGalleryOpen) {
        const photos = LUMEX_EMU_STATE.cameraPhotos;
        return `<div class="flex flex-col gap-2">
            <div class="emu-panel flex items-center justify-between"><button type="button" data-emu-app-action="cameraCloseGallery" class="emu-secondary-btn"><i class="fa-solid fa-arrow-left mr-1"></i>Camera</button><strong class="text-[10px]">Gallery</strong><button type="button" data-emu-app-action="albumOpen" class="emu-native-btn"><i class="fa-regular fa-images mr-1"></i>Album</button></div>
            ${photos.length ? `<div class="emu-album-grid">${photos.slice().reverse().map(photo => `<button type="button" class="emu-album-item" data-emu-app-action="albumOpenIndex" data-emu-album-index="${LUMEX_EMU_STATE.cameraPhotos.indexOf(photo)}"><img src="${photo.dataUrl}" alt="${escapeHtml(photo.name)}"><span>${escapeHtml(photo.name)}</span></button>`).join('')}</div>` : '<div class="emu-panel-subtle text-center">No photos yet. Capture an image to add it to the gallery.</div>'}
            <div class="emu-panel-subtle text-center">${photos.length} photo${photos.length === 1 ? '' : 's'} · saved to DCIM/Camera</div>
        </div>`;
    }
    const mode = LUMEX_EMU_STATE.camera === 'off' ? 'front' : LUMEX_EMU_STATE.camera;
    const previewStatus = emuCameraStream ? 'Live camera' : 'Simulated preview';
    const grid = LUMEX_EMU_STATE.cameraGrid ? '<span class="emu-camera-grid"></span>' : '';
    const shutterIcon = LUMEX_EMU_STATE.cameraMode === 'video' ? (LUMEX_EMU_STATE.cameraRecording ? 'fa-stop' : 'fa-video') : LUMEX_EMU_STATE.cameraMode === 'panorama' ? 'fa-expand' : 'fa-camera';
    return `<div class="flex flex-col gap-2">
        <div class="emu-panel flex flex-wrap items-center justify-between gap-1.5">
            <div class="flex gap-1">${['photo', 'video', 'panorama'].map(value => `<button type="button" data-emu-app-action="cameraMode" data-emu-camera-mode="${value}" class="${LUMEX_EMU_STATE.cameraMode === value ? 'emu-native-btn' : 'emu-secondary-btn'}">${value[0].toUpperCase() + value.slice(1)}</button>`).join('')}</div>
            <div class="flex gap-1"><button type="button" data-emu-app-action="cameraFlash" class="${LUMEX_EMU_STATE.cameraFlash ? 'emu-native-btn' : 'emu-secondary-btn'}" title="Flash"><i class="fa-solid fa-bolt"></i></button><button type="button" data-emu-app-action="cameraTimer" class="emu-secondary-btn" title="Timer">${LUMEX_EMU_STATE.cameraTimer}s</button><button type="button" data-emu-app-action="cameraGrid" class="${LUMEX_EMU_STATE.cameraGrid ? 'emu-native-btn' : 'emu-secondary-btn'}" title="Grid"><i class="fa-solid fa-grid-2"></i></button></div>
        </div>
        <div class="emu-camera-viewfinder">
            <video id="emuCameraAppVideo" class="emu-camera-app-video hidden" autoplay playsinline muted></video>
            <canvas id="emuCameraAppFallback" class="emu-camera-app-fallback hidden"></canvas>
            ${grid}
            <div class="emu-camera-controls-top"><span class="emu-chip">${mode.toUpperCase()} · ${previewStatus}</span><button type="button" data-emu-app-action="cameraZoomIn" class="emu-secondary-btn"><i class="fa-solid fa-plus"></i></button><span class="emu-chip">${LUMEX_EMU_STATE.cameraZoom.toFixed(1)}×</span><button type="button" data-emu-app-action="cameraZoomOut" class="emu-secondary-btn"><i class="fa-solid fa-minus"></i></button></div>
            <div class="emu-camera-focus"></div>
            <div class="emu-camera-controls-bottom">
                <button type="button" data-emu-app-action="albumOpen" class="emu-secondary-btn" title="Album"><i class="fa-regular fa-images"></i></button>
                <button type="button" data-emu-app-action="cameraShutter" class="emu-shutter ${LUMEX_EMU_STATE.cameraRecording ? 'is-recording' : ''}" title="Capture"><i class="fa-solid ${shutterIcon}"></i></button>
                <button type="button" data-emu-app-action="cameraFlip" class="emu-secondary-btn" title="Flip camera"><i class="fa-solid fa-camera-rotate"></i></button>
            </div>
            <div id="emuCameraFlash" class="emu-camera-flash"></div>
        </div>
        <div id="emuCameraCaptureCount" class="emu-panel-subtle text-center">Captures: ${LUMEX_EMU_STATE.cameraCaptures} · ${LUMEX_EMU_STATE.cameraRecording ? 'recording' : LUMEX_EMU_STATE.cameraMode} · DCIM/Camera</div>
    </div>`;
}

function emuAlbumScreenHtml() {
    const photos = LUMEX_EMU_STATE.cameraPhotos;
    const index = LUMEX_EMU_STATE.albumViewerIndex;
    const photo = photos[index];
    if (photo) {
        return `<div class="emu-photo-viewer">
            <div class="emu-panel flex items-center justify-between"><button type="button" data-emu-app-action="albumClose" class="emu-secondary-btn"><i class="fa-solid fa-arrow-left mr-1"></i>Album</button><strong>${escapeHtml(photo.name)}</strong><span class="emu-chip">${index + 1} / ${photos.length}</span></div>
            <img src="${photo.dataUrl}" alt="${escapeHtml(photo.name)}">
            <div class="emu-panel flex flex-wrap justify-between gap-1.5"><button type="button" data-emu-app-action="albumPrev" class="emu-secondary-btn"><i class="fa-solid fa-angle-left mr-1"></i>Prev</button><button type="button" data-emu-app-action="albumDetails" class="emu-secondary-btn"><i class="fa-solid fa-circle-info mr-1"></i>Details</button><button type="button" data-emu-app-action="albumShare" class="emu-secondary-btn"><i class="fa-solid fa-share-nodes mr-1"></i>Share</button><button type="button" data-emu-app-action="albumDelete" class="emu-secondary-btn"><i class="fa-solid fa-trash mr-1"></i>Delete</button><button type="button" data-emu-app-action="albumNext" class="emu-secondary-btn">Next<i class="fa-solid fa-angle-right ml-1"></i></button></div>
            <div class="emu-panel-subtle text-center">${escapeHtml(photo.createdAt)} · ${photo.simulated ? 'Simulated capture' : 'Live camera capture'}</div>
        </div>`;
    }
    return `<div class="flex flex-col gap-2">
        <div class="emu-panel flex items-center justify-between"><strong>Album · DCIM/Camera</strong><span class="emu-chip">${photos.length} photos</span></div>
        ${photos.length ? `<div class="emu-album-grid">${photos.slice().reverse().map(item => `<button type="button" class="emu-album-item" data-emu-app-action="albumOpenIndex" data-emu-album-index="${photos.indexOf(item)}"><img src="${item.dataUrl}" alt="${escapeHtml(item.name)}"><span>${escapeHtml(item.name)}</span></button>`).join('')}</div>` : '<div class="emu-panel-subtle text-center">No photos yet. Open Camera and capture one.</div>'}
    </div>`;
}

function emuBrowserScreenHtml() {
    const url = LUMEX_EMU_STATE.browserUrl;
    const theme = emuTheme();
    return `<div class="emu-browser-shell">
        <iframe id="emuBrowserFrame" class="emu-browser-viewport" src="${escapeHtml(url)}" title="${escapeHtml(theme.engine || 'Browser')} page view" sandbox="allow-forms allow-scripts" referrerpolicy="no-referrer" loading="lazy"></iframe>
        <div id="emuBrowserStatus" class="emu-browser-caption truncate">${escapeHtml(url)} · ${escapeHtml(theme.engine || 'Browser')}</div>
    </div>`;
}

function emuBluetoothScreenHtml() {
    const devices = LUMEX_EMU_STATE.bluetoothDevices;
    const connected = devices.filter(device => device.connected);
    const webBluetooth = Boolean(navigator.bluetooth?.requestDevice);
    return `<div class="flex flex-col gap-2">
        <div class="emu-panel flex items-center justify-between">
            <div><div class="emu-panel-title">Bluetooth</div><div class="emu-panel-subtle">${LUMEX_EMU_STATE.bluetooth ? `Radio on · ${connected.length} connected` : 'Radio off'}</div></div>
            <button type="button" data-emu-app-action="bluetoothToggle" class="emu-toggle-track ${LUMEX_EMU_STATE.bluetooth ? 'is-on' : ''}" title="Toggle Bluetooth emulation" aria-pressed="${LUMEX_EMU_STATE.bluetooth}"></button>
        </div>
        <div class="emu-panel">
            <div class="flex gap-1.5"><button type="button" data-emu-app-action="bluetoothScan" class="emu-native-btn flex-1"><i class="fa-solid fa-magnifying-glass mr-1"></i>Find devices</button><button type="button" data-emu-app-action="bluetoothPairCode" class="emu-secondary-btn"><i class="fa-solid fa-key mr-1"></i>PIN</button></div>
            <div class="emu-panel-subtle mt-2">${webBluetooth ? 'Web Bluetooth is available; Find devices opens the native chooser.' : 'Web Bluetooth is unavailable; discovery uses demo devices.'}${LUMEX_EMU_STATE.bluetoothPairingId ? ` Pairing ${escapeHtml(LUMEX_EMU_STATE.bluetoothPairingId)}.` : ''}</div>
        </div>
        <div class="flex flex-col gap-1.5">${devices.length ? devices.map(device => `<div class="emu-list-row"><i class="fa-brands fa-bluetooth-b text-sky-300"></i><div class="min-w-0 flex-1"><div class="truncate text-[10px]">${escapeHtml(device.name)}</div><div class="emu-panel-subtle">${device.connected ? 'Connected' : 'Paired'} · ${device.simulated ? 'demo device' : 'hardware device'}</div></div><button type="button" data-emu-app-action="${device.connected ? 'bluetoothDisconnect' : 'bluetoothConnect'}" data-emu-device-id="${escapeHtml(device.id)}" class="${device.connected ? 'emu-secondary-btn' : 'emu-native-btn'}">${device.connected ? 'Disconnect' : 'Connect'}</button><button type="button" data-emu-app-action="bluetoothForget" data-emu-device-id="${escapeHtml(device.id)}" class="emu-secondary-btn" title="Forget device"><i class="fa-solid fa-trash"></i></button></div>`).join('') : '<div class="emu-panel-subtle text-center">No devices paired. Choose Find devices to scan.</div>'}</div>
        <div class="emu-panel-subtle">The browser cannot toggle the host radio; this switch controls the Lumex emulator radio.</div>
    </div>`;
}

function emuWifiScreenHtml() {
    const enabled = LUMEX_EMU_STATE.wifiEnabled;
    const networks = LUMEX_EMU_STATE.wifiNetworks;
    return `<div class="flex flex-col gap-2">
        <div class="emu-panel flex items-center justify-between">
            <div><div class="emu-panel-title">Wi-Fi</div><div class="emu-panel-subtle">${enabled ? `Connected to ${escapeHtml(LUMEX_EMU_STATE.wifiSsid)}` : 'Wi-Fi disabled'}</div></div>
            <button type="button" data-emu-app-action="wifiToggle" class="emu-toggle-track ${enabled ? 'is-on' : ''}" title="Toggle Wi-Fi" aria-pressed="${enabled}"></button>
        </div>
        <div class="emu-panel">
            <div class="flex gap-1.5"><button type="button" data-emu-app-action="wifiScan" class="emu-native-btn flex-1"><i class="fa-solid fa-rotate mr-1"></i>Scan networks</button><button type="button" data-emu-app-action="wifiDetails" class="emu-secondary-btn"><i class="fa-solid fa-circle-info mr-1"></i>Details</button></div>
            <div class="emu-panel-subtle mt-2">IP 10.0.${LUMEX_EMU_STATE.network === 'offline' ? '0.1' : '2.41'} · ${LUMEX_EMU_STATE.network === 'cellular' ? 'cellular fallback' : enabled ? 'link 866 Mbps' : 'no link'}</div>
        </div>
        <div class="flex flex-col gap-1.5">${networks.map(network => {
            const connected = enabled && network.connected;
            const bars = network.signal > 70 ? 4 : network.signal > 50 ? 3 : network.signal > 30 ? 2 : 1;
            return `<div class="emu-list-row"><i class="fa-solid ${connected ? 'fa-wifi' : 'fa-wifi-slash'} ${connected ? 'text-sky-300' : 'text-slate-500'}"></i><div class="min-w-0 flex-1"><div class="truncate text-[10px]">${escapeHtml(network.ssid)} ${network.security === 'Open' ? '' : '<i class="fa-solid fa-lock ml-1 text-[8px]"></i>'}</div><div class="emu-panel-subtle">${'▂▄▆█'.slice(0, bars)} · ${network.security} · ${network.signal}%</div></div><button type="button" data-emu-app-action="${connected ? 'wifiDisconnect' : 'wifiConnect'}" data-emu-wifi-ssid="${escapeHtml(network.ssid)}" class="${connected ? 'emu-secondary-btn' : 'emu-native-btn'}">${connected ? 'Disconnect' : 'Connect'}</button></div>`;
        }).join('')}</div>
        <div class="emu-panel-subtle">Network state also controls the emulator status bar and browser connectivity indicator.</div>
    </div>`;
}

function emuGpsScreenHtml() {
    const enabled = LUMEX_EMU_STATE.location;
    const hasFix = LUMEX_EMU_STATE.locationFix;
    const coords = hasFix ? `${LUMEX_EMU_STATE.coords.lat.toFixed(4)}, ${LUMEX_EMU_STATE.coords.lon.toFixed(4)}` : 'No device fix';
    return `<div class="flex flex-col gap-2">
        <div class="emu-panel flex items-center justify-between">
            <div><div class="emu-panel-title">Location services</div><div class="emu-panel-subtle">${hasFix ? `Device fix · browser geolocation ±${Math.round(LUMEX_EMU_STATE.locationAccuracy)} m` : enabled ? 'Waiting for permission and device fix' : 'Disabled'}</div></div>
            <button type="button" data-emu-app-action="gpsToggle" class="emu-toggle-track ${enabled ? 'is-on' : ''}" title="Toggle location" aria-pressed="${enabled}"></button>
        </div>
        <div class="emu-panel text-center">
            <div class="emu-panel-title text-cyan-300">Current position</div>
            <div class="font-mono text-slate-100 mt-1">${coords}</div>
            <div class="emu-panel-subtle mt-1">${hasFix ? `±${Math.round(LUMEX_EMU_STATE.locationAccuracy)} m accuracy` : 'Coordinates appear after a real browser location fix.'}</div>
        </div>
        <div class="emu-panel flex justify-around items-end h-16">${[8, 12, 6, 15, 10, 13].map(height => `<span class="w-2 rounded bg-cyan-500/70" style="height:${height * 3}px;opacity:${hasFix ? 1 : .25}"></span>`).join('')}</div>
        <div class="grid grid-cols-2 gap-1.5">
            <button type="button" data-emu-app-action="gpsLocate" class="emu-native-btn"><i class="fa-solid fa-crosshairs mr-1"></i>Get fix</button>
            <button type="button" data-emu-app-action="gpsShare" class="emu-secondary-btn"><i class="fa-solid fa-share-nodes mr-1"></i>Share location</button>
        </div>
    </div>`;
}

function emuSettingsScreenHtml() {
    const rows = [
        { id: 'sound', icon: LUMEX_EMU_STATE.sound ? 'fa-volume-high' : 'fa-volume-xmark', label: 'Sound', on: LUMEX_EMU_STATE.sound },
        { id: 'network', icon: 'fa-wifi', label: 'Wi-Fi', on: LUMEX_EMU_STATE.network === 'wifi' },
        { id: 'bluetooth', icon: 'fa-bluetooth-b', label: 'Bluetooth', on: LUMEX_EMU_STATE.bluetooth },
        { id: 'location', icon: 'fa-location-dot', label: 'Location', on: LUMEX_EMU_STATE.location },
        { id: 'darkMode', icon: 'fa-moon', label: 'Dark theme', on: LUMEX_EMU_STATE.darkMode }
    ];
    return `<div class="flex flex-col gap-1.5">
        <div class="emu-panel-title">Device preferences · ${escapeHtml(emuTheme().family)}</div>
        ${rows.map(row => `<button type="button" class="emu-list-row" data-emu-app-action="settingsToggle" data-emu-setting="${row.id}"><i class="fa-solid ${row.icon} w-4 text-indigo-300"></i><span class="flex-1">${row.label}</span><span class="emu-toggle-track ${row.on ? 'is-on' : ''}"></span></button>`).join('')}
        <div class="flex gap-1.5"><button type="button" class="emu-secondary-btn" data-emu-app-action="openWifiApp"><i class="fa-solid fa-wifi mr-1"></i>Wi-Fi settings</button><button type="button" class="emu-secondary-btn" data-emu-app-action="openBluetoothApp"><i class="fa-brands fa-bluetooth-b mr-1"></i>Bluetooth settings</button></div>
        <div class="emu-panel-subtle">Lumex OS · ${LUMEX_EMU_STATE.gesture} gesture · ${LUMEX_EMU_STATE.touch ? 'touch on' : 'touch off'} · theme source ${escapeHtml(emuTheme().source)}</div>
    </div>`;
}

function emuFoldPaneHtml(screen, slot) {
    const quickApps = [
        { name: 'Maps', icon: 'fa-map', app: 'map' },
        { name: 'Files', icon: 'fa-folder', app: 'files' },
        { name: 'Camera', icon: 'fa-camera', app: 'camera' },
        { name: 'GPS', icon: 'fa-satellite-dish', app: 'gps' },
        { name: 'Settings', icon: 'fa-gear', app: 'settings' },
        { name: 'Browser', icon: 'fa-globe', app: 'browser' },
        { name: 'Album', icon: 'fa-images', app: 'album' },
        { name: 'Wi-Fi', icon: 'fa-wifi', app: 'wifi' },
        { name: 'Bluetooth', icon: 'fa-bluetooth-b', app: 'bluetooth' }
    ];
    if (slot === 'left') {
        if (screen === 'map') return '<div class="emu-fold-label">Saved</div>' + LUMEX_EMU_STATE.mapFavorites.map(place => `<button type="button" class="emu-fold-item" data-emu-app-action="mapSearch" data-emu-map-query="${escapeHtml(place)}"><i class="fa-regular fa-bookmark text-indigo-300"></i>${escapeHtml(place)}</button>`).join('');
        if (screen === 'files') return '<div class="emu-fold-label">Locations</div>' + [{ name: 'Root', path: '/storage/emulated/0' }, { name: 'Downloads', path: '/storage/emulated/0/Downloads' }, { name: 'DCIM', path: '/storage/emulated/0/DCIM' }, { name: 'Lumex', path: '/storage/emulated/0/Lumex' }].map(folder => `<button type="button" class="emu-fold-item" data-emu-app-action="fileOpenFolder" data-emu-file-path="${folder.path}"><i class="fa-solid fa-folder text-amber-400"></i>${folder.name}</button>`).join('');
        if (screen === 'camera') return '<div class="emu-fold-label">Camera</div><div class="text-slate-200">Photo capture</div><div class="mt-2 text-slate-400">Live preview when permission is granted<br>Gallery saves to DCIM/Camera</div>';
        if (screen === 'gps') return '<div class="emu-fold-label">Services</div>' + ['Satellites', 'Compass', 'Altimeter', 'Geofence'].map(item => `<button type="button" class="emu-fold-item"><i class="fa-solid fa-satellite text-cyan-300"></i>${item}</button>`).join('');
        if (screen === 'settings') return '<div class="emu-fold-label">Categories</div>' + ['Network', 'Devices', 'Location', 'Display', 'System'].map(item => `<button type="button" class="emu-fold-item"><i class="fa-solid fa-sliders text-indigo-300"></i>${item}</button>`).join('');
        return '<div class="emu-fold-label">Apps</div>' + quickApps.map(item => `<button type="button" class="emu-fold-item" data-emu-app="${item.app}" data-emu-app-name="${item.name}"><i class="fa-solid ${item.icon} text-indigo-300"></i>${item.name}</button>`).join('');
    }
    if (screen === 'map') {
        const place = LUMEX_EMU_STATE.mapPlace || { name: 'Lumex HQ', ...LUMEX_EMU_STATE.coords };
        return `<div class="emu-fold-label">Place details</div><div class="mt-2 font-bold text-slate-100">${escapeHtml(place.name)}</div><div class="text-slate-400">${place.lat.toFixed(4)}, ${place.lon.toFixed(4)}</div><div class="mt-2 text-emerald-300">Offline map pin</div>`;
    }
    if (screen === 'files') return '<div class="emu-fold-label">Preview</div><div class="mt-2 rounded border border-slate-700 bg-slate-950 p-3 font-mono text-indigo-300">main.lumex</div><div class="mt-2 text-slate-400">12.4 KB · modified now</div>';
    if (screen === 'camera') return '<div class="emu-fold-label">Lens</div><div class="mt-2 text-slate-100">0.5× · 1× · 3×</div><div class="mt-2 text-slate-400">HDR on<br>Grid on<br>Timer off</div>';
    if (screen === 'gps') return '<div class="emu-fold-label">Fix</div><div class="mt-2 font-mono text-cyan-300">' + (LUMEX_EMU_STATE.locationFix ? `${LUMEX_EMU_STATE.coords.lat.toFixed(4)}, ${LUMEX_EMU_STATE.coords.lon.toFixed(4)}` : 'No device fix') + '</div><div class="mt-2 text-slate-400">' + (LUMEX_EMU_STATE.locationFix ? `Browser geolocation · ±${Math.round(LUMEX_EMU_STATE.locationAccuracy)} m` : LUMEX_EMU_STATE.location ? 'Waiting for fix' : 'Location off') + '</div>';
    if (screen === 'settings') return '<div class="emu-fold-label">Device</div><div class="mt-2 text-slate-100">' + currentEmulatorProfile().name + '</div><div class="mt-2 text-slate-400">' + currentEmulatorProfile().engine + '</div>';
    return '<div class="emu-fold-label">At a glance</div><div class="mt-2 text-lg font-bold text-slate-100">' + new Date().toLocaleTimeString([], { hour: '2-digit', minute: '2-digit' }) + '</div><div class="mt-1 text-slate-400">' + LUMEX_EMU_STATE.network.toUpperCase() + ' · ' + (LUMEX_EMU_STATE.location ? 'GPS on' : 'GPS off') + '</div><div class="mt-3">' + quickApps.slice(0, 3).map(item => `<button type="button" class="emu-fold-item" data-emu-app="${item.app}" data-emu-app-name="${item.name}"><i class="fa-solid ${item.icon} text-indigo-300"></i>${item.name}</button>`).join('') + '</div>';
}

function wrapEmulatorFoldLayout(screen, html) {
    const fold = currentEmulatorProfile().fold || 0;
    if (!fold || LUMEX_EMU_STATE.foldMode === 'cover') return `<div class="emu-fold-single">${html}</div>`;
    const mode = LUMEX_EMU_STATE.foldMode;
    const left = `<aside class="emu-fold-pane emu-fold-left">${emuFoldPaneHtml(screen, 'left')}</aside>`;
    const main = `<main class="emu-fold-pane emu-fold-main">${html}</main>`;
    if (fold === 2) return `<div class="emu-fold-layout fold-2 mode-${mode}">${left}${main}</div>`;
    if (mode === 'dual') return `<div class="emu-fold-layout fold-3 mode-dual">${left}${main}</div>`;
    return `<div class="emu-fold-layout fold-3 mode-flat">${left}${main}<aside class="emu-fold-pane emu-fold-right">${emuFoldPaneHtml(screen, 'right')}</aside></div>`;
}

function renderEmulatorScreen(screen) {
    const title = document.getElementById('emuAppTitle');
    const content = document.getElementById('emuAppContent');
    if (!content) return;
    let screenHtml = '<div id="emuLumexRoot"></div>';
    if (screen === 'home') {
        if (title) title.textContent = 'Home screen';
        screenHtml = emuHomeScreenHtml();
    } else if (screen === 'map') {
        if (title) title.textContent = 'Maps';
        screenHtml = emuMapScreenHtml();
    } else if (screen === 'files') {
        if (title) title.textContent = 'File Manager';
        screenHtml = emuFilesScreenHtml();
    } else if (screen === 'camera') {
        if (title) title.textContent = 'Camera';
        screenHtml = emuCameraScreenHtml();
    } else if (screen === 'gps') {
        if (title) title.textContent = 'GPS';
        screenHtml = emuGpsScreenHtml();
    } else if (screen === 'settings') {
        if (title) title.textContent = 'Settings';
        screenHtml = emuSettingsScreenHtml();
    } else if (screen === 'browser') {
        if (title) title.textContent = 'Browser';
        screenHtml = emuBrowserScreenHtml();
    } else if (screen === 'bluetooth') {
        if (title) title.textContent = 'Bluetooth';
        screenHtml = emuBluetoothScreenHtml();
    } else if (screen === 'wifi') {
        if (title) title.textContent = 'Wi-Fi';
        screenHtml = emuWifiScreenHtml();
    } else if (screen === 'album') {
        if (title) title.textContent = 'Album';
        screenHtml = emuAlbumScreenHtml();
    } else if (screen === 'recents') {
        if (title) title.textContent = 'Recent apps';
        screenHtml = '<div class="grid grid-cols-2 gap-2"><div class="rounded-lg border border-indigo-700 bg-indigo-950/60 p-3"><i class="fa-solid fa-bolt mr-2 text-indigo-300"></i>Lumex App</div><div class="rounded-lg border border-slate-700 bg-slate-900/60 p-3"><i class="fa-solid fa-terminal mr-2 text-emerald-300"></i>Terminal</div></div>';
    } else if (title) {
        title.textContent = 'Lumex Screen';
    }
    if (!['home', 'map', 'files', 'camera', 'gps', 'settings', 'browser', 'bluetooth', 'wifi', 'album', 'recents'].includes(screen) && LUMEX_EMU_STATE.installedApp) {
        const app = LUMEX_EMU_STATE.installedApp;
        screenHtml += `<div class="emu-installed-app"><i class="fa-solid fa-circle-check mr-1 text-emerald-300"></i>${app.name} · ${app.format} · ${app.target}${app.hotReload ? ' · hot reload' : ''}</div>`;
    }
    const nextHtml = wrapEmulatorFoldLayout(screen, screenHtml);
    if (nextHtml !== emuLastFrameHtml) {
        content.innerHTML = nextHtml;
        emuLastFrameHtml = nextHtml;
    }
    if (screen === 'camera') syncEmuCameraAppPreview();
    if (screen === 'browser') {
        document.getElementById('emuBrowserFrame')?.addEventListener('load', () => {
            const status = document.getElementById('emuBrowserStatus');
            if (status) status.textContent = `${LUMEX_EMU_STATE.browserUrl} · embedded content may be restricted by the site`;
        });
    }
    if (!['home', 'map', 'files', 'camera', 'gps', 'settings', 'browser', 'bluetooth', 'wifi', 'album', 'recents'].includes(screen)) reloadEmulatorState();
}

window.lumexEmulatorPushFrame = function (frame) {
    const content = document.getElementById('emuAppContent');
    if (!content || !frame || typeof frame !== 'object') return false;
    const regions = Array.isArray(frame.regions) ? frame.regions : [];
    let updated = 0;
    for (const region of regions) {
        const selector = String(region?.selector || '');
        if (!selector || /[<>{}]/.test(selector) || typeof region.html !== 'string') continue;
        const target = content.querySelector(selector);
        if (target) {
            target.innerHTML = region.html;
            updated++;
        }
    }
    if (updated) return true;
    if (typeof frame.html === 'string' && frame.html !== emuLastFrameHtml) {
        content.innerHTML = frame.html;
        emuLastFrameHtml = frame.html;
        return true;
    }
    return false;
};

function navigateEmulator(screen) {
    if (LUMEX_EMU_STATE.screen === screen) return;
    LUMEX_EMU_STATE.history = LUMEX_EMU_STATE.history.slice(0, LUMEX_EMU_STATE.historyIndex + 1);
    LUMEX_EMU_STATE.history.push(screen);
    LUMEX_EMU_STATE.historyIndex = LUMEX_EMU_STATE.history.length - 1;
    LUMEX_EMU_STATE.screen = screen;
    renderEmulatorScreen(screen);
}

function openEmuApp(app, name) {
    updateEmulatorControlUi();
    refreshEmulatorChrome();
    navigateEmulator(app);
    if (app === 'camera') {
        LUMEX_EMU_STATE.cameraGalleryOpen = false;
        void setEmuCameraMode(LUMEX_EMU_STATE.camera === 'off' ? 'front' : LUMEX_EMU_STATE.camera);
    }
    if (app === 'album') {
        LUMEX_EMU_STATE.albumViewerIndex = LUMEX_EMU_STATE.cameraPhotos.length ? LUMEX_EMU_STATE.cameraPhotos.length - 1 : -1;
        renderEmulatorScreen('album');
    }
    showEmulatorStatus(name || 'App', `${name || 'App'} opened.`);
}

function searchEmuMap(query) {
    const places = [
        { name: 'Lumex HQ', lat: 23.8103, lon: 90.4125 },
        { name: 'Dhaka', lat: 23.8103, lon: 90.4125 },
        { name: 'London', lat: 51.5072, lon: -0.1276 },
        { name: 'New York', lat: 40.7128, lon: -74.0060 },
        { name: 'Paris', lat: 48.8566, lon: 2.3522 },
        { name: 'Tokyo', lat: 35.6762, lon: 139.6503 },
        { name: 'Singapore', lat: 1.3521, lon: 103.8198 },
        { name: 'Sydney', lat: -33.8688, lon: 151.2093 }
    ];
    const trimmed = query.trim();
    const coordinateMatch = trimmed.match(/^(-?\d+(?:\.\d+)?)\s*,\s*(-?\d+(?:\.\d+)?)$/);
    if (coordinateMatch) {
        const lat = Number(coordinateMatch[1]);
        const lon = Number(coordinateMatch[2]);
        if (Math.abs(lat) <= 90 && Math.abs(lon) <= 180) return { name: 'Pinned coordinates', lat, lon };
        return null;
    }
    const normalized = trimmed.toLowerCase();
    if (['current location', 'my location'].includes(normalized) && LUMEX_EMU_STATE.locationFix) {
        return { name: 'Current location', ...LUMEX_EMU_STATE.coords };
    }
    return places.find(place => place.name.toLowerCase() === normalized)
        || places.find(place => place.name.toLowerCase().includes(normalized));
}

function normalizeEmuBrowserUrl(value) {
    const trimmed = value.trim();
    if (!trimmed) return null;
    let candidate = trimmed;
    if (!/^[a-z][a-z\d+.-]*:/i.test(candidate)) {
        candidate = /\s/.test(candidate)
            ? `https://duckduckgo.com/?q=${encodeURIComponent(candidate)}`
            : `https://${candidate}`;
    }
    try {
        const url = new URL(candidate);
        if (!['http:', 'https:'].includes(url.protocol) || url.username || url.password) return null;
        return url.href;
    } catch {
        return null;
    }
}

async function scanEmuBluetooth() {
    if (!LUMEX_EMU_STATE.bluetooth) {
        LUMEX_EMU_STATE.bluetooth = true;
        updateEmulatorControlUi();
        refreshEmulatorChrome();
    }
    if (!navigator.bluetooth?.requestDevice) {
        const demos = [
            { id: 'demo-headphones', name: 'Lumex Wireless Headphones', connected: false, simulated: true },
            { id: 'demo-watch', name: 'Lumex Watch', connected: false, simulated: true }
        ];
        const existing = new Set(LUMEX_EMU_STATE.bluetoothDevices.map(device => device.id));
        LUMEX_EMU_STATE.bluetoothDevices.push(...demos.filter(device => !existing.has(device.id)));
        renderEmulatorScreen('bluetooth');
        showEmulatorStatus('Bluetooth', 'Web Bluetooth is unavailable; showing demo devices only.', 'error');
        return;
    }
    showEmulatorStatus('Bluetooth', 'Choose a nearby device in the browser permission prompt…');
    try {
        const selected = await navigator.bluetooth.requestDevice({ acceptAllDevices: true });
        let device = LUMEX_EMU_STATE.bluetoothDevices.find(item => item.id === selected.id);
        if (!device) {
            device = { id: selected.id, name: selected.name || 'Unnamed Bluetooth device', connected: Boolean(selected.gatt?.connected), simulated: false, device: selected };
            LUMEX_EMU_STATE.bluetoothDevices.push(device);
            selected.addEventListener('gattserverdisconnected', () => {
                device.connected = false;
                if (LUMEX_EMU_STATE.screen === 'bluetooth') renderEmulatorScreen('bluetooth');
            });
        }
        renderEmulatorScreen('bluetooth');
        showEmulatorStatus('Bluetooth', `${device.name} was added. Connect it from the device list.`, 'success');
    } catch (error) {
        if (error.name === 'NotFoundError') {
            showEmulatorStatus('Bluetooth', 'Device selection was cancelled; no devices were added.');
            return;
        }
        logToConsole(`[Emulator Bluetooth] ${error.message}`);
        showEmulatorStatus('Bluetooth', `Could not discover a device: ${error.message}`, 'error');
    }
}

async function connectEmuBluetoothDevice(id) {
    const device = LUMEX_EMU_STATE.bluetoothDevices.find(item => item.id === id);
    if (!device) return showEmulatorStatus('Bluetooth', 'That device is no longer available.', 'error');
    if (!LUMEX_EMU_STATE.bluetooth) return showEmulatorStatus('Bluetooth', 'Enable Bluetooth emulation before connecting.', 'error');
    if (device.simulated) {
        device.connected = true;
        renderEmulatorScreen('bluetooth');
        showEmulatorStatus('Bluetooth', `Demo device ${device.name} connected.`);
        return;
    }
    if (!device.device?.gatt) return showEmulatorStatus('Bluetooth', `${device.name} does not expose a connectable GATT service.`, 'error');
    try {
        await device.device.gatt.connect();
        device.connected = Boolean(device.device.gatt.connected);
        renderEmulatorScreen('bluetooth');
        showEmulatorStatus('Bluetooth', device.connected ? `${device.name} connected.` : `${device.name} did not connect.`, device.connected ? 'success' : 'error');
    } catch (error) {
        logToConsole(`[Emulator Bluetooth] ${error.message}`);
        showEmulatorStatus('Bluetooth', `Could not connect to ${device.name}: ${error.message}`, 'error');
    }
}

function disconnectEmuBluetoothDevice(id) {
    const device = LUMEX_EMU_STATE.bluetoothDevices.find(item => item.id === id);
    if (!device) return showEmulatorStatus('Bluetooth', 'That device is no longer available.', 'error');
    if (!device.simulated) device.device?.gatt?.disconnect();
    device.connected = false;
    renderEmulatorScreen('bluetooth');
    showEmulatorStatus('Bluetooth', `${device.name} disconnected.`);
}

function toggleEmuBluetooth() {
    LUMEX_EMU_STATE.bluetooth = !LUMEX_EMU_STATE.bluetooth;
    if (!LUMEX_EMU_STATE.bluetooth) {
        LUMEX_EMU_STATE.bluetoothDevices.forEach(device => {
            if (!device.simulated) device.device?.gatt?.disconnect();
            device.connected = false;
        });
    }
    updateEmulatorControlUi();
    refreshEmulatorChrome();
    if (LUMEX_EMU_STATE.screen === 'bluetooth') renderEmulatorScreen('bluetooth');
    showEmulatorStatus('Bluetooth', `Emulator Bluetooth ${LUMEX_EMU_STATE.bluetooth ? 'enabled' : 'disabled'}.`);
}

function captureEmuCameraPhoto(kind = 'photo') {
    const canvas = document.createElement('canvas');
    canvas.width = kind === 'panorama' ? 960 : 640;
    canvas.height = kind === 'panorama' ? 360 : 480;
    const context = canvas.getContext('2d');
    if (!context) return showEmulatorStatus('Camera', 'Unable to create an image capture.', 'error');
    const video = document.getElementById('emuCameraAppVideo');
    const fallback = document.getElementById('emuCameraAppFallback');
    const live = Boolean(video && video.readyState >= 2 && video.videoWidth);
    if (live && kind !== 'panorama') {
        context.drawImage(video, 0, 0, canvas.width, canvas.height);
    } else if (fallback?.width && fallback?.height && kind !== 'panorama') {
        context.drawImage(fallback, 0, 0, canvas.width, canvas.height);
    } else {
        const gradient = context.createLinearGradient(0, 0, canvas.width, canvas.height);
        gradient.addColorStop(0, '#0f172a');
        gradient.addColorStop(0.5, kind === 'panorama' ? '#4338ca' : '#1e3a8a');
        gradient.addColorStop(1, kind === 'video' ? '#064e3b' : '#0ea5e9');
        context.fillStyle = gradient;
        context.fillRect(0, 0, canvas.width, canvas.height);
        context.fillStyle = '#e2e8f0';
        context.font = `bold ${kind === 'panorama' ? 28 : 22}px sans-serif`;
        context.textAlign = 'center';
        context.fillText(`Lumex ${kind === 'panorama' ? 'panorama' : kind === 'video' ? 'video frame' : 'camera'}`, canvas.width / 2, canvas.height / 2);
    }
    const now = new Date();
    const stamp = now.toISOString().replace(/[-:]/g, '').replace(/\.\d{3}Z$/, 'Z');
    const prefix = kind === 'video' ? 'VID' : kind === 'panorama' ? 'PAN' : 'IMG';
    const extension = kind === 'video' ? 'mp4' : 'jpg';
    const photo = {
        name: `${prefix}_${stamp}_${LUMEX_EMU_STATE.cameraCaptures + 1}.${extension}`,
        createdAt: now.toLocaleString(),
        dataUrl: canvas.toDataURL(kind === 'video' ? 'image/png' : 'image/jpeg', 0.88),
        simulated: !live || kind === 'panorama',
        kind
    };
    LUMEX_EMU_STATE.cameraPhotos.push(photo);
    if (LUMEX_EMU_STATE.cameraPhotos.length > 24) LUMEX_EMU_STATE.cameraPhotos.shift();
    LUMEX_EMU_STATE.cameraCaptures += 1;
    const flash = document.getElementById('emuCameraFlash');
    if (flash && kind === 'photo') {
        flash.classList.remove('active');
        void flash.offsetWidth;
        flash.classList.add('active');
    }
    if (LUMEX_EMU_STATE.screen === 'camera' && LUMEX_EMU_STATE.cameraGalleryOpen) renderEmulatorScreen('camera');
    showEmulatorStatus('Camera', `${live ? kind.toUpperCase() : `Simulated ${kind}`} saved as ${photo.name}.`, 'success');
}

function runEmuAppAction(action, element) {
    if (!action) return;
    const path = element?.getAttribute('data-emu-file-path') || '';
    const root = '/storage/emulated/0';
    const rerender = () => renderEmulatorScreen(LUMEX_EMU_STATE.screen);
    function syncBrowserTab(url) {
        LUMEX_EMU_STATE.browserTabs[LUMEX_EMU_STATE.browserActiveTab] = url;
        LUMEX_EMU_STATE.browserUrl = url;
        LUMEX_EMU_STATE.browserHistory = [url];
        LUMEX_EMU_STATE.browserHistoryIndex = 0;
    }
    function distanceKm(a, b) {
        const rad = value => value * Math.PI / 180;
        const dLat = rad(b.lat - a.lat);
        const dLon = rad(b.lon - a.lon);
        const lat1 = rad(a.lat);
        const lat2 = rad(b.lat);
        const h = Math.sin(dLat / 2) ** 2 + Math.cos(lat1) * Math.cos(lat2) * Math.sin(dLon / 2) ** 2;
        return 6371 * 2 * Math.atan2(Math.sqrt(h), Math.sqrt(1 - h));
    }
    function uniqueName(names, base, extension = '') {
        let name = `${base}${extension}`;
        let index = 2;
        while (names.includes(name)) {
            name = `${base} (${index++})${extension}`;
        }
        return name;
    }
    function shareText(title, text) {
        if (navigator.clipboard?.writeText) {
            void navigator.clipboard.writeText(text)
                .then(() => showEmulatorStatus(title, 'Copied to the clipboard.'))
                .catch(() => showEmulatorStatus(title, text));
            return;
        }
        showEmulatorStatus(title, text);
    }
    if (action === 'mapZoomIn' || action === 'mapZoomOut') {
        LUMEX_EMU_STATE.mapZoom = Math.max(1, Math.min(20, LUMEX_EMU_STATE.mapZoom + (action === 'mapZoomIn' ? 1 : -1)));
        renderEmulatorScreen('map');
        showEmulatorStatus('Maps', `Map zoom ${LUMEX_EMU_STATE.mapZoom}.`);
        return;
    }
    if (action === 'mapLocate') {
        if (!LUMEX_EMU_STATE.location) {
            toggleEmuLocation();
            renderEmulatorScreen('map');
            return;
        }
        if (!LUMEX_EMU_STATE.locationFix) return showEmulatorStatus('Maps', 'Waiting for a device location fix…');
        LUMEX_EMU_STATE.mapPlace = { name: 'Current location', ...LUMEX_EMU_STATE.coords };
        LUMEX_EMU_STATE.mapSearchQuery = 'Current location';
        renderEmulatorScreen('map');
        showEmulatorStatus('Maps', `Location ${LUMEX_EMU_STATE.coords.lat.toFixed(4)}, ${LUMEX_EMU_STATE.coords.lon.toFixed(4)}.`);
        return;
    }
    if (action === 'mapSearch') {
        const query = (element?.getAttribute('data-emu-map-query') || element?.value || document.getElementById('emuMapSearch')?.value || '').trim();
        if (!query) return showEmulatorStatus('Maps', 'Enter a place name or latitude, longitude.', 'error');
        const place = searchEmuMap(query);
        LUMEX_EMU_STATE.mapSearchQuery = query;
        if (!place) {
            renderEmulatorScreen('map');
            return showEmulatorStatus('Maps', `No saved place or valid coordinates matched "${query}".`, 'error');
        }
        LUMEX_EMU_STATE.mapPlace = place;
        renderEmulatorScreen('map');
        showEmulatorStatus('Maps', `${place.name}: ${place.lat.toFixed(4)}, ${place.lon.toFixed(4)}.`);
        return;
    }
    if (action === 'mapLayer') {
        const layers = ['standard', 'satellite', 'transit'];
        LUMEX_EMU_STATE.mapLayer = layers[(layers.indexOf(LUMEX_EMU_STATE.mapLayer) + 1) % layers.length];
        renderEmulatorScreen('map');
        showEmulatorStatus('Maps', `${LUMEX_EMU_STATE.mapLayer} layer active.`);
        return;
    }
    if (action === 'mapSaveFavorite') {
        const name = LUMEX_EMU_STATE.mapPlace.name;
        if (LUMEX_EMU_STATE.mapFavorites.includes(name)) return showEmulatorStatus('Maps', `${name} is already saved.`);
        LUMEX_EMU_STATE.mapFavorites.push(name);
        renderEmulatorScreen('map');
        showEmulatorStatus('Maps', `${name} saved to favorites.`, 'success');
        return;
    }
    if (action === 'mapDirections') {
        const input = element?.value || document.getElementById('emuMapDestination')?.value || '';
        const destination = searchEmuMap(input.trim());
        if (!destination) return showEmulatorStatus('Maps', 'Enter a known destination or latitude, longitude.', 'error');
        const from = LUMEX_EMU_STATE.mapPlace;
        const km = distanceKm(from, destination);
        LUMEX_EMU_STATE.mapRoute = {
            from: from.name,
            to: destination.name,
            distance: km.toFixed(1),
            duration: String(Math.max(1, Math.round(km * 1.4)))
        };
        LUMEX_EMU_STATE.mapPlace = destination;
        renderEmulatorScreen('map');
        showEmulatorStatus('Maps', `Route ${from.name} → ${destination.name} · ${km.toFixed(1)} km.`, 'success');
        return;
    }
    if (action === 'fileHome' || action === 'fileUp') {
        if (action === 'fileHome') LUMEX_EMU_STATE.filesPath = root;
        else if (LUMEX_EMU_STATE.filesPath !== root && LUMEX_EMU_STATE.filesPath.startsWith(`${root}/`)) {
            LUMEX_EMU_STATE.filesPath = LUMEX_EMU_STATE.filesPath.slice(0, LUMEX_EMU_STATE.filesPath.lastIndexOf('/')) || root;
        }
        LUMEX_EMU_STATE.filesQuery = '';
        LUMEX_EMU_STATE.selectedFilePath = '';
        renderEmulatorScreen('files');
        showEmulatorStatus('Files', `Opened ${LUMEX_EMU_STATE.filesPath}.`);
        return;
    }
    if (action === 'fileOpenFolder') {
        const folder = emulatorFileByPath(path);
        if (path !== root && (!path.startsWith(`${root}/`) || folder?.type !== 'folder')) {
            return showEmulatorStatus('Files', 'That folder is not available in emulator storage.', 'error');
        }
        LUMEX_EMU_STATE.filesPath = path;
        LUMEX_EMU_STATE.filesQuery = '';
        LUMEX_EMU_STATE.selectedFilePath = '';
        renderEmulatorScreen('files');
        showEmulatorStatus('Files', `Opened ${LUMEX_EMU_STATE.filesPath}.`);
        return;
    }
    if (action === 'fileOpen') {
        const file = emulatorFileByPath(path);
        if (!path.startsWith(`${root}/`) || file?.type !== 'file') {
            return showEmulatorStatus('Files', 'That file is not available in emulator storage.', 'error');
        }
        LUMEX_EMU_STATE.selectedFilePath = path;
        renderEmulatorScreen('files');
        showEmulatorStatus('Files', `Opened ${file.name}.`);
        return;
    }
    if (action === 'fileClosePreview') {
        LUMEX_EMU_STATE.selectedFilePath = '';
        renderEmulatorScreen('files');
        return;
    }
    if (action === 'fileSearch') {
        LUMEX_EMU_STATE.filesQuery = (element?.value || document.getElementById('emuFilesSearch')?.value || '').trim();
        renderEmulatorScreen('files');
        return;
    }
    if (action === 'fileSort') {
        const sorts = ['name', 'size', 'modified'];
        LUMEX_EMU_STATE.filesSort = sorts[(sorts.indexOf(LUMEX_EMU_STATE.filesSort) + 1) % sorts.length];
        renderEmulatorScreen('files');
        showEmulatorStatus('Files', `Sorted by ${LUMEX_EMU_STATE.filesSort}.`);
        return;
    }
    if (action === 'fileViewToggle') {
        LUMEX_EMU_STATE.filesView = LUMEX_EMU_STATE.filesView === 'list' ? 'grid' : 'list';
        renderEmulatorScreen('files');
        showEmulatorStatus('Files', `${LUMEX_EMU_STATE.filesView} view.`);
        return;
    }
    if (action === 'fileNewFolder') {
        const entries = emulatorFileEntries(LUMEX_EMU_STATE.filesPath);
        const name = uniqueName(entries.map(entry => entry.name), 'New Folder');
        LUMEX_EMU_STATE.virtualFolders[LUMEX_EMU_STATE.filesPath] ||= [];
        LUMEX_EMU_STATE.virtualFolders[LUMEX_EMU_STATE.filesPath].push(name);
        renderEmulatorScreen('files');
        showEmulatorStatus('Files', `Created ${name}.`, 'success');
        return;
    }
    if (action === 'fileCopy') {
        const file = emulatorFileByPath(LUMEX_EMU_STATE.selectedFilePath);
        if (!file) return showEmulatorStatus('Files', 'Select a file to copy.', 'error');
        LUMEX_EMU_STATE.fileClipboard = { ...file, from: LUMEX_EMU_STATE.selectedFilePath };
        renderEmulatorScreen('files');
        showEmulatorStatus('Files', `${file.name} copied.`);
        return;
    }
    if (action === 'filePaste') {
        const clipboard = LUMEX_EMU_STATE.fileClipboard;
        if (!clipboard) return showEmulatorStatus('Files', 'Nothing to paste.', 'error');
        const entries = emulatorFileEntries(LUMEX_EMU_STATE.filesPath);
        const names = entries.map(entry => entry.name);
        if (clipboard.type === 'folder') {
            const name = uniqueName(names, clipboard.name);
            LUMEX_EMU_STATE.virtualFolders[LUMEX_EMU_STATE.filesPath] ||= [];
            LUMEX_EMU_STATE.virtualFolders[LUMEX_EMU_STATE.filesPath].push(name);
        } else {
            const extension = clipboard.name.includes('.') ? `.${clipboard.name.split('.').pop()}` : '';
            const base = extension ? clipboard.name.slice(0, -extension.length) : clipboard.name;
            const name = uniqueName(names, `${base} copy`, extension);
            LUMEX_EMU_STATE.virtualFiles[LUMEX_EMU_STATE.filesPath] ||= [];
            LUMEX_EMU_STATE.virtualFiles[LUMEX_EMU_STATE.filesPath].push({ ...clipboard, name, from: undefined });
        }
        renderEmulatorScreen('files');
        showEmulatorStatus('Files', `Pasted into ${LUMEX_EMU_STATE.filesPath}.`, 'success');
        return;
    }
    if (action === 'fileDelete') {
        const selected = LUMEX_EMU_STATE.selectedFilePath;
        const file = emulatorFileByPath(selected);
        if (!file) return showEmulatorStatus('Files', 'Select a file to delete.', 'error');
        const parent = selected.slice(0, selected.lastIndexOf('/'));
        const name = selected.slice(selected.lastIndexOf('/') + 1);
        const virtualFolders = LUMEX_EMU_STATE.virtualFolders[parent] || [];
        const virtualFiles = LUMEX_EMU_STATE.virtualFiles[parent] || [];
        const virtualFolderIndex = virtualFolders.indexOf(name);
        const virtualFileIndex = virtualFiles.findIndex(item => item.name === name);
        if (virtualFolderIndex >= 0) virtualFolders.splice(virtualFolderIndex, 1);
        else if (virtualFileIndex >= 0) virtualFiles.splice(virtualFileIndex, 1);
        else LUMEX_EMU_STATE.deletedFilePaths.push(selected);
        LUMEX_EMU_STATE.cameraPhotos = LUMEX_EMU_STATE.cameraPhotos.filter(photo => photo.name !== name);
        LUMEX_EMU_STATE.selectedFilePath = '';
        renderEmulatorScreen('files');
        showEmulatorStatus('Files', `${name} deleted.`, 'success');
        return;
    }
    if (action === 'fileProperties') {
        const file = emulatorFileByPath(LUMEX_EMU_STATE.selectedFilePath);
        if (!file) return showEmulatorStatus('Files', 'Select a file to inspect.', 'error');
        showEmulatorStatus('Files', `${file.name} · ${file.type} · ${LUMEX_EMU_STATE.selectedFilePath}`);
        return;
    }
    if (action === 'fileShare') {
        const file = emulatorFileByPath(LUMEX_EMU_STATE.selectedFilePath);
        if (!file) return showEmulatorStatus('Files', 'Select a file to share.', 'error');
        shareText('Files', `${file.name}\n${LUMEX_EMU_STATE.selectedFilePath}`);
        return;
    }
    if (action === 'cameraFlip') {
        const mode = LUMEX_EMU_STATE.camera === 'front' ? 'back' : 'front';
        void setEmuCameraMode(mode);
        return;
    }
    if (action === 'cameraMode') {
        if (LUMEX_EMU_STATE.cameraMode === 'video' && LUMEX_EMU_STATE.cameraRecording) {
            clearTimeout(emuCameraRecordTimer);
            LUMEX_EMU_STATE.cameraRecording = false;
        }
        LUMEX_EMU_STATE.cameraMode = element?.getAttribute('data-emu-camera-mode') || 'photo';
        renderEmulatorScreen('camera');
        showEmulatorStatus('Camera', `${LUMEX_EMU_STATE.cameraMode} mode selected.`);
        return;
    }
    if (action === 'cameraFlash') {
        LUMEX_EMU_STATE.cameraFlash = !LUMEX_EMU_STATE.cameraFlash;
        renderEmulatorScreen('camera');
        showEmulatorStatus('Camera', `Flash ${LUMEX_EMU_STATE.cameraFlash ? 'on' : 'off'}.`);
        return;
    }
    if (action === 'cameraTimer') {
        const timers = [0, 3, 10];
        LUMEX_EMU_STATE.cameraTimer = timers[(timers.indexOf(LUMEX_EMU_STATE.cameraTimer) + 1) % timers.length];
        renderEmulatorScreen('camera');
        showEmulatorStatus('Camera', `Timer ${LUMEX_EMU_STATE.cameraTimer}s.`);
        return;
    }
    if (action === 'cameraGrid') {
        LUMEX_EMU_STATE.cameraGrid = !LUMEX_EMU_STATE.cameraGrid;
        renderEmulatorScreen('camera');
        showEmulatorStatus('Camera', `Grid ${LUMEX_EMU_STATE.cameraGrid ? 'shown' : 'hidden'}.`);
        return;
    }
    if (action === 'cameraZoomIn' || action === 'cameraZoomOut') {
        LUMEX_EMU_STATE.cameraZoom = Math.max(0.5, Math.min(3, LUMEX_EMU_STATE.cameraZoom + (action === 'cameraZoomIn' ? 0.5 : -0.5)));
        renderEmulatorScreen('camera');
        showEmulatorStatus('Camera', `Zoom ${LUMEX_EMU_STATE.cameraZoom.toFixed(1)}×.`);
        return;
    }
    if (action === 'cameraShutter') {
        if (LUMEX_EMU_STATE.cameraMode === 'video') {
            if (LUMEX_EMU_STATE.cameraRecording) {
                clearTimeout(emuCameraRecordTimer);
                LUMEX_EMU_STATE.cameraRecording = false;
                captureEmuCameraPhoto('video');
                showEmulatorStatus('Camera', 'Video recording stopped and saved.', 'success');
            } else {
                LUMEX_EMU_STATE.cameraRecording = true;
                renderEmulatorScreen('camera');
                showEmulatorStatus('Camera', 'Recording video… tap stop to save.');
                emuCameraRecordTimer = setTimeout(() => {
                    LUMEX_EMU_STATE.cameraRecording = false;
                    captureEmuCameraPhoto('video');
                    if (LUMEX_EMU_STATE.screen === 'camera') renderEmulatorScreen('camera');
                }, 8000);
            }
            return;
        }
        if (LUMEX_EMU_STATE.cameraMode === 'panorama') {
            captureEmuCameraPhoto('panorama');
            return;
        }
        if (LUMEX_EMU_STATE.cameraTimer > 0) {
            clearTimeout(emuCaptureTimer);
            showEmulatorStatus('Camera', `Capturing in ${LUMEX_EMU_STATE.cameraTimer}s…`);
            emuCaptureTimer = setTimeout(() => captureEmuCameraPhoto('photo'), LUMEX_EMU_STATE.cameraTimer * 1000);
            return;
        }
        captureEmuCameraPhoto('photo');
        return;
    }
    if (action === 'cameraGallery') {
        LUMEX_EMU_STATE.cameraGalleryOpen = true;
        renderEmulatorScreen('camera');
        showEmulatorStatus('Camera', `${LUMEX_EMU_STATE.cameraPhotos.length} photo(s) in gallery.`);
        return;
    }
    if (action === 'cameraCloseGallery') {
        LUMEX_EMU_STATE.cameraGalleryOpen = false;
        renderEmulatorScreen('camera');
        return;
    }
    if (action === 'albumOpen') {
        const match = LUMEX_EMU_STATE.cameraPhotos.findIndex(photo => path.endsWith(photo.name));
        LUMEX_EMU_STATE.albumViewerIndex = match >= 0 ? match : Math.max(0, LUMEX_EMU_STATE.cameraPhotos.length - 1);
        openEmuApp('album', 'Album');
        return;
    }
    if (action === 'albumOpenIndex') {
        LUMEX_EMU_STATE.albumViewerIndex = Math.max(0, Number(element?.getAttribute('data-emu-album-index') || 0));
        openEmuApp('album', 'Album');
        return;
    }
    if (action === 'albumClose') {
        LUMEX_EMU_STATE.albumViewerIndex = -1;
        renderEmulatorScreen('album');
        return;
    }
    if (action === 'albumPrev' || action === 'albumNext') {
        const photos = LUMEX_EMU_STATE.cameraPhotos;
        if (!photos.length) return showEmulatorStatus('Album', 'No photos to browse.', 'error');
        const step = action === 'albumNext' ? 1 : -1;
        const current = LUMEX_EMU_STATE.albumViewerIndex < 0 ? (step > 0 ? -1 : 0) : LUMEX_EMU_STATE.albumViewerIndex;
        LUMEX_EMU_STATE.albumViewerIndex = (current + step + photos.length) % photos.length;
        const photo = photos[LUMEX_EMU_STATE.albumViewerIndex];
        if (LUMEX_EMU_STATE.screen === 'files' && LUMEX_EMU_STATE.selectedFilePath.includes('/DCIM/Camera/')) {
            const parent = LUMEX_EMU_STATE.selectedFilePath.slice(0, LUMEX_EMU_STATE.selectedFilePath.lastIndexOf('/'));
            LUMEX_EMU_STATE.selectedFilePath = `${parent}/${photo.name}`;
        } else {
            openEmuApp('album', 'Album');
            return;
        }
        rerender();
        showEmulatorStatus('Album', `${photo.name} · ${LUMEX_EMU_STATE.albumViewerIndex + 1}/${photos.length}.`);
        return;
    }
    if (action === 'albumDetails') {
        const photo = LUMEX_EMU_STATE.cameraPhotos[LUMEX_EMU_STATE.albumViewerIndex];
        if (!photo) return showEmulatorStatus('Album', 'No photo selected.', 'error');
        showEmulatorStatus('Album', `${photo.name} · ${photo.createdAt} · ${photo.simulated ? 'simulated' : 'live'} capture`);
        return;
    }
    if (action === 'albumShare') {
        const photo = LUMEX_EMU_STATE.cameraPhotos[LUMEX_EMU_STATE.albumViewerIndex];
        if (!photo) return showEmulatorStatus('Album', 'No photo selected.', 'error');
        shareText('Album', `${photo.name}\n${photo.createdAt}`);
        return;
    }
    if (action === 'albumDelete') {
        const photos = LUMEX_EMU_STATE.cameraPhotos;
        const photo = photos[LUMEX_EMU_STATE.albumViewerIndex];
        if (!photo) return showEmulatorStatus('Album', 'No photo selected.', 'error');
        photos.splice(LUMEX_EMU_STATE.albumViewerIndex, 1);
        LUMEX_EMU_STATE.albumViewerIndex = photos.length ? Math.min(LUMEX_EMU_STATE.albumViewerIndex, photos.length - 1) : -1;
        if (LUMEX_EMU_STATE.selectedFilePath.endsWith(photo.name)) LUMEX_EMU_STATE.selectedFilePath = '';
        rerender();
        showEmulatorStatus('Album', `${photo.name} deleted.`, 'success');
        return;
    }
    if (action === 'gpsToggle') {
        toggleEmuLocation();
        renderEmulatorScreen('gps');
        return;
    }
    if (action === 'gpsLocate') {
        if (!LUMEX_EMU_STATE.location) {
            toggleEmuLocation();
            renderEmulatorScreen('gps');
            return;
        }
        if (!LUMEX_EMU_STATE.locationFix) return showEmulatorStatus('GPS', 'Waiting for a device location fix…');
        showEmulatorStatus('GPS', `Fix ${LUMEX_EMU_STATE.coords.lat.toFixed(4)}, ${LUMEX_EMU_STATE.coords.lon.toFixed(4)}.`);
        return;
    }
    if (action === 'gpsShare') {
        if (!LUMEX_EMU_STATE.locationFix) return showEmulatorStatus('GPS', 'Acquire a location fix before sharing.', 'error');
        shareText('GPS', `${LUMEX_EMU_STATE.coords.lat.toFixed(6)}, ${LUMEX_EMU_STATE.coords.lon.toFixed(6)}`);
        return;
    }
    if (action === 'browserNavigate') {
        const input = element?.value || document.getElementById('emuBrowserAddress')?.value || '';
        const url = normalizeEmuBrowserUrl(input);
        if (!url) return showEmulatorStatus('Browser', 'Enter a valid HTTP or HTTPS address. Other protocols are blocked.', 'error');
        syncBrowserTab(url);
        renderEmulatorScreen('browser');
        showEmulatorStatus('Browser', `Loading ${url}.`);
        return;
    }
    if (action === 'browserBack' || action === 'browserForward') {
        const direction = action === 'browserBack' ? -1 : 1;
        const nextIndex = LUMEX_EMU_STATE.browserHistoryIndex + direction;
        if (nextIndex < 0 || nextIndex >= LUMEX_EMU_STATE.browserHistory.length) return;
        LUMEX_EMU_STATE.browserHistoryIndex = nextIndex;
        LUMEX_EMU_STATE.browserUrl = LUMEX_EMU_STATE.browserHistory[nextIndex];
        LUMEX_EMU_STATE.browserTabs[LUMEX_EMU_STATE.browserActiveTab] = LUMEX_EMU_STATE.browserUrl;
        renderEmulatorScreen('browser');
        showEmulatorStatus('Browser', `Loading ${LUMEX_EMU_STATE.browserUrl}.`);
        return;
    }
    if (action === 'browserReload') {
        const frame = document.getElementById('emuBrowserFrame');
        if (frame) frame.src = LUMEX_EMU_STATE.browserUrl;
        showEmulatorStatus('Browser', `Reloading ${LUMEX_EMU_STATE.browserUrl}.`);
        return;
    }
    if (action === 'browserHome') {
        syncBrowserTab('https://example.com');
        renderEmulatorScreen('browser');
        showEmulatorStatus('Browser', 'Returned to the browser home page.');
        return;
    }
    if (action === 'browserBookmark') {
        const url = LUMEX_EMU_STATE.browserUrl;
        if (LUMEX_EMU_STATE.browserBookmarks.includes(url)) return showEmulatorStatus('Browser', 'Page is already bookmarked.');
        LUMEX_EMU_STATE.browserBookmarks.push(url);
        renderEmulatorScreen('browser');
        showEmulatorStatus('Browser', `Bookmarked ${url}.`, 'success');
        return;
    }
    if (action === 'browserBookmarkOpen') {
        const url = element?.getAttribute('data-emu-browser-url');
        if (!url) return;
        syncBrowserTab(url);
        renderEmulatorScreen('browser');
        showEmulatorStatus('Browser', `Loading ${url}.`);
        return;
    }
    if (action === 'browserTabNew') {
        LUMEX_EMU_STATE.browserTabs.push('https://example.com');
        LUMEX_EMU_STATE.browserActiveTab = LUMEX_EMU_STATE.browserTabs.length - 1;
        syncBrowserTab('https://example.com');
        renderEmulatorScreen('browser');
        showEmulatorStatus('Browser', `Opened tab ${LUMEX_EMU_STATE.browserActiveTab + 1}.`);
        return;
    }
    if (action === 'browserTabSelect') {
        const index = Number(element?.getAttribute('data-emu-browser-tab'));
        if (!Number.isInteger(index) || index < 0 || index >= LUMEX_EMU_STATE.browserTabs.length) return;
        LUMEX_EMU_STATE.browserActiveTab = index;
        syncBrowserTab(LUMEX_EMU_STATE.browserTabs[index]);
        renderEmulatorScreen('browser');
        showEmulatorStatus('Browser', `Switched to tab ${index + 1}.`);
        return;
    }
    if (action === 'browserTabClose') {
        if (LUMEX_EMU_STATE.browserTabs.length === 1) return showEmulatorStatus('Browser', 'The last tab cannot be closed.');
        LUMEX_EMU_STATE.browserTabs.splice(LUMEX_EMU_STATE.browserActiveTab, 1);
        LUMEX_EMU_STATE.browserActiveTab = Math.max(0, LUMEX_EMU_STATE.browserActiveTab - 1);
        syncBrowserTab(LUMEX_EMU_STATE.browserTabs[LUMEX_EMU_STATE.browserActiveTab]);
        renderEmulatorScreen('browser');
        showEmulatorStatus('Browser', 'Tab closed.');
        return;
    }
    if (action === 'wifiToggle') {
        LUMEX_EMU_STATE.wifiEnabled = !LUMEX_EMU_STATE.wifiEnabled;
        LUMEX_EMU_STATE.network = LUMEX_EMU_STATE.wifiEnabled ? 'wifi' : 'offline';
        updateEmulatorControlUi();
        refreshEmulatorChrome();
        renderEmulatorScreen('wifi');
        showEmulatorStatus('Wi-Fi', `Wi-Fi ${LUMEX_EMU_STATE.wifiEnabled ? 'enabled' : 'disabled'}.`, 'success');
        return;
    }
    if (action === 'wifiScan') {
        LUMEX_EMU_STATE.wifiNetworks.forEach(network => {
            network.signal = Math.max(18, Math.min(98, network.signal + Math.round((Math.random() - 0.5) * 18)));
        });
        LUMEX_EMU_STATE.wifiNetworks.sort((a, b) => b.signal - a.signal);
        renderEmulatorScreen('wifi');
        showEmulatorStatus('Wi-Fi', `${LUMEX_EMU_STATE.wifiNetworks.length} networks found.`, 'success');
        return;
    }
    if (action === 'wifiConnect') {
        const ssid = element?.getAttribute('data-emu-wifi-ssid');
        const network = LUMEX_EMU_STATE.wifiNetworks.find(item => item.ssid === ssid);
        if (!network) return showEmulatorStatus('Wi-Fi', 'That network is no longer available.', 'error');
        LUMEX_EMU_STATE.wifiNetworks.forEach(item => { item.connected = item === network; });
        LUMEX_EMU_STATE.wifiSsid = ssid;
        LUMEX_EMU_STATE.wifiEnabled = true;
        LUMEX_EMU_STATE.network = 'wifi';
        updateEmulatorControlUi();
        refreshEmulatorChrome();
        renderEmulatorScreen('wifi');
        showEmulatorStatus('Wi-Fi', `Connected to ${ssid}.`, 'success');
        return;
    }
    if (action === 'wifiDisconnect') {
        LUMEX_EMU_STATE.wifiNetworks.forEach(item => { item.connected = false; });
        LUMEX_EMU_STATE.wifiSsid = '';
        LUMEX_EMU_STATE.network = 'offline';
        updateEmulatorControlUi();
        refreshEmulatorChrome();
        renderEmulatorScreen('wifi');
        showEmulatorStatus('Wi-Fi', 'Disconnected from the network.');
        return;
    }
    if (action === 'wifiDetails') {
        showEmulatorStatus('Wi-Fi', `${LUMEX_EMU_STATE.wifiSsid || 'Not connected'} · IP 10.0.2.41 · link 866 Mbps · ${LUMEX_EMU_STATE.wifiEnabled ? 'enabled' : 'disabled'}`);
        return;
    }
    if (action === 'bluetoothToggle') {
        toggleEmuBluetooth();
        return;
    }
    if (action === 'bluetoothScan') {
        void scanEmuBluetooth();
        return;
    }
    if (action === 'bluetoothConnect') {
        void connectEmuBluetoothDevice(element?.getAttribute('data-emu-device-id') || '');
        return;
    }
    if (action === 'bluetoothDisconnect') {
        disconnectEmuBluetoothDevice(element?.getAttribute('data-emu-device-id') || '');
        return;
    }
    if (action === 'bluetoothForget') {
        const id = element?.getAttribute('data-emu-device-id') || '';
        const device = LUMEX_EMU_STATE.bluetoothDevices.find(item => item.id === id);
        if (!device) return;
        if (device.connected) disconnectEmuBluetoothDevice(id);
        if (!device.simulated) device.device?.gatt?.disconnect();
        LUMEX_EMU_STATE.bluetoothDevices = LUMEX_EMU_STATE.bluetoothDevices.filter(item => item.id !== id);
        if (LUMEX_EMU_STATE.bluetoothPairingId === id) LUMEX_EMU_STATE.bluetoothPairingId = '';
        renderEmulatorScreen('bluetooth');
        showEmulatorStatus('Bluetooth', `${device.name} forgotten.`, 'success');
        return;
    }
    if (action === 'bluetoothPairCode') {
        const device = LUMEX_EMU_STATE.bluetoothDevices.find(item => !item.connected) || LUMEX_EMU_STATE.bluetoothDevices[0];
        LUMEX_EMU_STATE.bluetoothPairingId = device?.id || '';
        renderEmulatorScreen('bluetooth');
        showEmulatorStatus('Bluetooth', device ? `Pairing PIN for ${device.name}: 0000` : 'Scan for devices before pairing.');
        return;
    }
    if (action === 'openWifiApp') {
        openEmuApp('wifi', 'Wi-Fi');
        return;
    }
    if (action === 'openBluetoothApp') {
        openEmuApp('bluetooth', 'Bluetooth');
        return;
    }
    if (action === 'settingsToggle') {
        const setting = element?.getAttribute('data-emu-setting');
        if (setting === 'sound') toggleEmuSound();
        else if (setting === 'network') cycleEmuNetwork();
        else if (setting === 'bluetooth') toggleEmuBluetooth();
        else if (setting === 'location') toggleEmuLocation();
        else if (setting === 'darkMode') LUMEX_EMU_STATE.darkMode = !LUMEX_EMU_STATE.darkMode;
        updateEmulatorControlUi();
        renderEmulatorScreen('settings');
        refreshRustEmulatorFrame();
        showEmulatorStatus('Settings', `${setting || 'Setting'} updated.`);
    }
}

function handleEmuControl(action) {
    emuBeep(action === 'close' ? 420 : 720);
    if (LUMEX_ANDROID_STATE.enabled && LUMEX_ANDROID_STATE.booted) {
        const androidKeys = {
            power: 'KEYCODE_POWER',
            lock: 'KEYCODE_POWER',
            back: 'KEYCODE_BACK',
            home: 'KEYCODE_HOME',
            recents: 'KEYCODE_APP_SWITCH',
            volumeUp: 'KEYCODE_VOLUME_UP',
            volumeDown: 'KEYCODE_VOLUME_DOWN'
        };
        if (androidKeys[action]) {
            void sendAndroidAvdInput('key', { key: androidKeys[action] });
            showEmulatorStatus('Android AVD input', androidKeys[action]);
            return;
        }
        if (action === 'rotate') {
            LUMEX_ANDROID_STATE.rotation = (LUMEX_ANDROID_STATE.rotation + 1) % 4;
            void sendAndroidAvdInput('rotate', { value: LUMEX_ANDROID_STATE.rotation });
            showEmulatorStatus('Android AVD input', `Rotation ${LUMEX_ANDROID_STATE.rotation * 90}°`);
            return;
        }
        if (action === 'notification') {
            const canvas = document.getElementById('emuAndroidCanvas');
            const width = canvas?.width || 1080;
            const height = canvas?.height || 2400;
            void sendAndroidAvdInput('swipe', { x: Math.floor(width / 2), y: 6, x2: Math.floor(width / 2), y2: Math.floor(height * 0.36) });
            showEmulatorStatus('Android AVD input', 'Notification shade');
            return;
        }
        if (action === 'screenshot') {
            downloadAndroidAvdScreenshot();
            showEmulatorStatus('Android AVD screenshot', 'PNG saved to downloads.', 'success');
            return;
        }
        if (action === 'snapshot' || action === 'restoreSnapshot') {
            showEmulatorStatus('Android AVD', 'Snapshots are managed by the AVD manager, not this bridge.');
            return;
        }
    }
    const frame = document.getElementById('emulatorDeviceFrame');
    if (action === 'camera') return cycleEmuCamera();
    if (action === 'mic') return toggleEmuMic();
    if (action === 'gesture') return cycleEmuGesture();
    if (action === 'touch') return cycleEmuInputMode();
    if (action === 'keyboard') return toggleEmuKeyboard();
    if (action === 'closeSensor') return closeEmuSensor();
    const activeProfile = currentEmulatorProfile();
    if (activeProfile?.category === 'web' || activeProfile?.os === 'pwa') {
        if (action === 'browserNavigate') return runEmuAppAction('browserNavigate', document.getElementById('emuBrowserAddress'));
        if (action === 'browserBack') return runEmuAppAction('browserBack');
        if (action === 'browserForward') return runEmuAppAction('browserForward');
        if (action === 'browserReload') return runEmuAppAction('browserReload');
        if (action === 'browserHome') return runEmuAppAction('browserHome');
        if (action === 'browserBookmark') return runEmuAppAction('browserBookmark');
        if (action === 'browserNewTab') return runEmuAppAction('browserTabNew');
    }
    if (action === 'power') return LUMEX_SIM_STATE.powered ? simShutdown() : simBoot();
    if (action === 'sound') return toggleEmuSound();
    if (action === 'rotate') return simRotate();
    if (action === 'volumeUp') return simVolume(10);
    if (action === 'volumeDown') return simVolume(-10);
    if (action === 'notification') return simToggleShade();
    if (action === 'lock') return simToggleLock();
    if (action === 'snapshot') return simSaveSnapshot();
    if (action === 'restoreSnapshot') return simRestoreSnapshot();
    if (action === 'screenshot') return simScreenshot();
    if (action === 'back') {
        if (LUMEX_EMU_STATE.historyIndex > 0) {
            LUMEX_EMU_STATE.historyIndex -= 1;
            LUMEX_EMU_STATE.screen = LUMEX_EMU_STATE.history[LUMEX_EMU_STATE.historyIndex];
            renderEmulatorScreen(LUMEX_EMU_STATE.screen);
        } else {
            navigateEmulator('home');
        }
        showEmulatorStatus('Back', `Screen: ${LUMEX_EMU_STATE.screen}`);
    } else if (action === 'forward') {
        if (LUMEX_EMU_STATE.historyIndex < LUMEX_EMU_STATE.history.length - 1) {
            LUMEX_EMU_STATE.historyIndex += 1;
            LUMEX_EMU_STATE.screen = LUMEX_EMU_STATE.history[LUMEX_EMU_STATE.historyIndex];
            renderEmulatorScreen(LUMEX_EMU_STATE.screen);
        }
        showEmulatorStatus('Forward', `Screen: ${LUMEX_EMU_STATE.screen}`);
    } else if (action === 'home') {
        navigateEmulator('home');
        showEmulatorStatus('Home', 'Returned to the emulator home screen.');
    } else if (action === 'recents') {
        navigateEmulator('recents');
        showEmulatorStatus('Recents', 'Showing active emulator tasks.');
    } else if (action === 'minimize') {
        LUMEX_EMU_STATE.minimized = true;
        frame?.classList.add('emu-minimized');
        applyEmulatorZoom(undefined, { keepSaved: true });
        showEmulatorStatus('Minimized', 'Click the device or press Ctrl+M to restore.');
    } else if (action === 'restore') {
        LUMEX_EMU_STATE.minimized = false;
        frame?.classList.remove('emu-minimized');
        applyEmulatorZoom(undefined, { keepSaved: true });
        showEmulatorStatus('Restored', 'Application resumed.');
    } else if (action === 'maximize') {
        LUMEX_EMU_STATE.maximized = !LUMEX_EMU_STATE.maximized;
        frame?.classList.toggle('emu-maximized', LUMEX_EMU_STATE.maximized);
        applyEmulatorZoom(undefined, { keepSaved: true });
        showEmulatorStatus(LUMEX_EMU_STATE.maximized ? 'Maximized' : 'Restored size', 'Emulator window state changed.');
    } else if (action === 'close') {
        stopEmuCamera();
        stopEmuMic();
        LUMEX_EMU_STATE.camera = 'off';
        LUMEX_EMU_STATE.mic = false;
        hideEmuSensorOverlay();
        updateEmulatorControlUi();
        navigateEmulator('home');
        showEmulatorStatus('App closed', 'Returned to the emulator home screen.', 'error');
    } else if (action === 'reload') {
        reloadEmulatorState();
        showEmulatorStatus('Reloaded', 'Hot reload completed in ~240µs.', 'success');
    }
}

function toggleEmuSound() {
    LUMEX_EMU_STATE.sound = !LUMEX_EMU_STATE.sound;
    updateEmulatorControlUi();
    refreshEmulatorChrome();
    if (LUMEX_EMU_STATE.sound) emuBeep(880);
    showEmulatorStatus('Sound', `${LUMEX_EMU_STATE.sound ? 'Enabled' : 'Muted'} · volume ${LUMEX_EMU_STATE.volume}%`);
}

function setEmuVolume(value) {
    LUMEX_EMU_STATE.volume = Math.max(0, Math.min(100, Number(value) || 0));
    updateEmulatorControlUi();
    refreshEmulatorChrome();
}

function cycleEmuNetwork() {
    const modes = ['wifi', 'cellular', 'offline'];
    LUMEX_EMU_STATE.network = modes[(modes.indexOf(LUMEX_EMU_STATE.network) + 1) % modes.length];
    LUMEX_EMU_STATE.wifiEnabled = LUMEX_EMU_STATE.network === 'wifi';
    updateEmulatorControlUi();
    refreshEmulatorChrome();
    emuBeep(520);
    showEmulatorStatus('Network', `${LUMEX_EMU_STATE.network} emulation active`);
}

function toggleEmuLocation() {
    if (LUMEX_EMU_STATE.location) {
        LUMEX_EMU_STATE.location = false;
        LUMEX_EMU_STATE.locationFix = false;
        LUMEX_EMU_STATE.locationAccuracy = null;
        if (emuLocationWatchId !== null) navigator.geolocation?.clearWatch(emuLocationWatchId);
        emuLocationWatchId = null;
        updateEmulatorControlUi();
        refreshEmulatorChrome();
        showEmulatorStatus('GPS', 'Location services disabled.');
        return;
    }

    if (!navigator.geolocation?.watchPosition) {
        showEmulatorStatus('GPS', 'Geolocation hardware is unavailable in this browser context.', 'error');
        return;
    }

    LUMEX_EMU_STATE.location = true;
    LUMEX_EMU_STATE.locationFix = false;
    LUMEX_EMU_STATE.locationAccuracy = null;
    updateEmulatorControlUi();
    refreshEmulatorChrome();
    showEmulatorStatus('GPS', 'Waiting for location permission and a hardware fix…');
    try {
        emuLocationWatchId = navigator.geolocation.watchPosition(position => {
            if (!LUMEX_EMU_STATE.location) return;
            LUMEX_EMU_STATE.coords = {
                lat: position.coords.latitude,
                lon: position.coords.longitude
            };
            LUMEX_EMU_STATE.locationFix = true;
            LUMEX_EMU_STATE.locationAccuracy = position.coords.accuracy;
            if (LUMEX_EMU_STATE.screen === 'map') {
                LUMEX_EMU_STATE.mapPlace = { name: 'Current location', ...LUMEX_EMU_STATE.coords };
                LUMEX_EMU_STATE.mapSearchQuery = 'Current location';
                const coordinates = document.getElementById('emuMapCoordinates');
                const placeLabel = document.getElementById('emuMapPlaceLabel');
                if (coordinates) coordinates.innerHTML = `<i class="fa-solid fa-location-crosshairs mr-1 text-cyan-300"></i>${LUMEX_EMU_STATE.coords.lat.toFixed(4)}, ${LUMEX_EMU_STATE.coords.lon.toFixed(4)}`;
                if (placeLabel) placeLabel.textContent = 'Current location';
            } else if (LUMEX_EMU_STATE.screen === 'gps') {
                renderEmulatorScreen('gps');
            }
            updateEmulatorControlUi();
            refreshEmulatorChrome();
            const coords = `${LUMEX_EMU_STATE.coords.lat.toFixed(4)}, ${LUMEX_EMU_STATE.coords.lon.toFixed(4)}`;
            const accuracy = Math.round(position.coords.accuracy);
            showEmulatorStatus('GPS', `Live fix ±${accuracy} m · ${coords}`, 'success');
        }, error => {
            if (!LUMEX_EMU_STATE.location) return;
            LUMEX_EMU_STATE.location = false;
            LUMEX_EMU_STATE.locationFix = false;
            LUMEX_EMU_STATE.locationAccuracy = null;
            if (emuLocationWatchId !== null) navigator.geolocation.clearWatch(emuLocationWatchId);
            emuLocationWatchId = null;
            updateEmulatorControlUi();
            refreshEmulatorChrome();
            const message = error.code === 1
                ? 'Location permission was denied.'
                : error.code === 3
                    ? 'The device did not provide a location fix in time.'
                    : 'The device could not determine a location.';
            showEmulatorStatus('GPS', message, 'error');
        }, { enableHighAccuracy: true, maximumAge: 5000, timeout: 20000 });
    } catch (error) {
        LUMEX_EMU_STATE.location = false;
        LUMEX_EMU_STATE.locationFix = false;
        LUMEX_EMU_STATE.locationAccuracy = null;
        emuLocationWatchId = null;
        updateEmulatorControlUi();
        refreshEmulatorChrome();
        showEmulatorStatus('GPS', `Could not start location hardware: ${error.message}`, 'error');
    }
}

function applyEmulatorFoldMode() {
    const frame = document.getElementById('emulatorDeviceFrame');
    if (frame) frame.dataset.foldMode = LUMEX_EMU_STATE.foldMode;
    updateEmulatorControlUi();
}

function cycleEmuFold() {
    const fold = currentEmulatorProfile().fold || 0;
    if (!fold) {
        showEmulatorStatus('Fold', 'Current device is not foldable.', 'error');
        return;
    }
    const modes = fold === 2 ? ['flat', 'half', 'cover'] : ['flat', 'dual', 'cover'];
    const index = Math.max(0, modes.indexOf(LUMEX_EMU_STATE.foldMode));
    LUMEX_EMU_STATE.foldMode = modes[(index + 1) % modes.length];
    applyEmulatorFoldMode();
    renderEmulatorScreen(LUMEX_EMU_STATE.screen);
    refreshRustEmulatorFrame();
    showEmulatorStatus('Fold', `${fold}-fold posture: ${LUMEX_EMU_STATE.foldMode}.`);
}

function syncEmulatorToTarget(target, announce = true, preserveDevice = false) {
    const profile = LUMEX_TARGET_PROFILES[target] || LUMEX_TARGET_PROFILES['others'];
    if (!profile) return;
    const targetDevice = LUMEX_DEVICE_PROFILES.find(item => item.id === profile.id);
    const currentDevice = currentEmulatorProfile();
    const keepCurrentDevice = preserveDevice
        && targetDevice
        && currentDevice.os === targetDevice.os;
    const device = keepCurrentDevice ? currentDevice : targetDevice;
    if (device && device.id !== currentDevice.id) setDeviceFrame(device.category, device.id);
    const selected = device;
    if (announce) showEmulatorStatus(`Target: ${target}`, `Emulator changed to ${selected?.name || profile.id}.`);
    void refreshRunDevices();
}

function targetForEmulatorProfile(profile = currentEmulatorProfile()) {
    if (profile.category === 'web') return 'Web (WASM)';
    if (profile.category === 'embedded') return 'Embedded/IoT';
    const targetByOs = {
        android: 'Android',
        ios: 'iOS',
        harmony: 'HarmonyOS',
        windows: 'Windows',
        linux: 'Linux',
        macos: 'macOS'
    };
    return targetByOs[profile.os] || 'others';
}

(() => {
    const frame = document.getElementById('emulatorDeviceFrame');
    frame?.addEventListener('click', event => {
        const app = event.target.closest('[data-emu-app]');
        if (app) {
            event.preventDefault();
            openEmuApp(app.dataset.emuApp, app.dataset.emuAppName);
            return;
        }
        const appAction = event.target.closest('[data-emu-app-action]');
        if (appAction) {
            event.preventDefault();
            runEmuAppAction(appAction.dataset.emuAppAction, appAction);
            return;
        }
        const control = event.target.closest('[data-emu-control]');
        if (control) {
            event.preventDefault();
            handleEmuControl(control.dataset.emuControl);
            return;
        }
        if (LUMEX_EMU_STATE.minimized) handleEmuControl('restore');
    });
    document.getElementById('simDeviceShell')?.addEventListener('click', event => {
        const control = event.target.closest('[data-emu-control]');
        if (!control || control.closest('#emulatorDeviceFrame')) return;
        event.preventDefault();
        handleEmuControl(control.dataset.emuControl);
    });
    document.getElementById('simShade')?.addEventListener('click', event => {
        const action = event.target.closest('[data-sim-action]');
        if (!action) return;
        event.preventDefault();
        handleSimShadeAction(action.dataset.simAction);
    });
    document.getElementById('emuRustCanvas')?.addEventListener('pointerdown', event => {
        event.preventDefault();
        event.stopPropagation();
        handleRustEmulatorPointer(event);
    });
    document.getElementById('emuAndroidCanvas')?.addEventListener('pointerdown', handleAndroidAvdPointerDown);
    document.getElementById('emuAndroidCanvas')?.addEventListener('pointerup', handleAndroidAvdPointerUp);
    void adoptRunningAndroidAvd();
    const keyboardPanel = document.getElementById('emuKeyboardPanel');
    keyboardPanel?.addEventListener('click', event => {
        const key = event.target.closest('[data-emu-key]');
        if (!key) return;
        event.preventDefault();
        emuType(key.dataset.emuKey);
    });
    const screen = document.getElementById('emuScreen');
    const marker = document.getElementById('emuTouchMarker');
    let emuMapDrag = null;
    const placeMarker = event => {
        if (!marker || !screen) return;
        const rect = screen.getBoundingClientRect();
        marker.style.left = `${event.clientX - rect.left}px`;
        marker.style.top = `${event.clientY - rect.top}px`;
        marker.classList.add('active');
    };
    screen?.addEventListener('pointerdown', event => {
        const canvas = event.target.closest('[data-emu-map-canvas]');
        if (canvas && !event.target.closest('button')) {
            event.stopPropagation();
            emuMapDrag = {
                pointerId: event.pointerId,
                x: event.clientX,
                y: event.clientY,
                originX: LUMEX_EMU_STATE.mapPan.x,
                originY: LUMEX_EMU_STATE.mapPan.y
            };
            try { canvas.setPointerCapture(event.pointerId); } catch (e) {}
            return;
        }
        if (!LUMEX_EMU_STATE.touch || event.target.closest('button, input, [data-emu-control], [data-emu-key], [data-emu-app], [data-emu-app-action]')) return;
        emuTouchPoints.set(event.pointerId, { x: event.clientX, y: event.clientY });
        if (emuTouchPoints.size === 1) emuTouchStart = { x: event.clientX, y: event.clientY };
        if (emuTouchPoints.size === 2) {
            const points = [...emuTouchPoints.values()];
            emuGestureStart = Math.hypot(points[0].x - points[1].x, points[0].y - points[1].y);
        }
        placeMarker(event);
        try { screen.setPointerCapture(event.pointerId); } catch (e) {}
    });
    screen?.addEventListener('pointermove', event => {
        if (emuMapDrag && emuMapDrag.pointerId === event.pointerId) {
            event.stopPropagation();
            const dx = event.clientX - emuMapDrag.x;
            const dy = event.clientY - emuMapDrag.y;
            LUMEX_EMU_STATE.mapPan = { x: emuMapDrag.originX + dx, y: emuMapDrag.originY + dy };
            const layer = event.target.closest('[data-emu-map-canvas]')?.querySelector('.emu-map-layer');
            if (layer) {
                const scale = (1 + (LUMEX_EMU_STATE.mapZoom - 1) * 0.075).toFixed(2);
                layer.style.transform = `translate(${LUMEX_EMU_STATE.mapPan.x}px, ${LUMEX_EMU_STATE.mapPan.y}px) scale(${scale})`;
            }
            return;
        }
        if (!LUMEX_EMU_STATE.touch || !emuTouchPoints.has(event.pointerId)) return;
        emuTouchPoints.set(event.pointerId, { x: event.clientX, y: event.clientY });
        placeMarker(event);
        if (emuTouchPoints.size === 2 && emuGestureStart) {
            const points = [...emuTouchPoints.values()];
            const distance = Math.hypot(points[0].x - points[1].x, points[0].y - points[1].y);
            if (Math.abs(distance - emuGestureStart) > 24) {
                simulateEmuGesture(LUMEX_EMU_STATE.gesture, `${distance > emuGestureStart ? 'expand' : 'collapse'} to ${Math.round(distance)}px`);
                emuGestureStart = null;
            }
        }
    });
    screen?.addEventListener('pointerup', event => {
        if (emuMapDrag && emuMapDrag.pointerId === event.pointerId) {
            event.stopPropagation();
            emuMapDrag = null;
            showEmulatorStatus('Maps', `Map panned ${LUMEX_EMU_STATE.mapPan.x.toFixed(0)}px, ${LUMEX_EMU_STATE.mapPan.y.toFixed(0)}px.`);
            return;
        }
        if (!LUMEX_EMU_STATE.touch || !emuTouchPoints.has(event.pointerId)) return;
        const start = emuTouchStart;
        emuTouchPoints.delete(event.pointerId);
        emuGestureStart = null;
        setTimeout(() => marker?.classList.remove('active'), 180);
        if (!start || emuTouchPoints.size) return;
        const dx = event.clientX - start.x;
        const dy = event.clientY - start.y;
        if (Math.hypot(dx, dy) > 30) {
            const direction = Math.abs(dx) > Math.abs(dy) ? (dx > 0 ? 'right' : 'left') : (dy > 0 ? 'down' : 'up');
            simulateEmuGesture('swipe', `${direction} · ${Math.round(Math.hypot(dx, dy))}px`);
        } else {
            simulateEmuGesture('tap', `${Math.round(event.clientX)}, ${Math.round(event.clientY)}`);
        }
        emuTouchStart = null;
    });
    document.addEventListener('keydown', event => {
        const pane = document.getElementById('paneEmulator');
        if (!pane || pane.classList.contains('hidden')) return;
        const inside = pane.contains(event.target) || pane.classList.contains('floating-emulator');
        if (!inside) return;
        const key = event.key.toLowerCase();
        if (event.key === 'Escape') return handleEmuControl('back');
        if (event.key === 'F5') {
            event.preventDefault();
            return handleEmuControl('reload');
        }
        if (event.altKey && event.key === 'ArrowLeft') {
            event.preventDefault();
            return handleEmuControl('back');
        }
        if (event.altKey && event.key === 'ArrowRight') {
            event.preventDefault();
            return handleEmuControl('forward');
        }
        if (event.altKey && event.key === 'Home') {
            event.preventDefault();
            return handleEmuControl('home');
        }
        if ((event.ctrlKey || event.metaKey) && event.shiftKey && key === 'm') {
            event.preventDefault();
            return handleEmuControl('maximize');
        }
        if ((event.ctrlKey || event.metaKey) && key === 'm') {
            event.preventDefault();
            return handleEmuControl(LUMEX_EMU_STATE.minimized ? 'restore' : 'minimize');
        }
        if (LUMEX_EMU_STATE.keyboard && !event.ctrlKey && !event.metaKey && !event.altKey) {
            if (event.key === 'Backspace' || event.key === 'Enter' || event.key.length === 1) {
                event.preventDefault();
                emuType(event.key === ' ' ? 'space' : event.key);
            }
        }
    });
})();

async function loadDeviceProfile(device) {
    const meta = LUMEX_PACK_STATE.catalog.find(item => item.id === device);
    if (meta && !LUMEX_PACK_STATE.installed[device]) {
        showEmulatorStatus('Installing device pack', meta.name || device, 'info');
        try {
            await installDevicePack(device);
        } catch (error) {
            showEmulatorStatus('Device pack failed', error.message, 'error');
            return;
        }
    }
    applyDeviceProfile(device);
}

function applyDeviceProfile(device) {
    const frame = document.getElementById('emulatorDeviceFrame');
    const profile = LUMEX_DEVICE_PROFILES.find(item => item.id === device)
        || LUMEX_DEVICE_PROFILES[0];
    if (!frame || !profile) return;
    if (!profile.virtualDevice) {
        document.getElementById('simDeviceShell')?.classList.remove('is-real-device');
        document.getElementById('emuScreen')?.classList.remove('real-android-active');
        LUMEX_RUST_EMU_STATE.enabled = true;
        document.getElementById('emuRustCanvas')?.classList.remove('hidden');
        document.getElementById('emuAndroidCanvas')?.classList.add('hidden');
        document.getElementById('emuRustBtn')?.classList.add('is-active');
        document.getElementById('emuAndroidBtn')?.classList.remove('is-active');
    }
    LUMEX_SELECTED_DEVICE[profile.category] = profile.id;
    const select = document.getElementById('deviceProfileSelect');
    if (select && select.value !== profile.id && [...select.options].some(option => option.value === profile.id)) select.value = profile.id;

    frame.className = `device-frame emu-canvas-frame device-${profile.category} os-${profile.os}`;
    frame.dataset.category = profile.category;
    frame.dataset.os = profile.os;
    frame.dataset.fold = String(profile.fold || 0);
    frame.dataset.pack = profile.pack ? '1' : '0';
    frame.dataset.cutout = profile.chrome?.cutout?.type || 'none';
    frame.dataset.dpr = String(profile.dpr || 1);
    LUMEX_EMU_STATE.foldMode = 'flat';
    frame.dataset.foldMode = 'flat';
    applyEmulatorNativeTheme(fallbackNativeTheme(profile), { silent: true, rerender: false });

    const viewport = { width: profile.width, height: profile.height };
    const chrome = profile.chrome || {};
    const safe = chrome.safeArea || {};
    frame.style.setProperty('--emu-bezel', `${chrome.bezel ?? 8}px`);
    frame.style.setProperty('--emu-frame-radius', `${chrome.radius ?? 32}px`);
    frame.style.setProperty('--emu-status-h', `${chrome.statusBar ?? 22}px`);
    frame.style.setProperty('--emu-nav-h', `${chrome.navBar ?? 22}px`);
    frame.style.setProperty('--emu-safe-top', `${safe.top ?? 0}px`);
    frame.style.setProperty('--emu-safe-right', `${safe.right ?? 0}px`);
    frame.style.setProperty('--emu-safe-bottom', `${safe.bottom ?? 0}px`);
    frame.style.setProperty('--emu-safe-left', `${safe.left ?? 0}px`);
    const cutout = chrome.cutout || {};
    frame.style.setProperty('--emu-cutout-x', `${(cutout.x ?? 0.5) * 100}%`);
    frame.style.setProperty('--emu-cutout-y', `${cutout.y ?? 12}px`);
    frame.style.setProperty('--emu-cutout-size', `${cutout.size ?? 10}px`);
    frame.style.setProperty('--emu-cutout-w', `${cutout.width ?? 74}px`);
    frame.style.setProperty('--emu-cutout-h', `${cutout.height ?? 19}px`);

    applySimViewportSize(profile);

    stopEmuCamera();
    stopEmuMic();
    LUMEX_EMU_STATE.minimized = false;
    LUMEX_EMU_STATE.maximized = false;
    const initialScreen = profile.category === 'web' || profile.os === 'pwa' ? 'browser' : 'app';
    LUMEX_EMU_STATE.screen = initialScreen;
    LUMEX_EMU_STATE.history = [initialScreen];
    LUMEX_EMU_STATE.historyIndex = 0;
    LUMEX_EMU_STATE.camera = 'off';
    LUMEX_EMU_STATE.mic = false;
    LUMEX_EMU_STATE.keyboardText = '';
    hideEmuSensorOverlay();
    document.getElementById('simBootOverlay')?.classList.add('hidden');
    document.getElementById('simLockOverlay')?.classList.add('hidden');
    document.getElementById('simShade')?.classList.add('hidden');
    LUMEX_SIM_STATE.shadeOpen = false;
    LUMEX_SIM_STATE.locked = false;
    LUMEX_SIM_STATE.powered = true;
    LUMEX_SIM_STATE.booted = true;
    frame.classList.remove('emu-minimized', 'emu-maximized');
    simUpdateControlUi();
    refreshEmulatorChrome();
    applyEmulatorFoldMode();
    renderEmulatorScreen(LUMEX_EMU_STATE.screen);
    applyEmulatorZoom(profile);
    refreshRustEmulatorFrame();
    const badge = document.getElementById('emulatorRendererBadge');
    if (badge) badge.textContent = profile.engine;

    const code = document.getElementById('codeEditor').value;
    if (typeof renderLessonEmulatorPreview === 'function') renderLessonEmulatorPreview(code, typeof activeLesson !== 'undefined' ? activeLesson : null);
    logToConsole(`[Emulator] ${profile.name}: ${profile.engine}, ${viewport.width}×${viewport.height} @${profile.dpr || 1}x, ${profile.refreshHz || 60}Hz${profile.pack ? ' device pack' : ''}, native frame pipeline.`);
}

