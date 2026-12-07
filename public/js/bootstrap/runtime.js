window.lumexRuntime = window.lumexDesktop ? 'electron' : 'browser';
document.documentElement.dataset.lumexRuntime = window.lumexRuntime;
window.lumexOpenExternal = url => {
    if (window.lumexDesktop?.openExternal) return window.lumexDesktop.openExternal(url);
    return window.open(url, '_blank', 'noopener,noreferrer');
};
document.addEventListener('DOMContentLoaded', () => {
    const badge = document.getElementById('runtimeModeBadge');
    if (!badge) return;
    badge.textContent = window.lumexRuntime === 'electron' ? 'Electron' : 'Browser';
    badge.classList.add(window.lumexRuntime === 'electron' ? 'bg-indigo-600' : 'bg-slate-700');
    if (window.lumexDesktop?.getRuntime) {
        window.lumexDesktop.getRuntime().then(info => {
            badge.textContent = `Electron ${info.electron || ''}`.trim();
            badge.title = `${info.platform || 'unknown'} · ${info.apiBaseUrl || ''}`;
        }).catch(() => {});
    }
});
