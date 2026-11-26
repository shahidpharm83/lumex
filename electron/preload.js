const { contextBridge, ipcRenderer } = require('electron');

contextBridge.exposeInMainWorld('lumexDesktop', Object.freeze({
    isElectron: true,
    getRuntime: () => ipcRenderer.invoke('lumex:get-runtime'),
    openExternal: url => ipcRenderer.invoke('lumex:open-external', url),
    saveCode: (filename, code) => ipcRenderer.invoke('lumex:save-code', { filename, code }),
    pickFolder: () => ipcRenderer.invoke('lumex:pick-folder'),
    toggleHotReload: () => ipcRenderer.invoke('lumex:toggle-hot-reload'),
    toggleDevTools: () => ipcRenderer.invoke('lumex:toggle-dev-tools'),
    onShowDialog: handler => {
        const listener = (_, payload) => handler(payload);
        ipcRenderer.on('lumex:show-dialog', listener);
        return () => ipcRenderer.removeListener('lumex:show-dialog', listener);
    },
    onOpenPath: handler => {
        const listener = (_, target) => handler(target);
        ipcRenderer.on('lumex:open-path', listener);
        return () => ipcRenderer.removeListener('lumex:open-path', listener);
    }
}));
