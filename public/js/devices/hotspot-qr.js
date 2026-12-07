function initDeviceModal() {
    LUMEX_RUN_TARGET_STATE.deviceTab = 'usb';
    switchDeviceModalTab('usb');
    void refreshDeviceModalList();
    const set = (id, value) => {
        const element = document.getElementById(id);
        if (element) element.value = value || '';
    };
    set('deviceModalBundle', document.getElementById('runBundlePath')?.value || '');
    set('deviceModalPackage', document.getElementById('runPackageName')?.value || '');
    if (LUMEX_RUN_TARGET_STATE.hotspot) {
        set('hotspotSsid', LUMEX_RUN_TARGET_STATE.hotspot.ssid);
        set('hotspotPassword', LUMEX_RUN_TARGET_STATE.hotspot.password);
        renderHotspotQr();
    }
}

function switchDeviceModalTab(tab) {
    const next = tab === 'wireless' ? 'wireless' : 'usb';
    LUMEX_RUN_TARGET_STATE.deviceTab = next;
    document.querySelectorAll('[data-device-tab]').forEach(button => {
        const active = button.dataset.deviceTab === next;
        button.classList.toggle('bg-indigo-600', active);
        button.classList.toggle('text-white', active);
        button.classList.toggle('text-slate-400', !active);
        button.classList.toggle('hover:bg-slate-800', !active);
        button.setAttribute('aria-selected', String(active));
    });
    const usb = document.getElementById('deviceUsbPanel');
    const wireless = document.getElementById('deviceWirelessPanel');
    if (usb) usb.classList.toggle('hidden', next !== 'usb');
    if (wireless) wireless.classList.toggle('hidden', next !== 'wireless');
    if (next === 'usb') void refreshDeviceModalList();
    else void ensureHotspot();
}

async function refreshDeviceModalList() {
    const select = document.getElementById('deviceModalList');
    try {
        const result = await androidAvdApi('/api/devices/scan', 'POST', {});
        const devices = Array.isArray(result.devices) ? result.devices : [];
        LUMEX_RUN_TARGET_STATE.physicalDevices = devices;
        if (select) {
            select.innerHTML = '<option value="">Auto-select ready device</option>' + devices.map(device =>
                `<option value="${escapeAttr(device.serial)}">${escapeHtml(device.kind || 'device')} · ${escapeHtml(device.serial)} · ${escapeHtml(device.model || device.state || '')}</option>`
            ).join('');
            if (devices.some(device => device.serial === LUMEX_RUN_TARGET_STATE.selectedSerial)) {
                select.value = LUMEX_RUN_TARGET_STATE.selectedSerial;
            }
        }
        modalText('deviceUsbStatus', devices.length ? `${devices.length} ADB device(s) detected.` : (result.error || 'No ADB devices detected. Connect a device or switch to Wireless.'));
    } catch (error) {
        modalText('deviceUsbStatus', `Device scan failed: ${error.message}`);
    }
}

function randomHotspotPassword() {
    const chars = 'ABCDEFGHJKLMNPQRSTUVWXYZabcdefghijkmnopqrstuvwxyz23456789';
    const values = new Uint32Array(12);
    if (globalThis.crypto?.getRandomValues) globalThis.crypto.getRandomValues(values);
    else values.forEach((_, index) => values[index] = Math.floor(Math.random() * chars.length));
    return Array.from(values, value => chars[value % chars.length]).join('');
}

function ensureHotspotData() {
    if (!LUMEX_RUN_TARGET_STATE.hotspot) {
        LUMEX_RUN_TARGET_STATE.hotspot = {
            ssid: `Lumex-Device-${String(Date.now()).slice(-4)}`,
            password: randomHotspotPassword()
        };
    }
    const set = (id, value) => {
        const element = document.getElementById(id);
        if (element && !element.value) element.value = value;
    };
    set('hotspotSsid', LUMEX_RUN_TARGET_STATE.hotspot.ssid);
    set('hotspotPassword', LUMEX_RUN_TARGET_STATE.hotspot.password);
    return LUMEX_RUN_TARGET_STATE.hotspot;
}

