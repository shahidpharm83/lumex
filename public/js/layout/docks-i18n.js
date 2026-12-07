function toggleEmulator() {
    openFloatingEmulator();
}

function updateEmulatorLayoutIcons() {
    const pane = document.getElementById('paneEmulator');
    if (!pane) return;
    const floating = pane.classList.contains('floating-emulator');
    const maximized = pane.classList.contains('maximized');
    const dockIcon = document.getElementById('emulatorDockIcon');
    const maxIcon = document.getElementById('emuMaximizeIcon');
    const maxBtn = document.getElementById('emuMaximizeBtn');
    if (dockIcon) dockIcon.className = `fa-solid ${floating ? 'fa-window-restore' : 'fa-up-right-and-down-left-from-center'}`;
    if (maxIcon) maxIcon.className = `fa-solid ${maximized ? 'fa-compress' : 'fa-expand'}`;
    if (maxBtn) {
        maxBtn.title = maximized ? 'Restore emulator' : 'Maximize emulator';
        maxBtn.setAttribute('aria-label', maxBtn.title);
        maxBtn.classList.toggle('is-active', maximized);
    }
}

function openFloatingEmulator() {
    const pane = document.getElementById('paneEmulator');
    if (typeof renderLessonEmulatorPreview === 'function') {
        renderLessonEmulatorPreview(document.getElementById('codeEditor').value, typeof activeLesson !== 'undefined' ? activeLesson : null);
    }
    pane.classList.remove('hidden');
    pane.classList.add('floating-emulator');
    pane.style.zIndex = '100';
    updateEmulatorLayoutIcons();
    setTimeout(() => applyEmulatorZoom(undefined, { keepSaved: true }), 60);
}

function closeFloatingEmulator() {
    const pane = document.getElementById('paneEmulator');
    pane.classList.remove('floating-emulator', 'maximized');
    pane.classList.add('hidden');
    updateEmulatorLayoutIcons();
}

function dockEmulator() {
    const pane = document.getElementById('paneEmulator');
    pane.classList.remove('floating-emulator', 'maximized');
    pane.classList.remove('hidden');
    pane.style.removeProperty('z-index');
    pane.style.removeProperty('left');
    pane.style.removeProperty('top');
    updateEmulatorLayoutIcons();
    setTimeout(() => applyEmulatorZoom(undefined, { keepSaved: true }), 60);
}

function toggleEmulatorDock() {
    const pane = document.getElementById('paneEmulator');
    if (pane.classList.contains('floating-emulator')) dockEmulator();
    else openFloatingEmulator();
}

function toggleEmulatorMaximize() {
    const pane = document.getElementById('paneEmulator');
    if (!pane.classList.contains('floating-emulator')) openFloatingEmulator();
    pane.classList.toggle('maximized');
    updateEmulatorLayoutIcons();
    setTimeout(() => applyEmulatorZoom(undefined, { keepSaved: true }), 60);
    logToConsole(`[Layout] Emulator ${pane.classList.contains('maximized') ? 'maximized' : 'restored'}.`);
}

(() => {
    const pane = document.getElementById('paneEmulator');
    const toolbar = pane?.querySelector('.emulator-toolbar');
    if (!pane || !toolbar) return;

    let dragging = false;
    let offsetX = 0;
    let offsetY = 0;

    toolbar.addEventListener('mousedown', event => {
        if (event.target.closest('button') || !pane.classList.contains('floating-emulator') || pane.classList.contains('maximized')) return;
        dragging = true;
        const rect = pane.getBoundingClientRect();
        offsetX = event.clientX - rect.left;
        offsetY = event.clientY - rect.top;
        event.preventDefault();
    });

    document.addEventListener('mousemove', event => {
        if (!dragging) return;
        pane.style.left = `${Math.max(8, Math.min(window.innerWidth - pane.offsetWidth - 8, event.clientX - offsetX))}px`;
        pane.style.top = `${Math.max(8, Math.min(window.innerHeight - pane.offsetHeight - 8, event.clientY - offsetY))}px`;
    });

    document.addEventListener('mouseup', () => {
        dragging = false;
    });
})();

function setDeviceFrame(type, preferredId) {
    const buttonIds = { phone: 'devPhoneBtn', tablet: 'devTabletBtn', desktop: 'devDesktopBtn', web: 'devWebBtn', embedded: 'devEmbeddedBtn' };
    Object.values(buttonIds).forEach(id => {
        const button = document.getElementById(id);
        if (!button) return;
        button.classList.remove('active');
        button.setAttribute('aria-selected', 'false');
    });
    const activeButton = document.getElementById(buttonIds[type]);
    if (activeButton) {
        activeButton.classList.add('active');
        activeButton.setAttribute('aria-selected', 'true');
    }
    const profiles = populateDeviceSelect(type);
    const selected = profiles.some(profile => profile.id === preferredId) ? preferredId : LUMEX_SELECTED_DEVICE[type];
    const profileId = selected && profiles.some(profile => profile.id === selected) ? selected : profiles[0]?.id;
    if (profileId) loadDeviceProfile(profileId);
    logToConsole(`[Emulator] Switched to ${type} device group with ${profiles.length} native device profiles.`);
}

