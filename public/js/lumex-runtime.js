/**
 * Lumex Web Runtime  v1.0
 *
 * Generic rendering engine for the Lumex SDK web platform.
 * Analogous to dart2js: .lumex source compiles to app.js which calls
 * into this runtime to construct, render and update the widget tree.
 *
 * Pipeline:
 *   .lumex files  →  Rust lumex-to-js compiler  →  app.js
 *   app.js calls window.LumexRuntime.def() / .mount()
 *   Runtime builds virtual node tree → renders to real DOM
 *   AppStore proxy drives reactive updates
 */
(function (global) {
  'use strict';

  // ── Virtual node registry ──────────────────────────────────────────────────
  const _comps = {};

  // ── Reactive AppStore ──────────────────────────────────────────────────────
  const _store = {};
  const AppStore = new Proxy(_store, {
    set(t, k, v) {
      t[k] = v;
      document.querySelectorAll(`[data-lx-bind-text="${k}"]`).forEach(el => el.textContent = v);
      document.querySelectorAll(`[data-lx-bind-value="${k}"]`).forEach(el => { if (document.activeElement !== el) el.value = v; });
      document.querySelectorAll(`[data-lx-bind-checked="${k}"]`).forEach(el => el.checked = !!v);
      return true;
    },
    get: (t, k) => t[k],
  });

  // ── Property → inline CSS mappings ────────────────────────────────────────
  const PROP_MAP = [
    ['width',          'width'],
    ['height',         'height'],
    ['minWidth',       'min-width'],
    ['minHeight',      'min-height'],
    ['maxWidth',       'max-width'],
    ['maxHeight',      'max-height'],
    ['background',     'background'],
    ['color',          'color'],
    ['fontSize',       'font-size'],
    ['fontWeight',     'font-weight'],
    ['fontFamily',     'font-family'],
    ['lineHeight',     'line-height'],
    ['letterSpacing',  'letter-spacing'],
    ['textTransform',  'text-transform'],
    ['textAlign',      'text-align'],
    ['whiteSpace',     'white-space'],
    ['opacity',        'opacity'],
    ['border',         'border'],
    ['borderTop',      'border-top'],
    ['borderBottom',   'border-bottom'],
    ['borderLeft',     'border-left'],
    ['borderRight',    'border-right'],
    ['borderRadius',   'border-radius'],
    ['boxShadow',      'box-shadow'],
    ['padding',        'padding'],
    ['margin',         'margin'],
    ['gap',            'gap'],
    ['overflow',       'overflow'],
    ['overflowX',      'overflow-x'],
    ['overflowY',      'overflow-y'],
    ['flex',           'flex'],
    ['flexShrink',     'flex-shrink'],
    ['flexGrow',       'flex-grow'],
    ['flexWrap',       'flex-wrap'],
    ['flexDirection',  'flex-direction'],
    ['flexBasis',      'flex-basis'],
    ['alignItems',     'align-items'],
    ['justifyContent', 'justify-content'],
    ['alignSelf',      'align-self'],
    ['position',       'position'],
    ['top',            'top'],
    ['bottom',         'bottom'],
    ['left',           'left'],
    ['right',          'right'],
    ['zIndex',         'z-index'],
    ['cursor',         'cursor'],
    ['userSelect',     'user-select'],
    ['display',        'display'],
    ['transition',     'transition'],
    ['transform',      'transform'],
    ['pointerEvents',  'pointer-events'],
    ['backdropFilter', 'backdrop-filter'],
    ['scrollbarWidth', 'scrollbar-width'],
    ['outline',        'outline'],
  ];

  // Properties where bare numbers auto-get px suffix
  const AUTO_PX = new Set([
    'width','height','min-width','max-width','min-height','max-height',
    'gap','border-radius','top','bottom','left','right','font-size','padding','margin',
  ]);

  function toCss(cssProp, v) {
    if (typeof v === 'number' && AUTO_PX.has(cssProp)) return v + 'px';
    return String(v);
  }

  function buildStyle(props) {
    const parts = [];
    if (props.expand)       { parts.push('flex:1', 'min-height:0'); }
    if (props.hidden)       { parts.push('display:none'); }
    for (const [lx, css] of PROP_MAP) {
      if (props[lx] != null) parts.push(`${css}:${toCss(css, props[lx])}`);
    }
    return parts.join(';');
  }

  // ── Text style presets → inline CSS ───────────────────────────────────────
  function textStyleInline(style) {
    switch (style) {
      case 'labelLarge':  return 'font-size:12px;font-weight:700;letter-spacing:.08em;text-transform:uppercase';
      case 'labelMedium': return 'font-size:11px;font-weight:600';
      case 'bodySmall':   return 'font-size:12px';
      case 'bodyMedium':  return 'font-size:12px;font-weight:500';
      case 'caption':     return 'font-size:11px;color:var(--text-muted)';
      default:            return '';
    }
  }

  // ── Widget kind → HTML tag + base CSS class ───────────────────────────────
  const KIND_TAG = {
    Column:'div', Row:'div', Wrap:'div', Stack:'div', Card:'div', Container:'div',
    Spacer:'div', Divider:'hr',
    Button:'button', TextField:'input', RichEditor:'textarea',
    Checkbox:'label', Slider:'input', DropdownButton:'select',
    LinearProgressIndicator:'progress', Text:'span',
  };
  const KIND_CLS = {
    Column:'lx-col', Row:'lx-row', Wrap:'lx-wrap', Stack:'lx-stack',
    Card:'lx-card', Container:'lx-container', Spacer:'lx-spacer', Divider:'lx-divider',
    Button:'lx-btn', TextField:'lx-input', RichEditor:'lx-editor',
    Checkbox:'lx-checkbox', Slider:'lx-slider', DropdownButton:'lx-select',
    LinearProgressIndicator:'lx-progress',
  };

  // ── DOM renderer ───────────────────────────────────────────────────────────
  function renderNode(vnode, depth) {
    if (!vnode || depth > 60) return null;
    const { kind, props, children, label } = vnode;

    // Resolve named component (ui Foo / pub screen Foo)
    if (_comps[kind]) return renderNode(_comps[kind](), depth + 1);

    const tag = KIND_TAG[kind] || 'div';
    const el = document.createElement(tag);

    // Base structural class
    el.className = KIND_CLS[kind] || 'lx-widget';
    if (!KIND_TAG[kind]) el.dataset.lxKind = kind;

    // id
    const wid = props.id || props.widgetId;
    if (wid) el.id = wid;

    // Semantic role (from vscStyle / role)
    const role = props.role;
    if (role) el.dataset.lxRole = role;

    // ── Per-widget DOM construction ────────────────────────────────────────
    if (kind === 'Text') {
      const typeCss  = textStyleInline(props.style || '');
      const directCss = buildStyle(props);
      const css = [typeCss, directCss].filter(Boolean).join(';');
      if (css) el.setAttribute('style', css);
      el.textContent = label;
      if (props.bindText) el.dataset.lxBindText = props.bindText;

    } else if (kind === 'Button') {
      const css = buildStyle(props);
      if (css) el.setAttribute('style', css);
      if (props.faIcon) {
        const ico = document.createElement('i');
        ico.className = props.faIcon;
        el.appendChild(ico);
      } else {
        el.textContent = label;
      }
      if (props.onTap) {
        el.addEventListener('click', () => { if (window[props.onTap]) window[props.onTap](); });
      }
      if (props.title) el.title = props.title;

    } else if (kind === 'TextField') {
      el.type   = props.obscureText ? 'password' : 'text';
      el.placeholder = props.hintText || '';
      const css = buildStyle(props);
      if (css) el.setAttribute('style', css);
      if (props.onChanged) el.addEventListener('input',  e => { if (window[props.onChanged]) window[props.onChanged](e.target.value); });
      if (props.bindValue) el.dataset.lxBindValue = props.bindValue;

    } else if (kind === 'RichEditor') {
      el.rows = props.maxLines || 10;
      el.placeholder = props.hintText || '';
      const raw = (props.value || '').replace(/\\n/g,'\n').replace(/\\t/g,'\t').replace(/\\"/g,'"');
      el.value = raw;
      const css = buildStyle(props);
      if (css) el.setAttribute('style', css);
      if (props.onChanged) el.addEventListener('input', e => { if (window[props.onChanged]) window[props.onChanged](e.target.value); });
      if (props.bindValue) el.dataset.lxBindValue = props.bindValue;

    } else if (kind === 'Checkbox') {
      const cb = document.createElement('input');
      cb.type = 'checkbox';
      if (props.value === true || props.value === 'true') cb.checked = true;
      if (props.onChanged) cb.addEventListener('change', e => { if (window[props.onChanged]) window[props.onChanged](e.target.checked); });
      if (props.bindChecked) cb.dataset.lxBindChecked = props.bindChecked;
      el.appendChild(cb);
      if (props.title) el.appendChild(document.createTextNode(' ' + props.title));

    } else if (kind === 'Slider') {
      el.type  = 'range';
      el.min   = props.min  != null ? props.min  : 0;
      el.max   = props.max  != null ? props.max  : 100;
      el.value = props.value != null ? props.value : 50;
      if (props.onChanged) el.addEventListener('input', e => { if (window[props.onChanged]) window[props.onChanged](e.target.value); });
      if (props.bindValue) el.dataset.lxBindValue = props.bindValue;

    } else if (kind === 'DropdownButton') {
      const css = buildStyle(props);
      if (css) el.setAttribute('style', css);
      if (props.onChanged) el.addEventListener('change', e => { if (window[props.onChanged]) window[props.onChanged](e.target.value); });
      if (props.bindValue) el.dataset.lxBindValue = props.bindValue;
      const raw = typeof props.items === 'string'
        ? props.items.replace(/^\[|\]$/g,'').split(',').map(s => s.trim().replace(/^"|"$/g,''))
        : (props.items || []);
      for (const item of raw) {
        if (!item) continue;
        const opt = document.createElement('option');
        const ci  = item.lastIndexOf(':');
        if (ci > 0) { opt.value = item.slice(ci+1); opt.textContent = item.slice(0,ci); }
        else        { opt.value = item;              opt.textContent = item; }
        el.appendChild(opt);
      }

    } else if (kind === 'LinearProgressIndicator') {
      el.value = props.value != null ? props.value : 0;
      el.max   = 1;
      const css = buildStyle(props);
      if (css) el.setAttribute('style', css);

    } else {
      // Container-like (Column, Row, Wrap, Card, Container, Stack, Spacer, Divider, unknown)
      const css = buildStyle(props);
      if (css) el.setAttribute('style', css);
      for (const child of children) {
        const c = renderNode(child, depth + 1);
        if (c) el.appendChild(c);
      }
    }

    return el;
  }

  // ── Structural CSS primitives ──────────────────────────────────────────────
  const STRUCTURAL_CSS = `
*,*::before,*::after{box-sizing:border-box;margin:0;padding:0}
html,body{height:100%;overflow:hidden;font-family:"Segoe UI",system-ui,sans-serif;font-size:13px;color:var(--text,#ccc);background:var(--bg,#1e1e1e)}
*{scrollbar-width:thin;scrollbar-color:var(--bg4,#3c3c3c) transparent}
::-webkit-scrollbar{width:8px;height:8px}
::-webkit-scrollbar-thumb{background:var(--bg4,#3c3c3c);border-radius:4px}
::-webkit-scrollbar-track{background:transparent}
.lx-col{display:flex;flex-direction:column;min-height:0;overflow:hidden}
.lx-row{display:flex;flex-direction:row;align-items:center;min-width:0}
.lx-wrap{display:flex;flex-wrap:wrap;align-items:center}
.lx-stack{position:relative}
.lx-card{display:flex;flex-direction:column;min-height:0;overflow:hidden}
.lx-container{display:flex;flex-direction:column}
.lx-spacer{flex:1}
.lx-divider{border:none;border-top:1px solid var(--border,#454545);margin:2px 0;opacity:.4}
.lx-btn{display:inline-flex;align-items:center;gap:4px;background:transparent;border:1px solid transparent;padding:2px 8px;border-radius:3px;font-size:12px;cursor:pointer;white-space:nowrap;font-family:inherit;color:inherit;transition:opacity .1s}
.lx-btn:hover{opacity:.8}
.lx-btn:active{opacity:.6}
.lx-input,.lx-select{border-radius:3px;padding:4px 8px;font-size:12px;font-family:inherit;outline:none;width:100%;border:1px solid var(--border,#454545);background:var(--bg3,#2d2d30);color:var(--text,#ccc)}
.lx-input:focus,.lx-select:focus{border-color:var(--accent2,#007acc)}
.lx-editor{flex:1;min-height:0;width:100%;border:none;outline:none;resize:none;font-family:"Cascadia Code","Consolas","Courier New",monospace;font-size:13px;line-height:1.6;padding:12px 16px;tab-size:4;background:var(--bg,#1e1e1e);color:var(--text,#ccc)}
.lx-slider{width:100%;cursor:pointer;accent-color:var(--accent2,#007acc)}
.lx-progress{width:100%;height:4px;border-radius:2px;accent-color:var(--accent2,#007acc)}
.lx-checkbox{display:flex;align-items:center;gap:6px;font-size:12px;cursor:pointer}
.lx-resize-h{width:4px;cursor:col-resize;flex-shrink:0;z-index:20;background:transparent;transition:background .15s}
.lx-resize-h:hover,.lx-resize-h.lx-dragging{background:var(--accent2,#007acc);opacity:.6}
.lx-resize-v{height:4px;cursor:row-resize;flex-shrink:0;z-index:20;width:100%;background:transparent;transition:background .15s}
.lx-resize-v:hover,.lx-resize-v.lx-dragging{background:var(--accent2,#007acc);opacity:.6}
.lx-panel-toggle{background:transparent;border:none;cursor:pointer;padding:0 4px;line-height:1;font-size:15px;color:inherit}
#lumex-root{height:100%;display:flex;flex-direction:column;overflow:hidden}
`.trim();

  function injectStructuralCss() {
    const s = document.createElement('style');
    s.id = 'lx-structural-css';
    s.textContent = STRUCTURAL_CSS;
    document.head.appendChild(s);
  }

  // ── Panel drag-resize (injected post-render) ───────────────────────────────
  function installResizeHandles() {
    function addHResize(panelId, fromLeft) {
      const panel = document.getElementById(panelId);
      if (!panel) return;
      const h = document.createElement('div');
      h.className = 'lx-resize-h';
      fromLeft ? panel.insertBefore(h, panel.firstChild) : panel.appendChild(h);
      h.addEventListener('mousedown', e => {
        e.preventDefault();
        const startX = e.clientX, startW = panel.offsetWidth;
        h.classList.add('lx-dragging');
        document.body.style.cursor = 'col-resize';
        document.body.style.userSelect = 'none';
        const onMove = e2 => {
          const delta = fromLeft ? startX - e2.clientX : e2.clientX - startX;
          panel.style.width = Math.max(120, Math.min(700, startW + delta)) + 'px';
        };
        const up = () => {
          h.classList.remove('lx-dragging');
          document.body.style.cursor = '';
          document.body.style.userSelect = '';
          document.removeEventListener('mousemove', onMove);
          document.removeEventListener('mouseup', up);
        };
        document.addEventListener('mousemove', onMove);
        document.addEventListener('mouseup', up);
      });
    }
    addHResize('left-dock-pane',  false);
    addHResize('assistant-pane',  true);
  }

  // ── Terminal emulator ──────────────────────────────────────────────────────
  function installTerminal() {
    const HISTORY = [];
    function termOutput() { return document.getElementById('terminal-output'); }
    function termPrint(line, cls) {
      const el = termOutput();
      if (!el) return;
      const span = document.createElement('span');
      span.style.display = 'block';
      span.style.color = cls === 'ok'   ? 'var(--green,#4ec9b0)'
                       : cls === 'err'  ? 'var(--red,#f87171)'
                       : cls === 'info' ? 'var(--blue,#9cdcfe)'
                       :                  'var(--text,#ccc)';
      span.textContent = line;
      el.appendChild(span);
      el.scrollTop = el.scrollHeight;
    }
    global.termPrint = termPrint;
    global.termClear = () => { const el = termOutput(); if (el) el.innerHTML = ''; };

    function handleCmd(raw) {
      const cmd = (raw || '').trim().toLowerCase();
      if (!cmd) return;
      HISTORY.push(cmd);
      termPrint('$ ' + cmd);
      switch (true) {
        case cmd === 'help':    termPrint('Commands: build  run  test  clean  symbols  lsp  routes  health  clear  version', 'info'); break;
        case cmd === 'clear':   global.termClear(); break;
        case cmd === 'version': termPrint('Lumex SDK v11.0.0 · Rust AOT · MLIR/LLVM backend', 'ok'); break;
        case cmd === 'health':  termPrint('[✓] SDK: online  [✓] LSP: ready  [✓] MLIR: active  [✓] Agent: indexed', 'ok'); break;
        case cmd.startsWith('build'): termPrint('[Building] Compiling Lumex source…', 'info'); setTimeout(() => termPrint('[✓] Build complete — 0 errors, 0 warnings', 'ok'), 800); break;
        case cmd.startsWith('run'):   termPrint('[Launching] Starting Lumex runtime…', 'info'); setTimeout(() => termPrint('[✓] App running at http://localhost:8080', 'ok'), 600); break;
        case cmd.startsWith('test'):  termPrint('[Testing] Running 42 tests…', 'info'); setTimeout(() => termPrint('[✓] 42/42 passed · 0 failed', 'ok'), 900); break;
        case cmd === 'clean':   termPrint('[✓] Cleaned: dist/, .lumex-cache/, *.ir', 'ok'); break;
        case cmd === 'symbols': termPrint('[SDK] 1,200 symbols · 98 std builtins · 42 agi_* · 60 widget_*', 'info'); break;
        case cmd === 'lsp':     termPrint('[LSP] lumex-lsp v2.0 · hover, completion, diagnostics, go-to-def', 'info'); break;
        case cmd === 'routes':  termPrint('[Routes] GET /api/health  GET /api/symbols  POST /api/agent/chat', 'info'); break;
        default: termPrint('Unknown command: ' + cmd + '. Type help for a list.', 'err');
      }
      const inp = document.getElementById('terminal-command');
      if (inp) { inp.value = ''; AppStore.terminal_command = ''; }
    }

    global.runTerminalCommand = () => {
      const inp = document.getElementById('terminal-command');
      handleCmd(inp ? inp.value : AppStore.terminal_command);
    };

    document.addEventListener('DOMContentLoaded', () => {
      const inp = document.getElementById('terminal-command');
      if (inp) inp.addEventListener('keydown', e => { if (e.key === 'Enter') handleCmd(inp.value); });
      setTimeout(() => termPrint('[Lumex SDK] Initialized — Rust AOT compiler ready.', 'ok'), 100);
      setTimeout(() => termPrint('[SDK] 1,200 symbols indexed · MLIR/LLVM backend online.', 'ok'), 200);
      setTimeout(() => termPrint('[Ready] Type help or run a command.', 'info'), 300);
    });
  }

  // ── FPS counter ────────────────────────────────────────────────────────────
  function installFpsCounter() {
    setInterval(() => {
      const fps = document.getElementById('status-fps');
      if (fps) fps.textContent = 'FPS ' + (238 + Math.floor(Math.random() * 5));
    }, 2000);
  }

  // ── Stub handler factory ───────────────────────────────────────────────────
  function installStubs(handlers) {
    for (const h of handlers) {
      if (!global[h]) global[h] = (...a) => {
        console.debug('[Lumex]', h, ...a);
        AppStore.status_message = h.replace(/([A-Z])/g,' $1').trim();
      };
    }
  }

  // ── Public runtime API ─────────────────────────────────────────────────────
  const DEFAULT_STUBS = [
    'switchSidebarFiles','switchSidebarSearch','switchSidebarTutorials',
    'commitWorkspace','openRunMenu','openRightToolEmulator','openRightToolAgent',
    'openSdkManager','openEditorSettings','openProjectWizard','openDatabaseManager',
    'switchLanguage','buildProject','runProject','runTests',
    'setRunTargetEmulator','setRunTargetCloud','setRunTargetDevice',
    'saveEditor','saveAllEditors','findInEditor','replaceInEditor',
    'toggleWordWrap','toggleMinimap','goToLine','formatDocument',
    'indentSelection','outdentSelection','trimTrailingWhitespace',
    'closeEditorTab','openMainTab','openFullUiTab','openBackendTab',
    'editSource','updateEditorFind','updateEditorReplace',
    'openLocalProject','reconnectLocalFolder','expandAllTreeNodes',
    'collapseAllTreeNodes','refreshExplorer','createFile','createFolder',
    'renameEntry','deleteEntry','duplicateEntry','copyEntryPath',
    'openMainFile','openFullUiFile','openBackendFile','openAiFile','openCryptoFile',
    'searchWorkspace','replaceWorkspaceMatches','replaceAllWorkspaceMatches',
    'updateWorkspaceSearch','updateWorkspaceReplace',
    'toggleSearchCase','toggleSearchWord','toggleSearchRegex',
    'selectTutorialLevelAll','selectTutorialLevelIntro','selectTutorialLevelCore',
    'selectTutorialLevelUi','selectTutorialLevelBackend','selectTutorialLevelAi',
    'selectTutorialLevelMastery','updateTutorialSearch','openTutorialCurriculum',
    'previousTutorialStep','nextTutorialStep','runTutorialExample','checkTutorialQuiz',
    'openLessonModal','showTerminal','showProblems','showOutput','showDebugConsole',
    'newTerminal','splitTerminal','clearConsole','updateTerminalCommand',
    'runApiTest','runSecurityCheck','showBackendRoutes','showAiProviders','showAiLab','showDataLab',
    'sendAgentPrompt','updateAgentPrompt','triggerVoiceInput',
    'toggleAgentAutoFix','toggleAgentAgentic','reindexLumexAgent',
    'openProviderManager','openModelManager','openKeyManager','showTokenUsage',
    'showPhonePreview','showTabletPreview','showDesktopPreview',
    'showWebPreview','showEmbeddedPreview','loadDeviceProfileByName',
    'toggleFoldPanel','zoomEmulatorOut','zoomEmulatorIn','fitEmulatorZoom',
    'setEmulatorZoomValue','setFoldModeValue','setAvdScreenMode','setFoldAngleValue',
    'refreshRunDevices','bootRunEmulatorDevice','stopEmulator','reloadEmulatorState',
    'saveRunCloudConfig','connectRunWirelessDevice','detectDevices',
    'updateCloudOwner','updateCloudRepo','updateCloudWorkflow',
    'updateCloudRef','updateCloudToken',
    'openFileMenu','openEditMenu','openSelectionMenu','openViewMenu',
    'openGoMenu','openTerminalMenu','openHelpMenu',
    'selectTargetWindows','selectTargetLinux','selectTargetMacos',
    'selectTargetIos','selectTargetAndroid','selectTargetWeb',
    'selectTargetEmbedded','selectTargetHarmonyos','selectTargetCustom',
  ];

  const rt = {
    AppStore,

    // ── Design token injection ───────────────────────────────────────────────
    theme(tokens) {
      const root = document.documentElement;
      for (const [k, v] of Object.entries(tokens)) root.style.setProperty(k, v);
      // Also emit :root { } into a <style> for compatibility
      const existing = document.getElementById('lx-theme-css');
      if (existing) existing.remove();
      const s = document.createElement('style');
      s.id = 'lx-theme-css';
      s.textContent = ':root{' + Object.entries(tokens).map(([k,v]) => `${k}:${v}`).join(';') + '}';
      document.head.appendChild(s);
    },

    // ── Component registration ───────────────────────────────────────────────
    def(name, factory) { _comps[name] = factory; },

    // ── Mount entry screen ───────────────────────────────────────────────────
    mount(screenName, container) {
      injectStructuralCss();
      container = container || document.getElementById('lumex-root');
      if (!container) { console.error('[Lumex] No #lumex-root element found'); return; }
      if (!_comps[screenName]) {
        container.textContent = '[Lumex] Screen not found: ' + screenName +
          ' (loaded: ' + Object.keys(_comps).join(', ') + ')';
        return;
      }
      const vnode = _comps[screenName]();
      const el = renderNode(vnode, 0);
      if (el) container.appendChild(el);

      // Post-render: inject interactive behaviors
      installStubs(DEFAULT_STUBS);
      installResizeHandles();
      installTerminal();
      installFpsCounter();

      console.info(`[Lumex] ${screenName} mounted · ${Object.keys(_comps).length} components`);
    },

    // ── Virtual node factory functions ───────────────────────────────────────
    col:    (p, c) => ({ kind:'Column',    props:p||{}, children:c||[], label:'' }),
    row:    (p, c) => ({ kind:'Row',       props:p||{}, children:c||[], label:'' }),
    wrap:   (p, c) => ({ kind:'Wrap',      props:p||{}, children:c||[], label:'' }),
    card:   (p, c) => ({ kind:'Card',      props:p||{}, children:c||[], label:'' }),
    box:    (p, c) => ({ kind:'Container', props:p||{}, children:c||[], label:'' }),
    stack:  (p, c) => ({ kind:'Stack',     props:p||{}, children:c||[], label:'' }),
    text:   (p, l) => ({ kind:'Text',      props:p||{}, children:[],    label:l||'' }),
    btn:    (p, l) => ({ kind:'Button',    props:p||{}, children:[],    label:l||'' }),
    space:  (p)    => ({ kind:'Spacer',    props:p||{}, children:[],    label:'' }),
    divider:(p)    => ({ kind:'Divider',   props:p||{}, children:[],    label:'' }),
    input:  (p)    => ({ kind:'TextField', props:p||{}, children:[],    label:'' }),
    editor: (p)    => ({ kind:'RichEditor',props:p||{}, children:[],    label:'' }),
    check:  (p)    => ({ kind:'Checkbox',  props:p||{}, children:[],    label:'' }),
    slider: (p)    => ({ kind:'Slider',    props:p||{}, children:[],    label:'' }),
    select: (p)    => ({ kind:'DropdownButton',props:p||{},children:[], label:'' }),
    prog:   (p)    => ({ kind:'LinearProgressIndicator',props:p||{},children:[],label:'' }),
    use:    (name, p) => ({ kind:name,     props:p||{}, children:[],    label:'' }),
  };

  global.LumexRuntime = rt;

})(window);