function wifiQrPayload(ssid, password) {
    const escape = value => String(value || '').replace(/([\\;,:"])/g, '\\$1');
    return `WIFI:T:WPA;S:${escape(ssid)};P:${escape(password)};H:false;;`;
}

async function ensureHotspot(forceRefresh) {
    if (LUMEX_RUN_TARGET_STATE.deviceTab !== 'wireless') return;
    const hotspot = ensureHotspotData();
    try {
        if (!forceRefresh) {
            const status = await androidAvdApi('/api/network/hotspot/status', 'POST', {});
            if (status.success && status.status?.active && (!status.status.ssid || status.status.ssid === hotspot.ssid)) {
                modalText('hotspotBadge', 'Active');
                document.getElementById('hotspotBadge')?.classList.replace('bg-slate-800', 'bg-emerald-900');
                modalText('hotspotStatus', 'Hotspot is already active. Scan the QR code from the device.');
                renderHotspotQr();
                return;
            }
        }
        await startHotspotFromModal();
    } catch (error) {
        modalText('hotspotStatus', `Hotspot check failed: ${error.message}`);
    }
}

async function startHotspotFromModal() {
    const ssid = document.getElementById('hotspotSsid')?.value.trim() || ensureHotspotData().ssid;
    const password = document.getElementById('hotspotPassword')?.value.trim() || ensureHotspotData().password;
    const interfaceName = document.getElementById('hotspotInterface')?.value.trim() || '';
    LUMEX_RUN_TARGET_STATE.hotspot = { ssid, password };
    try {
        const result = await androidAvdApi('/api/network/hotspot/start', 'POST', { ssid, password, interface: interfaceName });
        if (!result.success) throw new Error(result.error || 'Hotspot could not start.');
        modalText('hotspotBadge', 'Active');
        document.getElementById('hotspotBadge')?.classList.replace('bg-slate-800', 'bg-emerald-900');
        modalText('hotspotStatus', 'Hotspot started. Join this network on the device, then enable wireless debugging.');
        renderHotspotQr();
    } catch (error) {
        modalText('hotspotBadge', 'Manual');
        modalText('hotspotStatus', error.message);
        renderHotspotQr();
    }
}

async function stopHotspotFromModal() {
    try {
        const result = await androidAvdApi('/api/network/hotspot/stop', 'POST', {});
        if (!result.success) throw new Error(result.error || 'Hotspot could not stop.');
        modalText('hotspotBadge', 'Stopped');
        document.getElementById('hotspotBadge')?.classList.replace('bg-emerald-900', 'bg-slate-800');
        modalText('hotspotStatus', 'Host hotspot stopped.');
    } catch (error) {
        modalText('hotspotStatus', error.message);
    }
}

function parseDeviceQrPayload(payload) {
    const text = String(payload || '').trim();
    if (!text) return null;
    try {
        const parsed = JSON.parse(text);
        const ip = parsed.ip || parsed.host || parsed.address || '';
        const port = Number(parsed.port || 0);
        if (ip && port > 0) return { ip, port };
    } catch (_) {}
    const match = text.match(/(\d{1,3}(?:\.\d{1,3}){3})[:：](\d{1,5})/);
    if (match) return { ip: match[1], port: Number(match[2]) };
    if (text.includes('://')) {
        try {
            const url = new URL(text);
            const ip = url.searchParams.get('ip') || url.searchParams.get('address') || url.hostname;
            const port = Number(url.searchParams.get('port') || url.port || 0);
            if (ip && port > 0) return { ip, port };
        } catch (_) {}
    }
    const ssid = text.match(/(?:^|;)S:([^;]*)/);
    const password = text.match(/(?:^|;)P:([^;]*)/);
    if (ssid) {
        return { wifi: { ssid: ssid[1].replace(/\\([\\;,:"])/g, '$1'), password: password ? password[1].replace(/\\([\\;,:"])/g, '$1') : '' } };
    }
    return null;
}

function applyDeviceQrResult(parsed) {
    if (!parsed) {
        modalText('deviceQrStatus', 'QR code did not contain a supported device endpoint.');
        return;
    }
    if (parsed.wifi) {
        const ssidInput = document.getElementById('hotspotSsid');
        const passwordInput = document.getElementById('hotspotPassword');
        if (ssidInput) ssidInput.value = parsed.wifi.ssid;
        if (passwordInput) passwordInput.value = parsed.wifi.password;
        LUMEX_RUN_TARGET_STATE.hotspot = { ...parsed.wifi };
        modalText('deviceQrStatus', 'Wi-Fi credentials loaded from QR. Start the hotspot to share them.');
        renderHotspotQr();
        return;
    }
    const ipInput = document.getElementById('deviceModalIp');
    const portInput = document.getElementById('deviceModalPort');
    if (ipInput) ipInput.value = parsed.ip;
    if (portInput) portInput.value = String(parsed.port);
    modalText('deviceQrStatus', `Device endpoint loaded: ${parsed.ip}:${parsed.port}`);
}

function parsePastedDeviceQr() {
    applyDeviceQrResult(parseDeviceQrPayload(document.getElementById('deviceQrPaste')?.value || ''));
}

async function startDeviceQrScan() {
    const status = document.getElementById('deviceQrStatus');
    const video = document.getElementById('deviceQrVideo');
    if (!status || !video) return;
    if (!navigator.mediaDevices?.getUserMedia || typeof window.BarcodeDetector === 'undefined') {
        modalText('deviceQrStatus', 'Live QR scanning is unavailable in this browser. Paste the QR payload below.');
        document.getElementById('deviceQrPaste')?.focus();
        return;
    }
    try {
        stopDeviceQrScan();
        const stream = await navigator.mediaDevices.getUserMedia({ video: { facingMode: { ideal: 'environment' } }, audio: false });
        LUMEX_RUN_TARGET_STATE.qrStream = stream;
        video.srcObject = stream;
        video.classList.remove('hidden');
        await video.play();
        const detector = new window.BarcodeDetector({ formats: ['qr_code'] });
        const scanFrame = async () => {
            if (!LUMEX_RUN_TARGET_STATE.qrStream) return;
            try {
                const codes = await detector.detect(video);
                if (codes.length) {
                    applyDeviceQrResult(parseDeviceQrPayload(codes[0].rawValue));
                    stopDeviceQrScan();
                    return;
                }
            } catch (_) {}
            LUMEX_RUN_TARGET_STATE.qrFrame = requestAnimationFrame(scanFrame);
        };
        modalText('deviceQrStatus', 'Point the camera at the QR code shown on the device.');
        await scanFrame();
    } catch (error) {
        stopDeviceQrScan();
        modalText('deviceQrStatus', `Camera unavailable: ${error.message}. Paste the QR payload below.`);
    }
}

function stopDeviceQrScan() {
    if (LUMEX_RUN_TARGET_STATE.qrFrame) cancelAnimationFrame(LUMEX_RUN_TARGET_STATE.qrFrame);
    LUMEX_RUN_TARGET_STATE.qrFrame = 0;
    if (LUMEX_RUN_TARGET_STATE.qrStream) {
        LUMEX_RUN_TARGET_STATE.qrStream.getTracks().forEach(track => track.stop());
        LUMEX_RUN_TARGET_STATE.qrStream = null;
    }
    const video = document.getElementById('deviceQrVideo');
    if (video) {
        video.srcObject = null;
        video.classList.add('hidden');
    }
}

async function connectWirelessFromModal() {
    const ip = document.getElementById('deviceModalIp')?.value.trim() || '';
    const port = Number(document.getElementById('deviceModalPort')?.value || 0);
    if (!ip || !port || port < 1 || port > 65535) {
        modalText('deviceWirelessStatus', 'Enter a valid device IP and debugging port.');
        return;
    }
    try {
        const result = await androidAvdApi('/api/devices/connect', 'POST', { wireless_endpoint: { ip, port } });
        if (!result.success) throw new Error(result.error || 'Wireless connection failed.');
        const serial = result.device?.serial || `${ip}:${port}`;
        LUMEX_RUN_TARGET_STATE.selectedSerial = serial;
        modalText('deviceWirelessStatus', `Connected to ${serial}. Approve ADB debugging on the device if prompted.`);
    } catch (error) {
        modalText('deviceWirelessStatus', error.message);
    }
}

async function useDeviceFromModal() {
    const set = (id, value) => {
        const element = document.getElementById(id);
        if (element) element.value = value || '';
    };
    const serial = document.getElementById('deviceModalList')?.value || LUMEX_RUN_TARGET_STATE.selectedSerial || '';
    set('runPhysicalDevice', serial);
    set('runWirelessIp', document.getElementById('deviceModalIp')?.value || '');
    set('runWirelessPort', document.getElementById('deviceModalPort')?.value || '');
    set('runBundlePath', document.getElementById('deviceModalBundle')?.value || '');
    set('runPackageName', document.getElementById('deviceModalPackage')?.value || '');
    setRunTargetMode('device');
    closeRunTargetModal();
    await runCompilation({ mode: 'run', hotReload: true });
}

function qrGaloisInit() {
    const exp = new Array(512);
    const log = new Array(256);
    let value = 1;
    for (let i = 0; i < 255; i++) {
        exp[i] = value;
        log[value] = i;
        value <<= 1;
        if (value >= 256) value ^= 0x11d;
    }
    for (let i = 255; i < 512; i++) exp[i] = exp[i - 255];
    return { exp, log };
}

const QR_GF = qrGaloisInit();

function qrMul(a, b) {
    if (!a || !b) return 0;
    return QR_GF.exp[QR_GF.log[a] + QR_GF.log[b]];
}

function qrGenerator(degree) {
    let result = [1];
    for (let i = 0; i < degree; i++) {
        const next = new Array(result.length + 1).fill(0);
        for (let j = 0; j < result.length; j++) {
            next[j] ^= result[j];
            next[j + 1] ^= qrMul(result[j], QR_GF.exp[i]);
        }
        result = next;
    }
    return result.slice(1);
}

function qrEcc(data, degree) {
    const divisor = qrGenerator(degree);
    const remainder = new Array(degree).fill(0);
    for (const byte of data) {
        const factor = byte ^ remainder[0];
        remainder.shift();
        remainder.push(0);
        for (let i = 0; i < degree; i++) remainder[i] ^= qrMul(divisor[i], factor);
    }
    return remainder;
}

function qrMatrix(text) {
    const dataCodewords = [0, 19, 34, 55, 80, 108, 136, 156, 194, 232, 274];
    const eccCodewords = [0, 7, 10, 15, 20, 26, 18, 20, 24, 30, 18];
    const blockCounts = [0, 1, 1, 1, 1, 1, 2, 2, 2, 2, 4];
    const bytes = Array.from(new TextEncoder().encode(text));
    let version = 0;
    for (let candidate = 1; candidate <= 10; candidate++) {
        const countBits = candidate < 10 ? 8 : 16;
        if (4 + countBits + bytes.length * 8 + 4 <= dataCodewords[candidate] * 8) {
            version = candidate;
            break;
        }
    }
    if (!version) throw new Error('QR payload is too large.');
    const bits = [];
    const pushBits = (length, value) => {
        for (let i = length - 1; i >= 0; i--) bits.push(((value >>> i) & 1) !== 0);
    };
    pushBits(4, 0b0100);
    pushBits(version < 10 ? 8 : 16, bytes.length);
    bytes.forEach(byte => pushBits(8, byte));
    for (let i = 0; i < 4 && bits.length % 8 !== 0; i++) bits.push(false);
    while (bits.length % 8 !== 0) bits.push(false);
    const data = [];
    for (let i = 0; i < bits.length; i += 8) {
        let byte = 0;
        for (let j = 0; j < 8; j++) byte = (byte << 1) | (bits[i + j] ? 1 : 0);
        data.push(byte);
    }
    for (let pad = 0xec; data.length < dataCodewords[version]; pad ^= 0xec ^ 0x11) data.push(pad);
    const blocks = blockCounts[version];
    const shortLength = Math.floor(dataCodewords[version] / blocks);
    const longBlocks = dataCodewords[version] % blocks;
    const shortBlocks = blocks - longBlocks;
    const dataBlocks = [];
    const eccBlocks = [];
    let offset = 0;
    for (let i = 0; i < blocks; i++) {
        const length = shortLength + (i >= shortBlocks ? 1 : 0);
        const chunk = data.slice(offset, offset + length);
        offset += length;
        dataBlocks.push(chunk);
        eccBlocks.push(qrEcc(chunk, eccCodewords[version]));
    }
    const codewords = [];
    for (let i = 0; i < shortLength; i++) {
        for (let j = 0; j < blocks; j++) codewords.push(dataBlocks[j][i]);
    }
    for (let j = shortBlocks; j < blocks; j++) codewords.push(dataBlocks[j][shortLength]);
    for (let i = 0; i < eccCodewords[version]; i++) {
        for (let j = 0; j < blocks; j++) codewords.push(eccBlocks[j][i]);
    }
    const size = version * 4 + 17;
    const modules = Array.from({ length: size }, () => new Array(size).fill(false));
    const reserved = Array.from({ length: size }, () => new Array(size).fill(false));
    const setFunction = (x, y, dark) => {
        if (x < 0 || y < 0 || x >= size || y >= size) return;
        modules[y][x] = dark;
        reserved[y][x] = true;
    };
    const drawFinder = (cx, cy) => {
        for (let dy = -4; dy <= 4; dy++) {
            for (let dx = -4; dx <= 4; dx++) {
                const distance = Math.max(Math.abs(dx), Math.abs(dy));
                setFunction(cx + dx, cy + dy, distance !== 2 && distance !== 4);
            }
        }
    };
    drawFinder(3, 3);
    drawFinder(size - 4, 3);
    drawFinder(3, size - 4);
    for (let i = 8; i < size - 8; i++) {
        setFunction(6, i, i % 2 === 0);
        setFunction(i, 6, i % 2 === 0);
    }
    const alignPositions = [null, [], [6, 18], [6, 22], [6, 26], [6, 30], [6, 34], [6, 22, 38], [6, 24, 42], [6, 26, 46], [6, 28, 50]][version];
    for (const cy of alignPositions) {
        for (const cx of alignPositions) {
            if ((cx === 6 && cy === 6) || (cx === 6 && cy === size - 7) || (cx === size - 7 && cy === 6)) continue;
            for (let dy = -2; dy <= 2; dy++) {
                for (let dx = -2; dx <= 2; dx++) {
                    setFunction(cx + dx, cy + dy, Math.max(Math.abs(dx), Math.abs(dy)) !== 1);
                }
            }
        }
    }
    for (let i = 0; i <= 8; i++) {
        setFunction(8, i, false);
        setFunction(i, 8, false);
    }
    for (let i = 0; i < 8; i++) {
        setFunction(size - 1 - i, 8, false);
        setFunction(8, size - 1 - i, false);
    }
    if (version >= 7) {
        for (let i = 0; i < 18; i++) {
            const a = size - 11 + (i % 3);
            const b = Math.floor(i / 3);
            setFunction(a, b, false);
            setFunction(b, a, false);
        }
    }
    let index = 0;
    let upward = true;
    for (let right = size - 1; right > 0; right -= 2) {
        if (right === 6) right = 5;
        for (let vertical = 0; vertical < size; vertical++) {
            const y = upward ? size - 1 - vertical : vertical;
            for (let column = 0; column < 2; column++) {
                const x = right - column;
                if (reserved[y][x]) continue;
                let dark = false;
                if (index < codewords.length * 8) {
                    dark = ((codewords[index >>> 3] >>> (7 - (index & 7))) & 1) !== 0;
                    index++;
                }
                modules[y][x] = dark;
            }
        }
        upward = !upward;
    }
    for (let y = 0; y < size; y++) {
        for (let x = 0; x < size; x++) {
            if (!reserved[y][x] && (x + y) % 2 === 0) modules[y][x] = !modules[y][x];
        }
    }
    const formatData = 1 << 3;
    let remainder = formatData;
    for (let i = 0; i < 10; i++) remainder = (remainder << 1) ^ ((remainder >>> 9) * 0x537);
    const formatBits = ((formatData << 10) | remainder) ^ 0x5412;
    const formatBit = position => ((formatBits >>> position) & 1) !== 0;
    for (let i = 0; i <= 5; i++) setFunction(8, i, formatBit(i));
    setFunction(8, 7, formatBit(6));
    setFunction(8, 8, formatBit(7));
    setFunction(7, 8, formatBit(8));
    for (let i = 9; i < 15; i++) setFunction(14 - i, 8, formatBit(i));
    for (let i = 0; i < 8; i++) setFunction(size - 1 - i, 8, formatBit(i));
    for (let i = 8; i < 15; i++) setFunction(8, size - 15 + i, formatBit(i));
    setFunction(8, size - 8, true);
    if (version >= 7) {
        let versionRemainder = version;
        for (let i = 0; i < 12; i++) versionRemainder = (versionRemainder << 1) ^ ((versionRemainder >>> 11) * 0x1f25);
        const versionBits = (version << 12) | versionRemainder;
        for (let i = 0; i < 18; i++) {
            const dark = ((versionBits >>> i) & 1) !== 0;
            const a = size - 11 + (i % 3);
            const b = Math.floor(i / 3);
            setFunction(a, b, dark);
            setFunction(b, a, dark);
        }
    }
    return modules;
}

function renderQrCode(canvas, text) {
    if (!canvas) return;
    const matrix = qrMatrix(text);
    const quiet = 4;
    const dimension = matrix.length + quiet * 2;
    const scale = Math.max(2, Math.floor(Math.min(canvas.width, canvas.height) / dimension));
    canvas.width = dimension * scale;
    canvas.height = dimension * scale;
    const context = canvas.getContext('2d');
    context.fillStyle = '#ffffff';
    context.fillRect(0, 0, canvas.width, canvas.height);
    context.fillStyle = '#000000';
    matrix.forEach((row, y) => {
        row.forEach((dark, x) => {
            if (dark) context.fillRect((x + quiet) * scale, (y + quiet) * scale, scale, scale);
        });
    });
}

function renderHotspotQr() {
    const canvas = document.getElementById('hotspotQrCanvas');
    const hotspot = LUMEX_RUN_TARGET_STATE.hotspot;
    if (!canvas || !hotspot) return;
    const payload = wifiQrPayload(hotspot.ssid, hotspot.password);
    renderQrCode(canvas, payload);
    const output = document.getElementById('hotspotQrText');
    if (output) output.textContent = payload;
}