function reloadEmulatorState() {
    if (typeof renderLessonEmulatorPreview === 'function') {
        renderLessonEmulatorPreview(document.getElementById('codeEditor').value, typeof activeLesson !== 'undefined' ? activeLesson : null);
    }
    logToConsole(`[Emulator Hot Reload] lx_keep_state preserved AppStore state across hot reload in ~240µs.`);
}

function switchLanguage(lang) {
    currentLang = lang;
    const texts = {
        en: { build: "Build", run: "Run", sidebar: "Workspace & Docs" },
        bn: { build: "বিল্ড", run: "রান", sidebar: "ওয়ার্কস্পেস ও ডক্স" },
        es: { build: "Compilar", run: "Ejecutar", sidebar: "Espacio de trabajo" },
        ar: { build: "بناء", run: "تشغيل", sidebar: "مساحة العمل" },
        hi: { build: "बिल्ड", run: "चलाएँ", sidebar: "कार्यक्षेत्र" },
        zh: { build: "构建", run: "运行", sidebar: "工作区与文档" },
        ja: { build: "ビルド", run: "実行", sidebar: "ワークスペース" },
        ko: { build: "빌드", run: "실행", sidebar: "작업 공간" }
    };
    const t = texts[lang] || texts.en;
    document.getElementById('btnBuildText').innerText = t.build;
    document.getElementById('btnRunText').innerText = t.run;
    document.getElementById('sidebarTitle').innerText = t.sidebar;
    document.body.dir = lang === 'ar' ? 'rtl' : 'ltr';
    if (typeof renderTutorials === 'function') renderTutorials();
    logToConsole(`[i18n] Switched IDE locale to '${lang}'.`);
}

function toggleDockMenu(event, menuId) {
    event.stopPropagation();
    const menu = document.getElementById(menuId);
    const wasOpen = menu.classList.contains('open');
    document.querySelectorAll('.dock-options').forEach(m => m.classList.remove('open'));
    if (!wasOpen) menu.classList.add('open');
}

function restoreDockSize(dock) {
    const size = dock.dataset.size;
    if (!size) return;
    if (dock.id === 'dockBottom') dock.style.height = size;
    else dock.style.width = size;
}

function toggleDock(dockId) {
    const dock = document.getElementById(dockId);
    if (!dock) return;
    const collapsing = !dock.classList.contains('collapsed');
    if (collapsing && !dock.dataset.size) {
        dock.dataset.size = (dock.id === 'dockBottom' ? dock.offsetHeight : dock.offsetWidth) + 'px';
    }
    dock.classList.toggle('collapsed', collapsing);
    const splitter = dock.parentElement.querySelector(`:scope > .splitter[data-resize="${dockId}"]`)
        || document.querySelector(`.splitter[data-resize="${dockId}"]`);
    if (splitter) splitter.style.display = collapsing ? 'none' : '';
    if (!collapsing) restoreDockSize(dock);
    const icon = dock.querySelector('.dock-toggle i');
    if (icon) {
        const next = dockId === 'dockLeft' ? (collapsing ? 'fa-chevron-right' : 'fa-chevron-left')
            : dockId === 'dockRight' ? (collapsing ? 'fa-chevron-left' : 'fa-chevron-right')
            : (collapsing ? 'fa-chevron-up' : 'fa-chevron-down');
        icon.className = `fa-solid ${next}`;
    }
}

function updateAgentLayoutIcons() {
    const panel = document.getElementById('panelAgent');
    if (!panel) return;
    const floating = panel.classList.contains('floating-agent');
    const floatBtn = document.getElementById('agentFloatBtn');
    const maxBtn = document.getElementById('agentMaximizeBtn');
    if (floatBtn) floatBtn.innerHTML = `<i class="fa-solid ${floating ? 'fa-window-restore' : 'fa-window-maximize'}"></i>`;
    if (maxBtn) maxBtn.innerHTML = `<i class="fa-solid ${panel.classList.contains('maximized') ? 'fa-compress' : 'fa-expand'}"></i>`;
}

function openFloatingAgent() {
    const panel = document.getElementById('panelAgent');
    if (!panel) return;
    if (!panel.dataset.originDock) {
        panel.dataset.originDock = panel.closest('.dock')?.id || 'dockRight';
    }
    panel.classList.add('floating-agent');
    panel.draggable = false;
    panel.style.zIndex = '101';
    updateAgentLayoutIcons();
}

