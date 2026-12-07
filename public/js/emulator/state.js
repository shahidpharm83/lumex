const LUMEX_EMU_STATE = {
    sound: true,
    volume: 70,
    network: 'wifi',
    wifiEnabled: true,
    location: false,
    locationFix: false,
    locationAccuracy: null,
    coords: { lat: 23.8103, lon: 90.4125 },
    minimized: false,
    maximized: false,
    screen: 'app',
    history: ['app'],
    historyIndex: 0,
    camera: 'off',
    mic: false,
    gesture: 'swipe',
    touch: true,
    keyboard: false,
    keyboardText: '',
    lastGesture: '',
    filesPath: '/storage/emulated/0',
    filesQuery: '',
    selectedFilePath: '',
    mapZoom: 14,
    mapSearchQuery: 'Lumex HQ',
    mapPlace: { name: 'Lumex HQ', lat: 23.8103, lon: 90.4125 },
    cameraCaptures: 0,
    cameraPhotos: [],
    cameraGalleryOpen: false,
    bluetooth: false,
    bluetoothDevices: [],
    browserUrl: 'https://example.com',
    browserHistory: ['https://example.com'],
    browserHistoryIndex: 0,
    darkMode: true,
    foldMode: 'flat',
    installedApp: null,
    nativeTheme: null,
    wifiSsid: 'Lumex-Guest',
    albumViewerIndex: -1,
    filesView: 'list',
    filesSort: 'name',
    fileClipboard: null,
    virtualFolders: {},
    virtualFiles: {},
    deletedFilePaths: [],
    cameraMode: 'photo',
    cameraRecording: false,
    cameraFlash: false,
    cameraTimer: 0,
    cameraZoom: 1,
    cameraGrid: true,
    wifiNetworks: [
        { ssid: 'Lumex-Guest', signal: 82, security: 'Open', connected: true },
        { ssid: 'Lumex-5G', signal: 68, security: 'WPA2', connected: false },
        { ssid: 'Studio-WiFi', signal: 54, security: 'WPA3', connected: false },
        { ssid: 'GuestNetwork', signal: 37, security: 'WPA2', connected: false }
    ],
    mapPan: { x: 0, y: 0 },
    mapLayer: 'standard',
    mapRoute: null,
    mapFavorites: ['Lumex HQ', 'Dhaka', 'London', 'Tokyo'],
    browserBookmarks: ['https://example.com', 'https://openstreetmap.org'],
    browserTabs: ['https://example.com'],
    browserActiveTab: 0,
    bluetoothPairingId: ''
};
const LUMEX_SIM_STATE = {
    powered: true,
    booted: true,
    locked: false,
    orientation: 'portrait',
    brightness: 80,
    shadeOpen: false,
    bootTimer: null,
    hudTimer: null
};
const LUMEX_SIM_SNAPSHOT_KEY = 'lumex.simulator.snapshot.v1';
const LUMEX_RUST_EMU_STATE = { enabled: true, activePanel: 0, tapCount: 0, loading: false };
const LUMEX_ANDROID_STATE = { enabled: false, running: false, booted: false, avd: '', serial: '', screenMode: 'single', loading: false, polling: false, pollTimer: null, pointerStart: null, rotation: 0 };
const LUMEX_ZOOM_STORAGE_KEY = 'lumex.emulator.zoom.v1';
function loadEmulatorZoomPrefs() {
    try { return JSON.parse(localStorage.getItem(LUMEX_ZOOM_STORAGE_KEY) || '{}') || {}; } catch (_) { return {}; }
}
const LUMEX_ZOOM_STATE = {
    mode: 'fit',
    scale: 1,
    applied: 1,
    values: loadEmulatorZoomPrefs(),
    observer: null
};
let emuLastFrameHtml = '';
let emuStatusTimer = null;
let emuAudioContext = null;
let emuCameraStream = null;
let emuMicStream = null;
let emuLocationWatchId = null;
let emuCameraTimer = null;
let emuCameraRecordTimer = null;
let emuCaptureTimer = null;
let emuMicTimer = null;
let emuMicAnalyser = null;
let emuTouchPoints = new Map();
let emuTouchStart = null;
let emuGestureStart = null;

// ─────────────────────────────────────────────────────────────────────────
// PlatformAdapter  –  Lumex SDK v11 formal per-platform token adapter.
// Encapsulates Material3 / Cupertino / ArkUI / Fluent / AppKit / GTK /
// Web / Embedded design-system tokens, safe-area insets, navigation-chrome
// style, font-stack, density, and radius profiles per Lumex target.
// Usage:
//   const adapter = PlatformAdapter.forTarget('Android');
//   adapter.apply(document.getElementById('emulatorDeviceFrame'));
// ─────────────────────────────────────────────────────────────────────────
