const { app, BrowserWindow, Menu, dialog, ipcMain, shell } = require('electron');
const { watch } = require('fs');
const { writeFile } = require('fs/promises');
const path = require('path');
const { startServer } = require('../server');

const gotLock = app.requestSingleInstanceLock();
const isDev = !app.isPackaged || process.env.LUMEX_DEV === '1';
let mainWindow = null;
let serverInfo = null;
let hotReloadEnabled = process.env.LUMEX_HOT_RELOAD !== '0';
let hotReloadWatchers = [];
let reloadTimer = null;
let pendingOpenPath = null;

function showRendererDialog(title, message) {
    if (mainWindow && !mainWindow.isDestroyed()) {
        mainWindow.webContents.send('lumex:show-dialog', { title, message: String(message || '') });
    } else {
        console.error(`${title}: ${message}`);
    }
}

function normalizeOpenPath(value) {
    const raw = String(value || '').trim();
    if (!raw) return null;
    if (raw === '.') return process.cwd();
    if (/^lumex\s+/i.test(raw)) return normalizeOpenPath(raw.replace(/^lumex\s+/i, ''));
    if (raw.startsWith('lumex:')) {
        const rest = raw.slice(6).replace(/^\/\//, '');
        const target = rest.startsWith('open?path=') ? decodeURIComponent(rest.slice('open?path='.length)) : decodeURIComponent(rest);
        return target === '.' ? process.cwd() : target;
    }
    return raw;
}

function queueOpenPath(value) {
    const target = normalizeOpenPath(value);
    if (!target) return;
    pendingOpenPath = target;
    if (mainWindow && !mainWindow.isDestroyed()) {
        mainWindow.webContents.send('lumex:open-path', target);
        mainWindow.focus();
        pendingOpenPath = null;
    }
}

async function startBackend() {
    if (serverInfo) return serverInfo;
    try {
        serverInfo = await startServer({ port: 0, vite: isDev });
        return serverInfo;
    } catch (error) {
        showRendererDialog('Lumex SDK', `Backend failed to start: ${error.message}`);
        return null;
    }
}

function restartForHotReload() {
    clearTimeout(reloadTimer);
    reloadTimer = setTimeout(() => {
        app.relaunch();
        app.exit(0);
    }, 150);
}

function setupHotReloadWatcher() {
    hotReloadWatchers.forEach(watcher => watcher.close());
    hotReloadWatchers = [];
    if (!isDev || !hotReloadEnabled) return;

    const onChange = (_, filename) => {
        if (!String(filename || '').endsWith('.js')) return;
        restartForHotReload();
    };
    hotReloadWatchers.push(watch(__dirname, { recursive: true }, onChange));
    hotReloadWatchers.push(watch(path.join(__dirname, '..', 'server.js'), onChange));
}

async function createWindow() {
    const backend = await startBackend();
    if (!backend) return;

    mainWindow = new BrowserWindow({
        width: 1600,
        height: 1000,
        minWidth: 1100,
        minHeight: 720,
        title: 'Lumex IDE Studio',
        backgroundColor: '#020617',
        show: true,
        webPreferences: {
            preload: path.join(__dirname, 'preload.js'),
            contextIsolation: true,
            nodeIntegration: false,
            sandbox: true,
            webSecurity: true,
            allowRunningInsecureContent: false
        }
    });

    Menu.setApplicationMenu(null);
    mainWindow.setMenu(null);
    mainWindow.webContents.on('did-finish-load', () => {
        if (!pendingOpenPath) return;
        const target = pendingOpenPath;
        pendingOpenPath = null;
        mainWindow.webContents.send('lumex:open-path', target);
    });
    await mainWindow.loadURL(backend.url);
    mainWindow.on('closed', () => { mainWindow = null; });
}

ipcMain.handle('lumex:get-runtime', () => ({
    mode: 'electron',
    platform: process.platform,
    arch: process.arch,
    electron: process.versions.electron,
    chrome: process.versions.chrome,
    node: process.versions.node,
    apiBaseUrl: serverInfo ? serverInfo.url : '',
    vite: Boolean(serverInfo?.useVite),
    hmrEnabled: Boolean(serverInfo?.hmrEnabled),
    hotReload: hotReloadEnabled && isDev,
    nativeMenu: false
}));

ipcMain.handle('lumex:open-external', async (_, target) => {
    const url = new URL(String(target || ''));
    if (!['http:', 'https:'].includes(url.protocol)) throw new Error('Unsupported URL protocol');
    await shell.openExternal(url.toString());
    return true;
});

ipcMain.handle('lumex:pick-folder', async () => {
    const parent = mainWindow && !mainWindow.isDestroyed() ? mainWindow : null;
    const result = await dialog.showOpenDialog(parent, {
        title: 'Select project folder',
        properties: ['openDirectory', 'createDirectory']
    });
    return result.canceled || !result.filePaths.length ? null : result.filePaths[0];
});

ipcMain.handle('lumex:toggle-hot-reload', () => {
    hotReloadEnabled = !hotReloadEnabled;
    setupHotReloadWatcher();
    return { hotReloadEnabled, effective: hotReloadEnabled && isDev };
});

ipcMain.handle('lumex:toggle-dev-tools', () => {
    const window = BrowserWindow.getFocusedWindow();
    if (!window) return false;
    window.webContents.toggleDevTools();
    return true;
});

ipcMain.handle('lumex:save-code', async (_, payload) => {
    const filename = Array.from(String(payload?.filename || 'untitled.lumex'), character =>
        new RegExp('[/:*?"<>|]', 'g').test(character) ? '_' : character
    ).join('');
    const extension = path.extname(filename) || '.lumex';
    const basename = path.basename(filename, extension) || 'untitled';
    const destination = path.join(app.getPath('downloads'), `${basename}-${Date.now()}${extension}`);
    await writeFile(destination, String(payload?.code || ''), 'utf8');
    return destination;
});

if (!gotLock) {
    app.quit();
} else {
    app.setAsDefaultProtocolClient('lumex');

    app.on('second-instance', (event, argv) => {
        const target = argv.slice(1).find(argument => argument === '.' || argument.startsWith('lumex:'));
        if (target) queueOpenPath(target);
        if (!mainWindow) return;
        if (mainWindow.isMinimized()) mainWindow.restore();
        mainWindow.focus();
    });

    app.on('open-url', (event, url) => {
        event.preventDefault();
        queueOpenPath(url);
    });

    app.whenReady().then(() => {
        const initialTarget = process.argv.slice(1).find(argument => argument === '.' || argument.startsWith('lumex:'));
        if (initialTarget) queueOpenPath(initialTarget);
        setupHotReloadWatcher();
        return createWindow();
    }).catch(error => {
        showRendererDialog('Lumex SDK', error.message);
        app.quit();
    });

    app.on('window-all-closed', () => {
        if (process.platform !== 'darwin') app.quit();
    });

    app.on('activate', () => {
        if (BrowserWindow.getAllWindows().length === 0) createWindow();
    });

    app.on('before-quit', () => {
        clearTimeout(reloadTimer);
        hotReloadWatchers.forEach(watcher => watcher.close());
        hotReloadWatchers = [];
        if (serverInfo?.close) serverInfo.close().catch(() => {});
        else if (serverInfo?.server) serverInfo.server.close();
    });
}