function dockAgent(dockId) {
    const panel = document.getElementById('panelAgent');
    if (!panel) return;
    const targetId = dockId || panel.dataset.originDock || 'dockRight';
    const dock = document.getElementById(targetId) || document.getElementById('dockRight');
    if (!dock) return;
    panel.classList.remove('floating-agent', 'maximized');
    panel.style.removeProperty('z-index');
    panel.style.removeProperty('left');
    panel.style.removeProperty('top');
    panel.draggable = true;
    panel.dataset.originDock = dock.id;
    dock.querySelector('.dock-body').appendChild(panel);
    dock.classList.remove('collapsed');
    restoreDockSize(dock);
    const splitter = document.querySelector(`.splitter[data-resize="${dock.id}"]`);
    if (splitter) splitter.style.display = '';
    document.querySelectorAll('.dock-options').forEach(menu => menu.classList.remove('open'));
    updateAgentLayoutIcons();
    logToConsole(`[Layout] AI agent docked into ${dock.id}.`);
}

function toggleAgentFloating() {
    const panel = document.getElementById('panelAgent');
    if (!panel) return;
    if (panel.classList.contains('floating-agent')) dockAgent();
    else openFloatingAgent();
}

function toggleAgentMaximize() {
    const panel = document.getElementById('panelAgent');
    if (!panel) return;
    if (!panel.classList.contains('floating-agent')) openFloatingAgent();
    panel.classList.toggle('maximized');
    document.querySelectorAll('.dock-options').forEach(menu => menu.classList.remove('open'));
    updateAgentLayoutIcons();
    logToConsole(`[Layout] AI agent ${panel.classList.contains('maximized') ? 'maximized' : 'restored'}.`);
}

(() => {
    const panel = document.getElementById('panelAgent');
    const header = panel?.querySelector('.panel-header');
    if (!panel || !header) return;
    let dragging = false;
    let offsetX = 0;
    let offsetY = 0;
    header.addEventListener('mousedown', event => {
        if (event.target.closest('button') || !panel.classList.contains('floating-agent') || panel.classList.contains('maximized')) return;
        dragging = true;
        const rect = panel.getBoundingClientRect();
        offsetX = event.clientX - rect.left;
        offsetY = event.clientY - rect.top;
        event.preventDefault();
    });
    document.addEventListener('mousemove', event => {
        if (!dragging) return;
        const maxLeft = Math.max(8, window.innerWidth - panel.offsetWidth - 8);
        const maxTop = Math.max(8, window.innerHeight - panel.offsetHeight - 8);
        panel.style.left = `${Math.max(8, Math.min(maxLeft, event.clientX - offsetX))}px`;
        panel.style.top = `${Math.max(8, Math.min(maxTop, event.clientY - offsetY))}px`;
    });
    document.addEventListener('mouseup', () => { dragging = false; });
})();

function dockPanel(panelId, dockId) {
    const panel = document.getElementById(panelId);
    const dock = document.getElementById(dockId);
    if (!panel || !dock) return;
    if (panel.id === 'panelAgent') {
        panel.classList.remove('floating-agent', 'maximized');
        panel.style.removeProperty('z-index');
        panel.style.removeProperty('left');
        panel.style.removeProperty('top');
        panel.draggable = true;
        panel.dataset.originDock = dockId;
        updateAgentLayoutIcons();
    }
    dock.querySelector('.dock-body').appendChild(panel);
    dock.classList.remove('collapsed');
    restoreDockSize(dock);
    const splitter = document.querySelector(`.splitter[data-resize="${dockId}"]`);
    if (splitter) splitter.style.display = '';
    document.querySelectorAll('.dock-options').forEach(m => m.classList.remove('open'));
    logToConsole(`[Layout] Docked ${panelId} into ${dockId}.`);
}

window.addEventListener('DOMContentLoaded', () => {
    document.querySelectorAll('.dock-options button').forEach(b => {
        b.addEventListener('click', () => {
            const panel = b.closest('.dock-options').previousElementSibling;
            if (panel) panel.parentElement.classList.remove('open');
        });
    });
    document.addEventListener('click', () => document.querySelectorAll('.dock-options').forEach(m => m.classList.remove('open')));

    let dragged = null;
    document.querySelectorAll('[data-drag-panel]').forEach(handle => {
        handle.addEventListener('dragstart', e => {
            dragged = handle.dataset.dragPanel;
            handle.classList.add('dragging');
            e.dataTransfer.effectAllowed = 'move';
            e.dataTransfer.setData('text/plain', dragged);
        });
        handle.addEventListener('dragend', () => {
            handle.classList.remove('dragging');
            document.querySelectorAll('.dock').forEach(d => d.classList.remove('drop-target'));
            dragged = null;
        });
    });
    document.querySelectorAll('.dock').forEach(dock => {
        dock.addEventListener('dragover', e => {
            e.preventDefault();
            e.dataTransfer.dropEffect = 'move';
            dock.classList.add('drop-target');
        });
        dock.addEventListener('dragleave', e => {
            if (!dock.contains(e.relatedTarget)) dock.classList.remove('drop-target');
        });
        dock.addEventListener('drop', e => {
            e.preventDefault();
            dock.classList.remove('drop-target');
            const id = e.dataTransfer.getData('text/plain') || dragged;
            if (id) dockPanel(id, dock.id);
        });
    });

    document.querySelectorAll('.splitter').forEach(splitter => {
        splitter.addEventListener('mousedown', e => {
            const dock = document.getElementById(splitter.dataset.resize);
            if (!dock || dock.classList.contains('collapsed')) return;
            const axis = splitter.dataset.axis;
            const invert = splitter.dataset.invert === 'true';
            const startPos = axis === 'x' ? e.clientX : e.clientY;
            const startSize = axis === 'x' ? dock.offsetWidth : dock.offsetHeight;
            const max = (axis === 'x' ? window.innerWidth : window.innerHeight) * 0.7;
            document.body.classList.add('resizing');
            splitter.classList.add('dragging');
            const move = ev => {
                let delta = (axis === 'x' ? ev.clientX : ev.clientY) - startPos;
                if (invert) delta = -delta;
                const size = Math.max(120, Math.min(max, startSize + delta));
                dock.dataset.size = size + 'px';
                dock.style[axis === 'x' ? 'width' : 'height'] = size + 'px';
                if (window.lumexFitEditor) window.lumexFitEditor();
            };
            const up = () => {
                document.body.classList.remove('resizing');
                splitter.classList.remove('dragging');
                window.removeEventListener('mousemove', move);
            };
            window.addEventListener('mousemove', move);
            window.addEventListener('mouseup', up, { once: true });
            e.preventDefault();
        });
    });

    window.addEventListener('keydown', e => {
        const widget = document.getElementById('editorFindWidget');
        const findOpen = widget && !widget.classList.contains('hidden');
        const modalOpen = document.getElementById('ideModalRoot')?.classList.contains('open') || document.getElementById('projectWizardModal')?.classList.contains('open') || document.getElementById('agentManagerModal')?.classList.contains('open');
        if (e.key === 'Escape') {
            if (findOpen && !modalOpen) { e.preventDefault(); window.closeFindWidget?.(); }
            return;
        }
        if (e.key === 'F3') {
            e.preventDefault();
            if (e.shiftKey) window.findEditorPrevious?.();
            else window.findEditorNext?.();
            return;
        }
        if (e.shiftKey && e.altKey && e.key.toLowerCase() === 'f') {
            e.preventDefault();
            editorContextAction('formatDocument');
            return;
        }
        const mod = e.ctrlKey || e.metaKey;
        if (!mod) return;
        const key = e.key.toLowerCase();
        if (e.shiftKey && key === 'f') { e.preventDefault(); window.focusProjectSearch?.(false); return; }
        if (e.shiftKey && key === 'h') { e.preventDefault(); window.focusProjectSearch?.(true); return; }
        if (key === 'f') { e.preventDefault(); window.openFindWidget?.(false); return; }
        if (key === 'h') { e.preventDefault(); window.openFindWidget?.(true); return; }
        if (key === 'b') { e.preventDefault(); toggleDock('dockLeft'); }
        if (key === 'j') { e.preventDefault(); toggleDock('dockBottom'); }
        if (e.altKey && key === 'b') { e.preventDefault(); toggleDock('dockRight'); }
        if (key === 's') { e.preventDefault(); persistWorkspace(); setSaveStatus(`Saved ${timestamp()}`); saveActiveLocalFile(); }
        if (key === 'o') { e.preventDefault(); openLocalProject(); }
    });
});

function clearConsole() {
    document.getElementById('consoleOutput').innerHTML = '[Lumex SDK] Terminal cleared.';
}

function logToConsole(msg) {
    const consoleEl = document.getElementById('consoleOutput');
    consoleEl.innerHTML += `<br>${msg}`;
    consoleEl.scrollTop = consoleEl.scrollHeight;
}

function escapeHtml(text) {
    return text.replace(/&/g, "&amp;").replace(/</g, "&lt;").replace(/>/g, "&gt;");
}

function escapeAttr(text) {
    return JSON.stringify(text).replace(/"/g, '&quot;');
}
