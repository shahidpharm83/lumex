/// Lumex Web Runtime — embedded inside the SDK, emitted at `lumex build --web`
/// This constant is the entire dynamic rendering engine. No external file needed.
pub const LUMEX_RUNTIME_JS: &str = r#"
/**
 * Lumex Web Runtime v2.0 — Embedded SDK Runtime
 * Platform-adaptive, responsive, fold-aware rendering engine.
 * Covers all 677 widget kinds across Android/iOS/macOS/Windows/Linux/HarmonyOS/Embedded/Web.
 */
(function(global) {
'use strict';

// ─────────────────────────────────────────────────────────────────────────────
// 1. Platform Detection
// ─────────────────────────────────────────────────────────────────────────────
var ua = navigator.userAgent || '';
var PLATFORM = (function() {
  if (/HarmonyOS|HUAWEI/i.test(ua)) return 'harmonyos';
  if (/Android/i.test(ua)) return 'android';
  if (/iPhone|iPad|iPod/i.test(ua)) return 'ios';
  if (/Macintosh.*Mac OS X/i.test(ua) && !('ontouchend' in document)) return 'macos';
  if (/Windows/i.test(ua)) return 'windows';
  if (/Linux/i.test(ua)) return 'linux';
  return 'web';
})();

var IS_MOBILE = PLATFORM === 'android' || PLATFORM === 'ios' || PLATFORM === 'harmonyos';
var IS_DESKTOP = PLATFORM === 'windows' || PLATFORM === 'macos' || PLATFORM === 'linux';

// ─────────────────────────────────────────────────────────────────────────────
// 2. Responsive Breakpoints (Material You / Adaptive)
// ─────────────────────────────────────────────────────────────────────────────
function getWindowClass() {
  var w = window.innerWidth;
  if (w < 600) return 'compact';
  if (w < 1200) return 'medium';
  return 'expanded';
}

var _windowClass = getWindowClass();
window.addEventListener('resize', function() {
  var nc = getWindowClass();
  if (nc !== _windowClass) {
    _windowClass = nc;
    document.documentElement.setAttribute('data-window-class', nc);
    _rerenderFoldAware();
  }
});

// ─────────────────────────────────────────────────────────────────────────────
// 3. Design Tokens
// ─────────────────────────────────────────────────────────────────────────────
var PLATFORM_TOKENS = {
  android: {
    '--lx-primary': '#6750A4', '--lx-on-primary': '#fff',
    '--lx-secondary': '#625B71', '--lx-surface': '#FFFBFE',
    '--lx-bg': '#F6F2FA', '--lx-bg2': '#ECE6F0', '--lx-bg3': '#E2D9EA',
    '--lx-bg4': '#D0C4E0', '--lx-text': '#1C1B1F', '--lx-text-muted': '#79747E',
    '--lx-border': '#CAC4D0', '--lx-accent2': '#6750A4',
    '--lx-green': '#386A20', '--lx-radius': '12px', '--lx-font': "'Google Sans', Roboto, sans-serif",
  },
  ios: {
    '--lx-primary': '#007AFF', '--lx-on-primary': '#fff',
    '--lx-secondary': '#5856D6', '--lx-surface': '#F2F2F7',
    '--lx-bg': '#fff', '--lx-bg2': '#F2F2F7', '--lx-bg3': '#E5E5EA',
    '--lx-bg4': '#D1D1D6', '--lx-text': '#000', '--lx-text-muted': '#6e6e73',
    '--lx-border': '#C6C6C8', '--lx-accent2': '#007AFF',
    '--lx-green': '#34C759', '--lx-radius': '10px', '--lx-font': "-apple-system, 'SF Pro Display', sans-serif",
  },
  macos: {
    '--lx-primary': '#007AFF', '--lx-on-primary': '#fff',
    '--lx-secondary': '#5856D6', '--lx-surface': '#ECECEC',
    '--lx-bg': '#fff', '--lx-bg2': '#F5F5F7', '--lx-bg3': '#E8E8ED',
    '--lx-bg4': '#D2D2D7', '--lx-text': '#1d1d1f', '--lx-text-muted': '#6e6e73',
    '--lx-border': '#d2d2d7', '--lx-accent2': '#007AFF',
    '--lx-green': '#34C759', '--lx-radius': '8px', '--lx-font': "-apple-system, 'SF Pro Text', sans-serif",
  },
  windows: {
    '--lx-primary': '#0078D4', '--lx-on-primary': '#fff',
    '--lx-secondary': '#005A9E', '--lx-surface': '#F3F3F3',
    '--lx-bg': '#fff', '--lx-bg2': '#F9F9F9', '--lx-bg3': '#EFEFEF',
    '--lx-bg4': '#E0E0E0', '--lx-text': '#000', '--lx-text-muted': '#767676',
    '--lx-border': '#d6d6d6', '--lx-accent2': '#0078D4',
    '--lx-green': '#107C10', '--lx-radius': '4px', '--lx-font': "'Segoe UI Variable', 'Segoe UI', sans-serif",
  },
  linux: {
    '--lx-primary': '#3584E4', '--lx-on-primary': '#fff',
    '--lx-secondary': '#2062A4', '--lx-surface': '#FAFAFA',
    '--lx-bg': '#fff', '--lx-bg2': '#F6F5F4', '--lx-bg3': '#EDECEB',
    '--lx-bg4': '#DEDDDA', '--lx-text': '#2E3436', '--lx-text-muted': '#5D6368',
    '--lx-border': '#C8C6C4', '--lx-accent2': '#3584E4',
    '--lx-green': '#26A269', '--lx-radius': '6px', '--lx-font': "'Inter', 'Noto Sans', sans-serif",
  },
  harmonyos: {
    '--lx-primary': '#D44000', '--lx-on-primary': '#fff',
    '--lx-secondary': '#B23600', '--lx-surface': '#F5F5F5',
    '--lx-bg': '#fff', '--lx-bg2': '#F7F7F7', '--lx-bg3': '#EEEEEE',
    '--lx-bg4': '#E0E0E0', '--lx-text': '#191919', '--lx-text-muted': '#666',
    '--lx-border': '#DDD', '--lx-accent2': '#D44000',
    '--lx-green': '#00A870', '--lx-radius': '8px', '--lx-font': "'HarmonyOS Sans', 'PingFang SC', sans-serif",
  },
  web: {
    '--lx-primary': '#6750A4', '--lx-on-primary': '#fff',
    '--lx-secondary': '#625B71', '--lx-surface': '#FFFBFE',
    '--lx-bg': '#0d1117', '--lx-bg2': '#161b22', '--lx-bg3': '#21262d',
    '--lx-bg4': '#30363d', '--lx-text': '#e6edf3', '--lx-text-muted': '#8b949e',
    '--lx-border': '#30363d', '--lx-accent2': '#58a6ff',
    '--lx-green': '#3fb950', '--lx-radius': '8px', '--lx-font': "'Inter', system-ui, sans-serif",
  },
};

function applyTokens(tok) {
  var r = document.documentElement.style;
  for (var k in tok) r.setProperty(k, tok[k]);
}
applyTokens(PLATFORM_TOKENS[PLATFORM] || PLATFORM_TOKENS.web);

// ─────────────────────────────────────────────────────────────────────────────
// 4. Structural CSS
// ─────────────────────────────────────────────────────────────────────────────
var STRUCTURAL_CSS = `
*,*::before,*::after{box-sizing:border-box;margin:0;padding:0}
html,body{height:100%;font-family:-apple-system,BlinkMacSystemFont,"Segoe UI",system-ui,sans-serif;font-size:12px;line-height:1.5;color:var(--text,var(--lx-text,#cccccc));background:var(--bg,var(--lx-bg,#1e1e1e));overflow:hidden}
*{font-family:inherit;font-size:inherit;line-height:inherit;box-sizing:border-box}
input,select,textarea,button{font-family:inherit;font-size:12px}
.material-icons,.material-icons-outlined,.material-icons-round,.material-icons-sharp{font-family:"Material Icons","Material Icons Outlined","Material Icons Round","Material Icons Sharp"!important;font-size:16px;line-height:1;display:inline-flex;align-items:center;user-select:none;vertical-align:middle;flex-shrink:0}
#activity-bar .material-icons{font-size:20px}
#ide-menu-bar .material-icons,#editor-tabs .material-icons{font-size:14px}
#ide-status-bar .material-icons{font-size:13px}
.lx-rich-editor,textarea,code,pre{font-family:"Cascadia Code","Fira Code","Consolas","Menlo",monospace;font-size:12px}
#lumex-root{display:flex;flex-direction:column;width:100%;height:100%;overflow:hidden}
.lx-col{display:flex;flex-direction:column}
.lx-row{display:flex;flex-direction:row;align-items:stretch}
.lx-wrap{display:flex;flex-wrap:wrap;align-items:center}
.lx-stack{position:relative}
.lx-stack>*{position:absolute;top:0;left:0}
.lx-card{background:var(--bg2,var(--lx-bg2,#252526));border-radius:4px;overflow:hidden}
.lx-container{position:relative}
.lx-spacer{flex:1 1 auto}
.lx-divider-h{width:100%;height:1px;background:var(--border,var(--lx-border,#454545));flex-shrink:0}
.lx-divider-v{width:1px;height:100%;background:var(--border,var(--lx-border,#454545));flex-shrink:0}
.lx-btn{display:inline-flex;align-items:center;justify-content:center;gap:4px;padding:4px 10px;background:var(--bg3,var(--lx-bg3,#2d2d30));border:1px solid var(--border,var(--lx-border,#454545));border-radius:3px;color:var(--text,var(--lx-text,#cccccc));font-size:12px;cursor:pointer;user-select:none;white-space:nowrap;transition:opacity .15s}
.lx-btn:hover{background:var(--bg4,var(--lx-bg4,#3c3c3c))}
.lx-btn:active{opacity:.8}
.lx-text{display:inline}
.lx-input,.lx-textfield{width:100%;background:var(--bg3,var(--lx-bg3,#2d2d30));border:1px solid var(--border,var(--lx-border,#454545));border-radius:3px;color:var(--text,var(--lx-text,#cccccc));padding:4px 8px;font-size:12px;font-family:inherit;outline:none}
.lx-input:focus,.lx-textfield:focus{border-color:var(--accent2,var(--lx-primary,#007acc))}
.lx-select,.lx-dropdown-btn{background:var(--bg3,var(--lx-bg3,#2d2d30));border:1px solid var(--border,var(--lx-border,#454545));border-radius:3px;color:var(--text,var(--lx-text,#cccccc));padding:3px 6px;font-size:12px;cursor:pointer;outline:none}
.lx-rich-editor{width:100%;height:100%;flex:1;background:var(--bg,var(--lx-bg,#1e1e1e));border:none;color:var(--text,var(--lx-text,#cccccc));padding:8px 12px;font-size:13px;font-family:monospace;resize:none;outline:none;overflow:auto}
.lx-slider{width:100%;accent-color:var(--accent2,var(--lx-primary,#007acc))}
.lx-progress{width:100%;height:4px;background:var(--bg3,var(--lx-bg3,#2d2d30));border-radius:2px;overflow:hidden}
.lx-progress-bar{height:100%;background:var(--accent2,var(--lx-primary,#007acc));transition:width .3s}
.lx-checkbox{display:inline-flex;align-items:center;gap:6px;cursor:pointer;user-select:none;font-size:12px}
.lx-checkbox input{accent-color:var(--accent2,var(--lx-primary,#007acc))}
.lx-radio{display:inline-flex;align-items:center;gap:6px;cursor:pointer;user-select:none;font-size:12px}
.lx-radio input{accent-color:var(--accent2,var(--lx-primary,#007acc))}
.lx-switch{position:relative;display:inline-flex;align-items:center;width:44px;height:24px;cursor:pointer}
.lx-switch input{opacity:0;width:0;height:0}
.lx-switch-track{position:absolute;inset:0;background:var(--lx-bg4);border-radius:12px;transition:.2s}
.lx-switch input:checked+.lx-switch-track{background:var(--lx-primary)}
.lx-switch-thumb{position:absolute;left:3px;top:3px;width:18px;height:18px;background:#fff;border-radius:50%;transition:.2s}
.lx-switch input:checked~.lx-switch-thumb{left:23px}
.lx-img{display:block;object-fit:cover}
.lx-icon{display:inline-flex;align-items:center;justify-content:center;font-size:20px}
.lx-list{display:flex;flex-direction:column;overflow-y:auto}
.lx-list-item{display:flex;align-items:center;padding:10px 12px;cursor:pointer;border-bottom:1px solid var(--lx-border)}
.lx-list-item:hover{background:var(--lx-bg3)}
.lx-grid{display:grid;gap:8px}
.lx-tab-bar{display:flex;flex-direction:row;border-bottom:1px solid var(--lx-border)}
.lx-tab{padding:10px 16px;cursor:pointer;border-bottom:2px solid transparent;font-size:14px}
.lx-tab.active{border-bottom-color:var(--lx-primary);color:var(--lx-primary)}
.lx-drawer{position:fixed;top:0;left:0;height:100%;background:var(--lx-bg2);z-index:200;transition:transform .25s;transform:translateX(-100%)}
.lx-drawer.open{transform:translateX(0)}
.lx-modal{position:fixed;inset:0;background:rgba(0,0,0,.5);display:flex;align-items:center;justify-content:center;z-index:300}
.lx-dialog{background:var(--lx-bg2);border-radius:var(--lx-radius,8px);padding:24px;min-width:320px;max-width:90vw}
.lx-snack{position:fixed;bottom:24px;left:50%;transform:translateX(-50%);background:var(--lx-bg4);color:var(--lx-text);padding:12px 20px;border-radius:var(--lx-radius,8px);z-index:400;font-size:14px}
.lx-tooltip{position:absolute;background:var(--lx-bg4);color:var(--lx-text);padding:4px 8px;border-radius:4px;font-size:12px;white-space:nowrap;z-index:500}
.lx-chip{display:inline-flex;align-items:center;gap:4px;padding:4px 12px;background:var(--lx-bg3);border:1px solid var(--lx-border);border-radius:16px;font-size:13px;cursor:pointer}
.lx-badge{display:inline-flex;align-items:center;justify-content:center;min-width:18px;height:18px;padding:0 5px;background:var(--lx-primary);color:var(--lx-on-primary);border-radius:9px;font-size:11px;font-weight:700}
.lx-avatar{display:inline-flex;align-items:center;justify-content:center;width:40px;height:40px;border-radius:50%;background:var(--lx-bg3);overflow:hidden;font-size:16px;font-weight:600}
.lx-fab{display:flex;align-items:center;justify-content:center;width:56px;height:56px;border-radius:50%;background:var(--lx-primary);color:var(--lx-on-primary);cursor:pointer;box-shadow:0 4px 12px rgba(0,0,0,.3);font-size:24px}
.lx-appbar{display:flex;align-items:center;padding:0 16px;height:56px;background:var(--lx-bg2);border-bottom:1px solid var(--lx-border);flex-shrink:0;gap:8px}
.lx-bottombar{display:flex;align-items:center;justify-content:space-around;height:56px;background:var(--lx-bg2);border-top:1px solid var(--lx-border);flex-shrink:0}
.lx-scaffold{display:flex;flex-direction:column;width:100%;height:100%;overflow:hidden}
.lx-body{flex:1;overflow:auto}
.lx-sidebar{background:var(--lx-bg2);border-right:1px solid var(--lx-border);overflow-y:auto}
.lx-expand{flex:1 1 auto;min-width:0;min-height:0}
.lx-scroll{overflow:auto}
.lx-scroll-x{overflow-x:auto;overflow-y:hidden}
.lx-scroll-y{overflow-y:auto;overflow-x:hidden}
.lx-page{width:100%;height:100%;flex-shrink:0}
.lx-hero{position:relative;overflow:hidden}
.lx-banner{display:flex;align-items:center;padding:12px 16px;gap:12px;background:var(--lx-bg3)}
.lx-tooltip-wrap{position:relative;display:inline-flex}
.lx-resize-handle{position:absolute;bottom:0;right:0;width:12px;height:12px;cursor:se-resize;background:linear-gradient(135deg,transparent 50%,var(--lx-border) 50%)}
.lx-fold-pane{flex:1;overflow:hidden;position:relative}
.lx-dual-fold{display:flex;flex-direction:row;width:100%;height:100%}
.lx-triple-fold{display:flex;flex-direction:row;width:100%;height:100%}
.lx-hinge{width:1px;background:var(--lx-border)}
.lx-terminal{background:#0d1117;color:#e6edf3;font-family:monospace;font-size:12px;padding:8px;overflow-y:auto;white-space:pre-wrap}
.lx-fps{font-size:11px;color:var(--lx-text-muted);padding:2px 6px}
[data-window-class=compact] .lx-hide-compact{display:none!important}
[data-window-class=medium] .lx-hide-medium{display:none!important}
[data-window-class=expanded] .lx-hide-expanded{display:none!important}
.lx-rich-editor{width:100%;min-height:200px;background:var(--lx-bg3);border:1px solid var(--lx-border);border-radius:var(--lx-radius);color:var(--lx-text);padding:12px;font-size:13px;font-family:monospace;white-space:pre-wrap;outline:none;overflow:auto}
.lx-dropdown-btn{display:inline-flex;align-items:center;gap:6px;padding:6px 12px;background:var(--lx-bg3);border:1px solid var(--lx-border);border-radius:var(--lx-radius);color:var(--lx-text);font-size:13px;cursor:pointer}
.lx-linear-progress{width:100%;height:4px;background:var(--lx-bg3);border-radius:2px;overflow:hidden;position:relative}
.lx-linear-progress-bar{height:100%;background:var(--lx-primary);border-radius:2px;transition:width .3s}
.lx-circular-progress{display:inline-flex;align-items:center;justify-content:center}
.lx-nav-rail{display:flex;flex-direction:column;align-items:center;padding:8px 0;background:var(--lx-bg2);border-right:1px solid var(--lx-border);width:72px}
.lx-nav-rail-item{display:flex;flex-direction:column;align-items:center;padding:8px;cursor:pointer;border-radius:var(--lx-radius);font-size:11px;gap:4px;width:100%}
.lx-nav-rail-item:hover{background:var(--lx-bg3)}
.lx-nav-drawer{width:280px}
.lx-search-bar{display:flex;align-items:center;background:var(--lx-bg3);border:1px solid var(--lx-border);border-radius:24px;padding:8px 16px;gap:8px;width:100%}
.lx-date-picker,.lx-time-picker,.lx-date-range-picker{background:var(--lx-bg2);border:1px solid var(--lx-border);border-radius:var(--lx-radius);padding:16px}
.lx-color-picker{display:flex;flex-direction:column;gap:8px}
.lx-stepper{display:flex;align-items:center;gap:0}
.lx-stepper-step{flex:1;text-align:center;padding:8px;position:relative;font-size:12px}
.lx-rating{display:inline-flex;gap:4px;cursor:pointer}
.lx-rating-star{font-size:24px;color:var(--lx-border)}
.lx-rating-star.filled{color:#FFB300}
.lx-data-table{width:100%;border-collapse:collapse}
.lx-data-table th,.lx-data-table td{padding:12px;text-align:left;border-bottom:1px solid var(--lx-border);font-size:13px}
.lx-data-table th{font-weight:600;background:var(--lx-bg3)}
.lx-chart-container{position:relative;width:100%;background:var(--lx-bg2);border-radius:var(--lx-radius);padding:16px}
.lx-map-view{background:var(--lx-bg3);border-radius:var(--lx-radius);overflow:hidden;position:relative}
.lx-webview{border:none;width:100%;height:100%}
.lx-video-player{width:100%;background:#000;border-radius:var(--lx-radius);overflow:hidden}
.lx-audio-player{display:flex;align-items:center;gap:8px;padding:8px;background:var(--lx-bg3);border-radius:var(--lx-radius)}
.lx-camera{background:#000;border-radius:var(--lx-radius);overflow:hidden;position:relative}
.lx-qr-scanner{background:#000;border-radius:var(--lx-radius);overflow:hidden;position:relative;display:flex;align-items:center;justify-content:center}
.lx-biometric{display:flex;flex-direction:column;align-items:center;gap:12px;padding:24px}
.lx-nfc{display:flex;flex-direction:column;align-items:center;gap:8px}
.lx-ble{display:flex;flex-direction:column;gap:4px}
.lx-barcode{background:#fff;padding:8px;border-radius:4px;display:inline-block}
.lx-sign-pad{background:#fff;border:1px solid var(--lx-border);border-radius:var(--lx-radius);cursor:crosshair}
.lx-code-block{background:var(--lx-bg4);border:1px solid var(--lx-border);border-radius:var(--lx-radius);padding:12px;font-family:monospace;font-size:12px;overflow-x:auto;white-space:pre}
.lx-markdown{line-height:1.6}
.lx-markdown h1,.lx-markdown h2,.lx-markdown h3{margin:.5em 0}
.lx-markdown p{margin:.5em 0}
.lx-markdown code{background:var(--lx-bg4);padding:2px 4px;border-radius:3px;font-family:monospace;font-size:.9em}
.lx-sparkline{display:inline-block}
.lx-gauge{position:relative;display:inline-flex;align-items:center;justify-content:center}
.lx-animated-container{position:relative}
.lx-parallax{overflow:hidden;position:relative}
.lx-glass{backdrop-filter:blur(12px);background:rgba(255,255,255,.1);border:1px solid rgba(255,255,255,.2)}
.lx-neumorphism{background:var(--lx-bg);box-shadow:4px 4px 10px rgba(0,0,0,.2),-4px -4px 10px rgba(255,255,255,.05)}
`;

var style = document.createElement('style');
style.textContent = STRUCTURAL_CSS;
document.head.appendChild(style);

// ─────────────────────────────────────────────────────────────────────────────
// 5. AppStore — Reactive Proxy
// ─────────────────────────────────────────────────────────────────────────────
var _store = {};
var _bindings = { text: {}, value: {}, checked: {}, style: {}, class: {}, attr: {} };

var AppStore = new Proxy(_store, {
  set: function(target, key, val) {
    target[key] = val;
    _flushBindings(key, val);
    return true;
  },
  get: function(target, key) { return target[key]; }
});

function _flushBindings(key, val) {
  (_bindings.text[key] || []).forEach(function(el) { el.textContent = String(val == null ? '' : val); });
  (_bindings.value[key] || []).forEach(function(el) { el.value = val; });
  (_bindings.checked[key] || []).forEach(function(el) { el.checked = !!val; });
  (_bindings.style[key] || []).forEach(function(pair) { pair[0].style[pair[1]] = val; });
  (_bindings.class[key] || []).forEach(function(pair) {
    pair[0].classList.toggle(pair[2], !!val);
  });
}

function _bindText(key, el) { (_bindings.text[key] = _bindings.text[key] || []).push(el); }
function _bindValue(key, el) { (_bindings.value[key] = _bindings.value[key] || []).push(el); }
function _bindChecked(key, el) { (_bindings.checked[key] = _bindings.checked[key] || []).push(el); }

global.AppStore = AppStore;

// ─────────────────────────────────────────────────────────────────────────────
// 6. CSS Property Map
// ─────────────────────────────────────────────────────────────────────────────
var PROP_MAP = {
  background:'background', bg:'background', backgroundColor:'background-color',
  color:'color', width:'width', height:'height', minWidth:'min-width', maxWidth:'max-width',
  minHeight:'min-height', maxHeight:'max-height', padding:'padding', paddingTop:'padding-top',
  paddingBottom:'padding-bottom', paddingLeft:'padding-left', paddingRight:'padding-right',
  margin:'margin', marginTop:'margin-top', marginBottom:'margin-bottom',
  marginLeft:'margin-left', marginRight:'margin-right', gap:'gap', rowGap:'row-gap',
  columnGap:'column-gap', border:'border', borderTop:'border-top', borderBottom:'border-bottom',
  borderLeft:'border-left', borderRight:'border-right', borderRadius:'border-radius',
  borderColor:'border-color', borderWidth:'border-width', borderStyle:'border-style',
  fontSize:'font-size', fontWeight:'font-weight', fontFamily:'font-family',
  fontStyle:'font-style', lineHeight:'line-height', letterSpacing:'letter-spacing',
  textAlign:'text-align', textDecoration:'text-decoration', textTransform:'text-transform',
  textOverflow:'text-overflow', whiteSpace:'white-space', wordBreak:'word-break',
  overflow:'overflow', overflowX:'overflow-x', overflowY:'overflow-y',
  display:'display', flexDirection:'flex-direction', flexWrap:'flex-wrap',
  flex:'flex', flexGrow:'flex-grow', flexShrink:'flex-shrink', flexBasis:'flex-basis',
  alignItems:'align-items', alignSelf:'align-self', alignContent:'align-content',
  justifyContent:'justify-content', justifyItems:'justify-items', justifySelf:'justify-self',
  position:'position', top:'top', bottom:'bottom', left:'left', right:'right',
  zIndex:'z-index', opacity:'opacity', cursor:'cursor', userSelect:'user-select',
  pointerEvents:'pointer-events', visibility:'visibility',
  boxShadow:'box-shadow', textShadow:'text-shadow', transform:'transform',
  transition:'transition', animation:'animation',
  gridTemplateColumns:'grid-template-columns', gridTemplateRows:'grid-template-rows',
  gridColumn:'grid-column', gridRow:'grid-row', gridArea:'grid-area',
  objectFit:'object-fit', objectPosition:'object-position',
  backdropFilter:'backdrop-filter', filter:'filter',
  expand:'flex', // expand: true → flex: 1
};

function expandToken(val) {
  if (typeof val !== 'string') return val;
  return val.replace(/\$([a-zA-Z][a-zA-Z0-9_-]*)/g, function(_, name) {
    return 'var(--' + name.replace(/_/g, '-') + ')';
  });
}

// Resolve a Lumex color token to a CSS value using the injected LX_COLORS table.
// Raw hex (#rrggbb), rgba(), and CSS keywords pass through unchanged.
function lxColor(v) {
  if (!v || typeof v !== 'string') return v;
  if (v[0] === '#' || v.startsWith('rgb') || v.startsWith('hsl')) return v;
  var colors = (typeof window !== 'undefined' && window.LX_COLORS) || {};
  return colors[v] || v;
}

// Resolve a Lumex icon name to a Material Icons ligature string.
// "home" → "home", "arrow_back" → "arrow_back", "Icons.home" → "home"
function lxIconName(v) {
  if (!v || typeof v !== 'string') return v;
  return v.replace(/^Icons\./, '');
}

// Color-related CSS properties that should run through lxColor().
var COLOR_PROPS = {
  color:1, background:1, backgroundColor:1, borderColor:1,
  outlineColor:1, fill:1, stroke:1, caretColor:1, accentColor:1,
};
var DIM_PROPS = {
  width:1, height:1, minWidth:1, maxWidth:1, minHeight:1, maxHeight:1,
  top:1, bottom:1, left:1, right:1, gap:1, rowGap:1, columnGap:1,
  borderRadius:1, borderWidth:1, fontSize:1,
};

function applyProps(el, props) {
  if (!props) return;
  for (var k in props) {
    var v = props[k];
    if (v === undefined || v === null) continue;
    if (k === 'widgetId' || k === 'id') { el.id = v; continue; }
    if (k === 'bindText') { _bindText(v.replace('AppStore.',''), el); continue; }
    if (k === 'bindValue') {
      var bk = v.replace('AppStore.','');
      _bindValue(bk, el);
      var cur = _store[bk];
      if (cur !== undefined) el.value = cur;
      continue;
    }
    if (k === 'bindChecked') {
      var ck = v.replace('AppStore.','');
      _bindChecked(ck, el);
      var cc = _store[ck];
      if (cc !== undefined) el.checked = !!cc;
      continue;
    }
    if (k === 'semanticsLabel') { el.setAttribute('aria-label', v); continue; }
    if (k === 'hintText') { el.placeholder = v; continue; }
    if (k === 'title') { el.title = v; continue; }
    if (k === 'value' && (el.tagName === 'INPUT' || el.tagName === 'SELECT' || el.tagName === 'TEXTAREA')) { el.value = v; continue; }
    if (k === 'value' && (el.tagName === 'INPUT' && el.type === 'range')) { el.value = v; continue; }
    if (k === 'min') { el.min = v; continue; }
    if (k === 'max') { el.max = v; continue; }
    if (k === 'multiline' && v && el.tagName === 'INPUT') { /* handled at creation */ continue; }
    if (k === 'obscureText' && v) { el.type = 'password'; continue; }
    if (k === 'maxLines') { el.setAttribute('rows', v); continue; }
    if (k.startsWith('on') && typeof v === 'string') {
      (function(evk, fn) {
        var evName = evk.replace(/^on/,'').toLowerCase();
        if (evName === 'tap') evName = 'click';
        if (evName === 'changed') evName = 'change';
        el.addEventListener(evName, function(e) {
          if (typeof global[fn] === 'function') global[fn](e);
        });
      })(k, v);
      continue;
    }
    if (k === 'items' && el.tagName === 'SELECT') {
      var items = Array.isArray(v) ? v : [];
      items.forEach(function(item) {
        var parts = String(item).split(':');
        var opt = document.createElement('option');
        opt.textContent = parts[0];
        opt.value = parts[1] || parts[0];
        el.appendChild(opt);
      });
      continue;
    }
    if (k === 'hidden' && v === true) { el.style.display = 'none'; continue; }
    if (k === 'expand' && v === true) { el.style.flex = '1 1 auto'; el.style.minWidth = '0'; el.style.minHeight = '0'; continue; }
    var cssProp = PROP_MAP[k];
    if (cssProp) {
      if (k === 'expand' && v !== true) continue;
      var cssVal;
      if (COLOR_PROPS[k]) {
        cssVal = lxColor(String(v));
      } else {
        cssVal = expandToken(String(v));
        // Auto-add px for numeric dimension values
        if (typeof v === 'number' && DIM_PROPS[k]) cssVal = v + 'px';
      }
      el.style.setProperty(cssProp, cssVal);
    }
  }
}

// ─────────────────────────────────────────────────────────────────────────────
// 7. Widget → HTML mapping (all 677 kinds)
// ─────────────────────────────────────────────────────────────────────────────
var KIND_TAG = {
  // Layout
  Column:'div', Row:'div', Wrap:'div', Stack:'div', Container:'div', Box:'div',
  Spacer:'div', Divider:'hr', VerticalDivider:'div', Padding:'div', Center:'div',
  Align:'div', Expanded:'div', Flexible:'div', SizedBox:'div', FractionallySizedBox:'div',
  IntrinsicHeight:'div', IntrinsicWidth:'div', LimitedBox:'div', ConstrainedBox:'div',
  AspectRatio:'div', FittedBox:'div', Baseline:'div', Offstage:'div', Visibility:'div',
  // Scroll
  ListView:'div', GridView:'div', PageView:'div', SingleChildScrollView:'div',
  CustomScrollView:'div', NestedScrollView:'div', ReorderableListView:'div',
  AnimatedList:'div', SliverList:'div', SliverGrid:'div', SliverAppBar:'div',
  SliverFillRemaining:'div', SliverToBoxAdapter:'div', SliverPadding:'div',
  SliverPersistentHeader:'div', SliverPrototypeExtentList:'div', SliverFixedExtentList:'div',
  SliverOpacity:'div', SliverIgnorePointer:'div', SliverOffstage:'div',
  ScrollController:'div', PrimaryScrollController:'div',
  // Text
  Text:'span', RichText:'span', SelectableText:'span', DefaultTextStyle:'span',
  TextSpan:'span', WidgetSpan:'span', AutoSizeText:'span', TruncatedText:'span',
  Headline1:'h1', Headline2:'h2', Headline3:'h3', Headline4:'h4', Headline5:'h5', Headline6:'h6',
  DisplayLarge:'span', DisplayMedium:'span', DisplaySmall:'span',
  HeadlineLarge:'span', HeadlineMedium:'span', HeadlineSmall:'span',
  TitleLarge:'span', TitleMedium:'span', TitleSmall:'span',
  BodyLarge:'span', BodyMedium:'span', BodySmall:'span',
  LabelLarge:'span', LabelMedium:'span', LabelSmall:'span',
  Caption:'span', Overline:'span', Subtitle1:'span', Subtitle2:'span',
  // Buttons
  Button:'button', TextButton:'button', OutlinedButton:'button', ElevatedButton:'button',
  FilledButton:'button', FilledTonalButton:'button', IconButton:'button',
  FloatingActionButton:'button', ExtendedFAB:'button', CupertinoButton:'button',
  DropdownButton:'select', SegmentedButton:'div', ToggleButtons:'div',
  PopupMenuButton:'div', MenuButton:'button', SubmenuButton:'button',
  // Inputs
  TextField:'input', TextFormField:'input', RichEditor:'div', SearchBar:'div',
  SearchField:'input', SearchAnchor:'div', Autocomplete:'div', TypeAhead:'div',
  Checkbox:'label', CheckboxListTile:'label', Radio:'label', RadioListTile:'label',
  RadioGroup:'div', Switch:'label', SwitchListTile:'label', CupertinoSwitch:'label',
  Slider:'input', RangeSlider:'div', CupertinoSlider:'input',
  DatePicker:'div', TimePicker:'div', DateRangePicker:'div', DateTimePicker:'div',
  CupertinoDatePicker:'div', CupertinoTimerPicker:'div',
  ColorPicker:'div', FilePicker:'div', ImagePicker:'div',
  NumberInput:'input', QuantityStepper:'div', PinInput:'div', OtpInput:'div',
  SignaturePad:'canvas', RatingBar:'div', FormField:'div', Form:'form',
  // Cards / Containers
  Card:'div', InkWell:'div', GestureDetector:'div', Dismissible:'div',
  Draggable:'div', DragTarget:'div', LongPressDraggable:'div',
  AnimatedContainer:'div', DecoratedBox:'div', Material:'div',
  Ink:'div', InkResponse:'div', InteractiveViewer:'div',
  // Images & Media
  Image:'img', NetworkImage:'img', AssetImage:'img', MemoryImage:'img',
  FileImage:'img', Icon:'span', IconData:'span', ImageIcon:'img',
  SvgImage:'div', LottieAnimation:'div', GifImage:'img', VideoPlayer:'div',
  AudioPlayer:'div', VideoThumbnail:'div', CachedNetworkImage:'img',
  FadeInImage:'img', RawImage:'img', OctoImage:'img',
  Camera:'div', CameraPreview:'div', QRScanner:'div', BarcodeScanner:'div',
  // Navigation
  Scaffold:'div', AppBar:'header', BottomAppBar:'footer', NavigationBar:'nav',
  NavigationRail:'nav', NavigationDrawer:'nav', Drawer:'nav', EndDrawer:'nav',
  TabBar:'div', TabBarView:'div', Tab:'div', TabController:'div',
  BottomNavigationBar:'nav', CupertinoNavigationBar:'nav', CupertinoTabBar:'nav',
  CupertinoTabScaffold:'div', CupertinoPageScaffold:'div', CupertinoTabView:'div',
  PageView:'div', Router:'div', MaterialApp:'div', CupertinoApp:'div',
  WillPopScope:'div', BackButton:'button', CloseButton:'button',
  // Dialogs & Overlays
  AlertDialog:'div', SimpleDialog:'div', Dialog:'div', CupertinoAlertDialog:'div',
  CupertinoDialog:'div', BottomSheet:'div', ModalBottomSheet:'div',
  PersistentBottomSheet:'div', CupertinoActionSheet:'div',
  Snackbar:'div', SnackBar:'div', ScaffoldMessenger:'div',
  Tooltip:'div', TooltipTheme:'div', Overlay:'div', OverlayEntry:'div',
  PopupMenu:'div', DropdownMenu:'div', MenuAnchor:'div', ContextMenu:'div',
  Banner:'div', MaterialBanner:'div', AboutDialog:'div',
  // Indicators
  LinearProgressIndicator:'div', CircularProgressIndicator:'div',
  RefreshIndicator:'div', CupertinoActivityIndicator:'div',
  LoadingIndicator:'div', ProgressBar:'div', Shimmer:'div', Skeleton:'div',
  // Data Display
  DataTable:'table', PaginatedDataTable:'div', Table:'table', DataRow:'tr', DataCell:'td',
  ListTile:'div', ExpansionTile:'div', ExpansionPanel:'div', ExpansionPanelList:'div',
  Chip:'div', ActionChip:'div', FilterChip:'div', InputChip:'div', ChoiceChip:'div',
  Avatar:'div', Badge:'span', BadgeCount:'span',
  Divider:'hr', VerticalDivider:'div', Spacer:'div',
  CircleAvatar:'div', LumexLogo:'div', Placeholder:'div',
  // Charts & Visualization
  BarChart:'div', LineChart:'div', PieChart:'div', DonutChart:'div',
  ScatterChart:'div', RadarChart:'div', AreaChart:'div', BubbleChart:'div',
  Sparkline:'div', Gauge:'div', HeatMap:'div', WaterfallChart:'div',
  TreeMap:'div', SankeyDiagram:'div',
  // Maps
  MapView:'div', GoogleMap:'div', OpenStreetMap:'div', Marker:'div',
  Polyline:'div', Polygon:'div', Circle:'div',
  // Platform / Native
  WebView:'iframe', AndroidView:'div', UiKitView:'div', PlatformView:'div',
  NativeView:'div', HybridComposition:'div',
  // Sensors & Hardware
  BiometricAuth:'div', NFCReader:'div', BluetoothScanner:'div',
  ARView:'div', VRView:'div', LocationPicker:'div', BarometerWidget:'div',
  AccelerometerWidget:'div', GyroscopeWidget:'div',
  // Foldable / Multi-screen
  DualFoldLayout:'div', TripleFoldLayout:'div', FoldableScaffold:'div',
  TwoPaneView:'div', HingeAngleSensor:'div', FoldStateObserver:'div',
  DisplayFeature:'div', MediaQuery:'div', MediaQueryData:'div',
  // Responsive / Adaptive
  AdaptiveLayout:'div', BreakpointBuilder:'div', WindowSizeClassBuilder:'div',
  ResponsiveGrid:'div', AdaptiveScaffold:'div', ResponsiveScaffold:'div',
  AdaptiveColumn:'div', AdaptiveRow:'div', AdaptiveCard:'div',
  // Animation
  AnimatedWidget:'div', AnimatedBuilder:'div', AnimatedOpacity:'div',
  AnimatedAlign:'div', AnimatedCrossFade:'div', AnimatedDefaultTextStyle:'div',
  AnimatedPhysicalModel:'div', AnimatedPositioned:'div', AnimatedSize:'div',
  AnimatedSwitcher:'div', Hero:'div', FadeTransition:'div', ScaleTransition:'div',
  SlideTransition:'div', RotationTransition:'div', SizeTransition:'div',
  // State / Logic
  StatefulBuilder:'div', Builder:'div', FutureBuilder:'div', StreamBuilder:'div',
  ValueListenableBuilder:'div', AnimatedBuilder:'div', LayoutBuilder:'div',
  OrientationBuilder:'div', TweenAnimationBuilder:'div',
  // Themes
  Theme:'div', ThemeData:'div', MaterialTheme:'div', CupertinoTheme:'div',
  ColorScheme:'div', TextTheme:'div', ButtonTheme:'div', CardTheme:'div',
  AppBarTheme:'div', TabBarTheme:'div', DrawerTheme:'div', IconTheme:'div',
  InputDecorationTheme:'div', SliderThemeData:'div', CheckboxTheme:'div',
  RadioTheme:'div', SwitchTheme:'div', ChipTheme:'div', TooltipTheme:'div',
  SnackBarTheme:'div', DialogTheme:'div', BottomSheetTheme:'div',
  NavigationBarTheme:'div', NavigationRailTheme:'div', NavigationDrawerTheme:'div',
  FloatingActionButtonTheme:'div', ElevatedButtonTheme:'div', TextButtonTheme:'div',
  OutlinedButtonTheme:'div', FilledButtonTheme:'div', SegmentedButtonTheme:'div',
  MaterialBannerTheme:'div',
  // Custom
  CustomWidget:'div', ComponentWidget:'div',
};

var KIND_CLS = {
  Column:'lx-col', Row:'lx-row', Wrap:'lx-wrap', Stack:'lx-stack',
  Container:'lx-container', Box:'lx-col', Spacer:'lx-spacer',
  Divider:'lx-divider-h', VerticalDivider:'lx-divider-v',
  Padding:'lx-col', Center:'lx-col', Align:'lx-col',
  Expanded:'lx-expand', Flexible:'lx-expand', SizedBox:'lx-container',
  Card:'lx-card', InkWell:'lx-col', GestureDetector:'lx-col',
  Button:'lx-btn', TextButton:'lx-btn', OutlinedButton:'lx-btn',
  ElevatedButton:'lx-btn', FilledButton:'lx-btn', FilledTonalButton:'lx-btn',
  IconButton:'lx-btn', FloatingActionButton:'lx-fab', ExtendedFAB:'lx-fab',
  CupertinoButton:'lx-btn', DropdownButton:'lx-dropdown-btn',
  SegmentedButton:'lx-row', ToggleButtons:'lx-row',
  TextField:'lx-input', TextFormField:'lx-input', SearchField:'lx-input',
  RichEditor:'lx-rich-editor',
  SearchBar:'lx-search-bar', SearchAnchor:'lx-col', Autocomplete:'lx-col',
  Checkbox:'lx-checkbox', Radio:'lx-radio', Switch:'lx-switch',
  SwitchListTile:'lx-row', CheckboxListTile:'lx-row', RadioListTile:'lx-row',
  Slider:'lx-slider', CupertinoSlider:'lx-slider',
  DatePicker:'lx-date-picker', TimePicker:'lx-time-picker',
  DateRangePicker:'lx-date-range-picker', DateTimePicker:'lx-date-picker',
  ColorPicker:'lx-color-picker', RatingBar:'lx-rating',
  LinearProgressIndicator:'lx-linear-progress', CircularProgressIndicator:'lx-circular-progress',
  ProgressBar:'lx-progress', RefreshIndicator:'lx-col', LoadingIndicator:'lx-col',
  Shimmer:'lx-col', Skeleton:'lx-col',
  ListView:'lx-list', GridView:'lx-grid', PageView:'lx-col',
  SingleChildScrollView:'lx-scroll', CustomScrollView:'lx-scroll-y',
  ListTile:'lx-list-item', ExpansionTile:'lx-col', Chip:'lx-chip',
  ActionChip:'lx-chip', FilterChip:'lx-chip', InputChip:'lx-chip', ChoiceChip:'lx-chip',
  Avatar:'lx-avatar', Badge:'lx-badge', BadgeCount:'lx-badge', CircleAvatar:'lx-avatar',
  DataTable:'lx-data-table', Table:'lx-data-table',
  Scaffold:'lx-scaffold', AppBar:'lx-appbar', BottomAppBar:'lx-bottombar',
  NavigationBar:'lx-bottombar', NavigationRail:'lx-nav-rail',
  NavigationDrawer:'lx-nav-drawer', Drawer:'lx-drawer', TabBar:'lx-tab-bar',
  Tab:'lx-tab', BottomNavigationBar:'lx-bottombar',
  Tooltip:'lx-tooltip-wrap', Snackbar:'lx-snack', SnackBar:'lx-snack',
  AlertDialog:'lx-dialog', Dialog:'lx-dialog', BottomSheet:'lx-col',
  Banner:'lx-banner', MaterialBanner:'lx-banner',
  Icon:'lx-icon', Image:'lx-img', NetworkImage:'lx-img', AssetImage:'lx-img',
  CachedNetworkImage:'lx-img', FadeInImage:'lx-img',
  VideoPlayer:'lx-video-player', AudioPlayer:'lx-audio-player',
  Camera:'lx-camera', QRScanner:'lx-qr-scanner', BarcodeScanner:'lx-qr-scanner',
  BiometricAuth:'lx-biometric', NFCReader:'lx-nfc', BluetoothScanner:'lx-ble',
  MapView:'lx-map-view', GoogleMap:'lx-map-view', OpenStreetMap:'lx-map-view',
  WebView:'lx-webview',
  DualFoldLayout:'lx-dual-fold', TripleFoldLayout:'lx-triple-fold',
  FoldableScaffold:'lx-scaffold', TwoPaneView:'lx-dual-fold',
  BarChart:'lx-chart-container', LineChart:'lx-chart-container',
  PieChart:'lx-chart-container', DonutChart:'lx-chart-container',
  ScatterChart:'lx-chart-container', RadarChart:'lx-chart-container',
  AreaChart:'lx-chart-container', Gauge:'lx-gauge', Sparkline:'lx-sparkline',
  Text:'lx-text', RichText:'lx-text', SelectableText:'lx-text',
  Hero:'lx-animated-container', AnimatedContainer:'lx-animated-container',
  AdaptiveLayout:'lx-col', BreakpointBuilder:'lx-col', ResponsiveGrid:'lx-grid',
  AdaptiveScaffold:'lx-scaffold',
};

// ─────────────────────────────────────────────────────────────────────────────
// 8. renderNode — Universal renderer
// ─────────────────────────────────────────────────────────────────────────────
var _comps = {};

function renderNode(node) {
  if (!node) return null;
  if (typeof node === 'string' || typeof node === 'number') {
    return document.createTextNode(String(node));
  }

  var kind = node.kind || 'div';
  var props = node.props || {};
  var children = node.children || [];
  var text = node.text;

  // Custom component lookup
  if (_comps[kind]) {
    return _comps[kind](props, children, text);
  }

  var tag = KIND_TAG[kind] || 'div';
  var cls = KIND_CLS[kind] || '';

  // Special element creation
  var el;
  if (kind === 'Icon' || kind === 'ImageIcon') {
    var iconName = lxIconName(props.icon || props.name || 'help_outline');
    var style = props.style || '';
    // choose font family variant from style suffix
    var fontCls = 'material-icons';
    if (iconName.endsWith('_outlined')) fontCls = 'material-icons-outlined';
    else if (iconName.endsWith('_round') || iconName.endsWith('_rounded')) fontCls = 'material-icons-round';
    else if (iconName.endsWith('_sharp')) fontCls = 'material-icons-sharp';
    el = document.createElement('span');
    el.className = fontCls + (props.className ? ' ' + props.className : '');
    el.textContent = iconName.replace(/_outlined$|_rounded?$|_sharp$/, '');
    if (props.size || props.fontSize) { var sz = props.size || props.fontSize; el.style.fontSize = (typeof sz === 'number' ? sz + 'px' : sz); }
    if (props.color) el.style.color = lxColor(props.color);
    if (props.semanticsLabel) el.setAttribute('aria-label', props.semanticsLabel);
    if (props.style) el.setAttribute('style', el.getAttribute('style') + ';' + props.style);
    return el;
  } else if (kind === 'LumexLogo') {
    var size = props.size || props.width || 48;
    el = document.createElementNS('http://www.w3.org/2000/svg', 'svg');
    el.setAttribute('viewBox', '0 0 200 200');
    el.setAttribute('width', size);
    el.setAttribute('height', size);
    el.setAttribute('xmlns', 'http://www.w3.org/2000/svg');
    el.innerHTML = '<defs>'
      + '<linearGradient id=\'lxbg\' x1=\'0%\' y1=\'0%\' x2=\'100%\' y2=\'100%\'><stop offset=\'0%\' stop-color=\'#0F172A\'/><stop offset=\'100%\' stop-color=\'#164E63\'/></linearGradient>'
      + '<linearGradient id=\'lxt\' x1=\'0%\' y1=\'0%\' x2=\'0%\' y2=\'100%\'><stop offset=\'0%\' stop-color=\'#A5F3FC\'/><stop offset=\'100%\' stop-color=\'#06B6D4\'/></linearGradient>'
      + '<linearGradient id=\'lxm\' x1=\'0%\' y1=\'0%\' x2=\'100%\' y2=\'0%\'><stop offset=\'0%\' stop-color=\'#06B6D4\'/><stop offset=\'100%\' stop-color=\'#0E7490\'/></linearGradient>'
      + '<linearGradient id=\'lxd\' x1=\'0%\' y1=\'0%\' x2=\'100%\' y2=\'100%\'><stop offset=\'0%\' stop-color=\'#0E7490\'/><stop offset=\'100%\' stop-color=\'#083344\'/></linearGradient>'
      + '<filter id=\'lxg\'><feGaussianBlur in=\'SourceGraphic\' stdDeviation=\'3\' result=\'b\'/><feMerge><feMergeNode in=\'b\'/><feMergeNode in=\'SourceGraphic\'/></feMerge></filter>'
      + '</defs>'
      + '<polygon points=\'100,10 182,55 182,145 100,190 18,145 18,55\' fill=\'url(#lxbg)\' stroke=\'#06B6D4\' stroke-width=\'2\' opacity=\'0.9\'/>'
      + '<polygon points=\'100,52 130,88 100,80 70,88\' fill=\'url(#lxt)\' filter=\'url(#lxg)\'/>'
      + '<polygon points=\'100,80 70,88 70,128 100,148\' fill=\'url(#lxm)\'/>'
      + '<polygon points=\'100,80 130,88 130,128 100,148\' fill=\'url(#lxd)\'/>'
      + '<polygon points=\'100,52 130,88 130,128 100,148 70,128 70,88\' fill=\'none\' stroke=\'#A5F3FC\' stroke-width=\'1.2\' opacity=\'0.7\'/>'
      + '<text x=\'78\' y=\'128\' font-family=\'system-ui,sans-serif\' font-size=\'36\' font-weight=\'700\' fill=\'#E0F9FF\' opacity=\'0.9\' filter=\'url(#lxg)\'>L</text>'
      + '<text x=\'108\' y=\'128\' font-family=\'system-ui,sans-serif\' font-size=\'28\' font-weight=\'400\' fill=\'#06B6D4\' opacity=\'0.85\' filter=\'url(#lxg)\'>x</text>'
      + '<text x=\'100\' y=\'175\' font-family=\'system-ui,sans-serif\' font-size=\'13\' font-weight=\'600\' letter-spacing=\'3\' fill=\'#67E8F9\' opacity=\'0.75\' text-anchor=\'middle\'>LUMEX</text>';
    if (props.style) el.setAttribute('style', props.style);
    return el;
  } else if (kind === 'TextField' || kind === 'TextFormField' || kind === 'SearchField' || kind === 'NumberInput') {
    if (props.multiline) {
      el = document.createElement('textarea');
      el.className = 'lx-editor';
    } else {
      el = document.createElement('input');
      el.type = 'text';
      el.className = cls || 'lx-input';
    }
  } else if (kind === 'Slider' || kind === 'CupertinoSlider' || kind === 'RangeSlider') {
    el = document.createElement('input');
    el.type = 'range';
    el.className = cls || 'lx-slider';
    if (props.min != null) el.min = props.min;
    if (props.max != null) el.max = props.max;
    if (props.value != null) el.value = props.value;
  } else if (kind === 'Checkbox' || kind === 'CheckboxListTile') {
    el = document.createElement('label');
    el.className = cls || 'lx-checkbox';
    var inp = document.createElement('input');
    inp.type = 'checkbox';
    if (props.value) inp.checked = true;
    el.appendChild(inp);
    if (props.title) {
      var lbl = document.createElement('span');
      lbl.textContent = props.title;
      el.appendChild(lbl);
    }
    applyProps(inp, { bindChecked: props.bindChecked, onChanged: props.onChanged });
    applyProps(el, props);
    return el;
  } else if (kind === 'Radio' || kind === 'RadioListTile') {
    el = document.createElement('label');
    el.className = cls || 'lx-radio';
    var rinp = document.createElement('input');
    rinp.type = 'radio';
    if (props.groupValue && props.value) rinp.checked = props.groupValue === props.value;
    el.appendChild(rinp);
    if (props.title) {
      var rlbl = document.createElement('span');
      rlbl.textContent = props.title;
      el.appendChild(rlbl);
    }
    applyProps(el, props);
    return el;
  } else if (kind === 'Switch' || kind === 'SwitchListTile' || kind === 'CupertinoSwitch') {
    el = document.createElement('label');
    el.className = cls || 'lx-switch';
    var sinp = document.createElement('input');
    sinp.type = 'checkbox';
    if (props.value) sinp.checked = true;
    var strk = document.createElement('div');
    strk.className = 'lx-switch-track';
    var sthumb = document.createElement('div');
    sthumb.className = 'lx-switch-thumb';
    el.appendChild(sinp);
    el.appendChild(strk);
    el.appendChild(sthumb);
    applyProps(sinp, { bindChecked: props.bindChecked, onChanged: props.onChanged });
    applyProps(el, props);
    return el;
  } else if (kind === 'DropdownButton') {
    el = document.createElement('select');
    el.className = cls || 'lx-dropdown-btn';
  } else if (kind === 'LinearProgressIndicator') {
    el = document.createElement('div');
    el.className = 'lx-linear-progress';
    var bar = document.createElement('div');
    bar.className = 'lx-linear-progress-bar';
    var pct = props.value != null ? (parseFloat(props.value) * 100) + '%' : '0%';
    bar.style.width = pct;
    el.appendChild(bar);
    applyProps(el, props);
    return el;
  } else if (kind === 'CircularProgressIndicator' || kind === 'CupertinoActivityIndicator') {
    el = document.createElement('div');
    el.className = 'lx-circular-progress';
    el.innerHTML = '<svg width="36" height="36" viewBox="0 0 36 36"><circle cx="18" cy="18" r="14" fill="none" stroke="var(--lx-bg3)" stroke-width="3"/><circle cx="18" cy="18" r="14" fill="none" stroke="var(--lx-primary)" stroke-width="3" stroke-dasharray="44 44" stroke-linecap="round" transform="rotate(-90 18 18"><animateTransform attributeName="transform" type="rotate" from="0 18 18" to="360 18 18" dur="1s" repeatCount="indefinite"/></circle></svg>';
    applyProps(el, props);
    return el;
  } else if (kind === 'RichEditor') {
    el = document.createElement('div');
    el.className = 'lx-rich-editor';
    el.contentEditable = 'true';
    el.spellcheck = false;
    if (props.value) el.textContent = props.value;
    if (props.hintText) el.setAttribute('data-placeholder', props.hintText);
    if (props.bindValue) {
      var bk2 = props.bindValue.replace('AppStore.','');
      el.addEventListener('input', function() { AppStore[bk2] = el.textContent; });
    }
    applyProps(el, props);
    return el;
  } else if (kind === 'WebView') {
    el = document.createElement('iframe');
    el.className = 'lx-webview';
    if (props.src) el.src = props.src;
    applyProps(el, props);
    return el;
  } else if (kind === 'Image' || kind === 'NetworkImage' || kind === 'AssetImage' || kind === 'CachedNetworkImage') {
    el = document.createElement('img');
    el.className = cls || 'lx-img';
    if (props.src) el.src = props.src;
    if (props.semanticsLabel) el.alt = props.semanticsLabel;
    applyProps(el, props);
    return el;
  } else if (kind === 'DualFoldLayout' || kind === 'TwoPaneView') {
    el = document.createElement('div');
    el.className = 'lx-dual-fold';
    var pane1 = document.createElement('div');
    pane1.className = 'lx-fold-pane';
    var hinge = document.createElement('div');
    hinge.className = 'lx-hinge';
    var pane2 = document.createElement('div');
    pane2.className = 'lx-fold-pane';
    el.appendChild(pane1);
    el.appendChild(hinge);
    el.appendChild(pane2);
    if (children[0]) pane1.appendChild(renderNode(children[0]));
    if (children[1]) pane2.appendChild(renderNode(children[1]));
    applyProps(el, props);
    return el;
  } else if (kind === 'TripleFoldLayout') {
    el = document.createElement('div');
    el.className = 'lx-triple-fold';
    for (var pi = 0; pi < 3; pi++) {
      if (pi > 0) { var h = document.createElement('div'); h.className = 'lx-hinge'; el.appendChild(h); }
      var pane = document.createElement('div'); pane.className = 'lx-fold-pane';
      if (children[pi]) pane.appendChild(renderNode(children[pi]));
      el.appendChild(pane);
    }
    applyProps(el, props);
    return el;
  } else if (kind === 'Scaffold') {
    el = document.createElement('div');
    el.className = 'lx-scaffold';
    // Children: AppBar first, body in middle, BottomBar/BottomNavBar last
    children.forEach(function(c) { var r = renderNode(c); if (r) el.appendChild(r); });
    applyProps(el, props);
    return el;
  } else if (kind === 'DataTable' || kind === 'Table') {
    el = document.createElement('table');
    el.className = 'lx-data-table';
    children.forEach(function(c) { var r = renderNode(c); if (r) el.appendChild(r); });
    applyProps(el, props);
    return el;
  } else if (kind === 'RatingBar') {
    el = document.createElement('div');
    el.className = 'lx-rating';
    var stars = props.itemCount || 5;
    var val = props.initialRating || props.value || 0;
    for (var si = 1; si <= stars; si++) {
      var star = document.createElement('span');
      star.className = 'lx-rating-star' + (si <= val ? ' filled' : '');
      star.textContent = '★';
      el.appendChild(star);
    }
    applyProps(el, props);
    return el;
  } else if (kind === 'Divider') {
    el = document.createElement('hr');
    el.className = 'lx-divider-h';
    applyProps(el, props);
    return el;
  } else if (kind === 'VerticalDivider') {
    el = document.createElement('div');
    el.className = 'lx-divider-v';
    applyProps(el, props);
    return el;
  } else {
    el = document.createElement(tag);
    if (cls) el.className = cls;
  }

  // Text content
  if (text != null && !children.length) {
    el.textContent = String(text);
  }

  applyProps(el, props);

  // Render children
  children.forEach(function(c) {
    var child = renderNode(c);
    if (child) el.appendChild(child);
  });

  return el;
}

function _rerenderFoldAware() {
  document.querySelectorAll('.lx-dual-fold, .lx-triple-fold').forEach(function(el) {
    var w = window.innerWidth;
    el.style.flexDirection = w < 600 ? 'column' : 'row';
  });
}

// ─────────────────────────────────────────────────────────────────────────────
// 9. Virtual Node Factory — all lx.*() functions
// ─────────────────────────────────────────────────────────────────────────────
function _vnode(kind, props, children) {
  return { kind: kind, props: props || {}, children: children || [], text: props && props._text };
}
function _vnodeText(kind, text, props, children) {
  return { kind: kind, text: text, props: props || {}, children: children || [] };
}

var rt = {
  // Layout
  col: function(p,c) { return _vnode('Column', p, c); },
  row: function(p,c) { return _vnode('Row', p, c); },
  wrap: function(p,c) { return _vnode('Wrap', p, c); },
  stack: function(p,c) { return _vnode('Stack', p, c); },
  box: function(p,c) { return _vnode('Box', p, c); },
  container: function(p,c) { return _vnode('Container', p, c); },
  space: function(p) { return _vnode('Spacer', p, []); },
  div: function(p,c) { return _vnode('Container', p, c); },
  expand: function(p,c) { return _vnode('Expanded', p, c); },
  flexible: function(p,c) { return _vnode('Flexible', p, c); },
  sized_box: function(p,c) { return _vnode('SizedBox', p, c); },
  center: function(p,c) { return _vnode('Center', p, c); },
  align: function(p,c) { return _vnode('Align', p, c); },
  padding: function(p,c) { return _vnode('Padding', p, c); },
  constrained_box: function(p,c) { return _vnode('ConstrainedBox', p, c); },
  aspect_ratio: function(p,c) { return _vnode('AspectRatio', p, c); },
  fitted_box: function(p,c) { return _vnode('FittedBox', p, c); },
  fractionally_sized_box: function(p,c) { return _vnode('FractionallySizedBox', p, c); },
  intrinsic_height: function(p,c) { return _vnode('IntrinsicHeight', p, c); },
  intrinsic_width: function(p,c) { return _vnode('IntrinsicWidth', p, c); },
  limited_box: function(p,c) { return _vnode('LimitedBox', p, c); },
  offstage: function(p,c) { return _vnode('Offstage', p, c); },
  visibility: function(p,c) { return _vnode('Visibility', p, c); },
  baseline: function(p,c) { return _vnode('Baseline', p, c); },
  // Scroll
  list_view: function(p,c) { return _vnode('ListView', p, c); },
  grid_view: function(p,c) { return _vnode('GridView', p, c); },
  page_view: function(p,c) { return _vnode('PageView', p, c); },
  single_child_scroll_view: function(p,c) { return _vnode('SingleChildScrollView', p, c); },
  custom_scroll_view: function(p,c) { return _vnode('CustomScrollView', p, c); },
  nested_scroll_view: function(p,c) { return _vnode('NestedScrollView', p, c); },
  reorderable_list_view: function(p,c) { return _vnode('ReorderableListView', p, c); },
  animated_list: function(p,c) { return _vnode('AnimatedList', p, c); },
  sliver_list: function(p,c) { return _vnode('SliverList', p, c); },
  sliver_grid: function(p,c) { return _vnode('SliverGrid', p, c); },
  sliver_app_bar: function(p,c) { return _vnode('SliverAppBar', p, c); },
  sliver_fill_remaining: function(p,c) { return _vnode('SliverFillRemaining', p, c); },
  sliver_to_box_adapter: function(p,c) { return _vnode('SliverToBoxAdapter', p, c); },
  sliver_padding: function(p,c) { return _vnode('SliverPadding', p, c); },
  // Text — generator calls lx.text(props, "label") so order is (props, text)
  text: function(p,t,c) { return _vnodeText('Text', t, p, c||[]); },
  rich_text: function(p,c) { return _vnode('RichText', p, c); },
  selectable_text: function(p,t,c) { return _vnodeText('SelectableText', t, p, c||[]); },
  display_large: function(p,t,c) { return _vnodeText('DisplayLarge', t, p, c||[]); },
  display_medium: function(p,t,c) { return _vnodeText('DisplayMedium', t, p, c||[]); },
  display_small: function(p,t,c) { return _vnodeText('DisplaySmall', t, p, c||[]); },
  headline_large: function(p,t,c) { return _vnodeText('HeadlineLarge', t, p, c||[]); },
  headline_medium: function(p,t,c) { return _vnodeText('HeadlineMedium', t, p, c||[]); },
  headline_small: function(p,t,c) { return _vnodeText('HeadlineSmall', t, p, c||[]); },
  title_large: function(p,t,c) { return _vnodeText('TitleLarge', t, p, c||[]); },
  title_medium: function(p,t,c) { return _vnodeText('TitleMedium', t, p, c||[]); },
  title_small: function(p,t,c) { return _vnodeText('TitleSmall', t, p, c||[]); },
  body_large: function(p,t,c) { return _vnodeText('BodyLarge', t, p, c||[]); },
  body_medium: function(p,t,c) { return _vnodeText('BodyMedium', t, p, c||[]); },
  body_small: function(p,t,c) { return _vnodeText('BodySmall', t, p, c||[]); },
  label_large: function(p,t,c) { return _vnodeText('LabelLarge', t, p, c||[]); },
  label_medium: function(p,t,c) { return _vnodeText('LabelMedium', t, p, c||[]); },
  label_small: function(p,t,c) { return _vnodeText('LabelSmall', t, p, c||[]); },
  caption: function(p,t,c) { return _vnodeText('Caption', t, p, c||[]); },
  overline: function(p,t,c) { return _vnodeText('Overline', t, p, c||[]); },
  headline1: function(p,t,c) { return _vnodeText('Headline1', t, p, c||[]); },
  headline2: function(p,t,c) { return _vnodeText('Headline2', t, p, c||[]); },
  headline3: function(p,t,c) { return _vnodeText('Headline3', t, p, c||[]); },
  headline4: function(p,t,c) { return _vnodeText('Headline4', t, p, c||[]); },
  headline5: function(p,t,c) { return _vnodeText('Headline5', t, p, c||[]); },
  headline6: function(p,t,c) { return _vnodeText('Headline6', t, p, c||[]); },
  // Buttons — generator calls lx.btn(props, "label", [children]) so order is (props, text, children)
  btn: function(p,t,c) { return _vnodeText('Button', t, p, c||[]); },
  button: function(p,t,c) { return _vnodeText('Button', t, p, c||[]); },
  text_button: function(p,t,c) { return _vnodeText('TextButton', t, p, c||[]); },
  outlined_button: function(p,t,c) { return _vnodeText('OutlinedButton', t, p, c||[]); },
  elevated_button: function(p,t,c) { return _vnodeText('ElevatedButton', t, p, c||[]); },
  filled_button: function(p,t,c) { return _vnodeText('FilledButton', t, p, c||[]); },
  filled_tonal_button: function(p,t,c) { return _vnodeText('FilledTonalButton', t, p, c||[]); },
  icon_button: function(p) { return _vnode('IconButton', p, []); },
  fab: function(p) { return _vnode('FloatingActionButton', p, []); },
  extended_fab: function(p,t,c) { return _vnodeText('ExtendedFAB', t, p, c||[]); },
  cupertino_button: function(p,t,c) { return _vnodeText('CupertinoButton', t, p, c||[]); },
  dropdown_button: function(p) { return _vnode('DropdownButton', p, []); },
  select: function(p) { return _vnode('DropdownButton', p, []); },
  segmented_button: function(p,c) { return _vnode('SegmentedButton', p, c); },
  toggle_buttons: function(p,c) { return _vnode('ToggleButtons', p, c); },
  popup_menu_button: function(p,c) { return _vnode('PopupMenuButton', p, c); },
  menu_button: function(p,t,c) { return _vnodeText('MenuButton', t, p, c||[]); },
  submenu_button: function(p,t,c) { return _vnodeText('SubmenuButton', t, p, c||[]); },
  back_button: function(p) { return _vnode('BackButton', p, []); },
  close_button: function(p) { return _vnode('CloseButton', p, []); },
  // Inputs
  input: function(p) { return _vnode('TextField', p, []); },
  textfield: function(p) { return _vnode('TextField', p, []); },
  text_field: function(p) { return _vnode('TextField', p, []); },
  text_form_field: function(p) { return _vnode('TextFormField', p, []); },
  rich_editor: function(p) { return _vnode('RichEditor', p, []); },
  editor: function(p) { return _vnode('RichEditor', p, []); },
  search_bar: function(p) { return _vnode('SearchBar', p, []); },
  search_field: function(p) { return _vnode('SearchField', p, []); },
  search_anchor: function(p,c) { return _vnode('SearchAnchor', p, c); },
  autocomplete: function(p) { return _vnode('Autocomplete', p, []); },
  check: function(p) { return _vnode('Checkbox', p, []); },
  checkbox: function(p) { return _vnode('Checkbox', p, []); },
  checkbox_list_tile: function(p) { return _vnode('CheckboxListTile', p, []); },
  radio: function(p) { return _vnode('Radio', p, []); },
  radio_list_tile: function(p) { return _vnode('RadioListTile', p, []); },
  radio_group: function(p,c) { return _vnode('RadioGroup', p, c); },
  sw: function(p) { return _vnode('Switch', p, []); },
  switch_widget: function(p) { return _vnode('Switch', p, []); },
  switch_list_tile: function(p) { return _vnode('SwitchListTile', p, []); },
  cupertino_switch: function(p) { return _vnode('CupertinoSwitch', p, []); },
  slider: function(p) { return _vnode('Slider', p, []); },
  range_slider: function(p) { return _vnode('RangeSlider', p, []); },
  cupertino_slider: function(p) { return _vnode('CupertinoSlider', p, []); },
  date_picker: function(p) { return _vnode('DatePicker', p, []); },
  time_picker: function(p) { return _vnode('TimePicker', p, []); },
  date_range_picker: function(p) { return _vnode('DateRangePicker', p, []); },
  date_time_picker: function(p) { return _vnode('DateTimePicker', p, []); },
  color_picker: function(p) { return _vnode('ColorPicker', p, []); },
  file_picker: function(p) { return _vnode('FilePicker', p, []); },
  image_picker: function(p) { return _vnode('ImagePicker', p, []); },
  number_input: function(p) { return _vnode('NumberInput', p, []); },
  quantity_stepper: function(p) { return _vnode('QuantityStepper', p, []); },
  pin_input: function(p) { return _vnode('PinInput', p, []); },
  otp_input: function(p) { return _vnode('OtpInput', p, []); },
  signature_pad: function(p) { return _vnode('SignaturePad', p, []); },
  rating_bar: function(p) { return _vnode('RatingBar', p, []); },
  form: function(p,c) { return _vnode('Form', p, c); },
  form_field: function(p) { return _vnode('FormField', p, []); },
  // Cards
  card: function(p,c) { return _vnode('Card', p, c); },
  ink_well: function(p,c) { return _vnode('InkWell', p, c); },
  gesture_detector: function(p,c) { return _vnode('GestureDetector', p, c); },
  dismissible: function(p,c) { return _vnode('Dismissible', p, c); },
  draggable: function(p,c) { return _vnode('Draggable', p, c); },
  drag_target: function(p,c) { return _vnode('DragTarget', p, c); },
  material: function(p,c) { return _vnode('Material', p, c); },
  ink: function(p,c) { return _vnode('Ink', p, c); },
  interactive_viewer: function(p,c) { return _vnode('InteractiveViewer', p, c); },
  animated_container: function(p,c) { return _vnode('AnimatedContainer', p, c); },
  decorated_box: function(p,c) { return _vnode('DecoratedBox', p, c); },
  // Images & Media
  img: function(p) { return _vnode('Image', p, []); },
  image: function(p) { return _vnode('Image', p, []); },
  network_image: function(p) { return _vnode('NetworkImage', p, []); },
  asset_image: function(p) { return _vnode('AssetImage', p, []); },
  cached_network_image: function(p) { return _vnode('CachedNetworkImage', p, []); },
  fade_in_image: function(p) { return _vnode('FadeInImage', p, []); },
  icon: function(p) { return _vnode('Icon', p, []); },
  svg_image: function(p) { return _vnode('SvgImage', p, []); },
  lottie: function(p) { return _vnode('LottieAnimation', p, []); },
  video_player: function(p) { return _vnode('VideoPlayer', p, []); },
  audio_player: function(p) { return _vnode('AudioPlayer', p, []); },
  camera: function(p) { return _vnode('Camera', p, []); },
  camera_preview: function(p) { return _vnode('CameraPreview', p, []); },
  qr_scanner: function(p) { return _vnode('QRScanner', p, []); },
  barcode_scanner: function(p) { return _vnode('BarcodeScanner', p, []); },
  // Navigation
  scaffold: function(p,c) { return _vnode('Scaffold', p, c); },
  app_bar: function(p,c) { return _vnode('AppBar', p, c); },
  bottom_app_bar: function(p,c) { return _vnode('BottomAppBar', p, c); },
  nav_bar: function(p,c) { return _vnode('NavigationBar', p, c); },
  navigation_bar: function(p,c) { return _vnode('NavigationBar', p, c); },
  nav_rail: function(p,c) { return _vnode('NavigationRail', p, c); },
  navigation_rail: function(p,c) { return _vnode('NavigationRail', p, c); },
  nav_drawer: function(p,c) { return _vnode('NavigationDrawer', p, c); },
  navigation_drawer: function(p,c) { return _vnode('NavigationDrawer', p, c); },
  drawer: function(p,c) { return _vnode('Drawer', p, c); },
  tab_bar: function(p,c) { return _vnode('TabBar', p, c); },
  tab_bar_view: function(p,c) { return _vnode('TabBarView', p, c); },
  tab: function(t,p) { return _vnodeText('Tab', t, p, []); },
  bottom_nav_bar: function(p,c) { return _vnode('BottomNavigationBar', p, c); },
  cupertino_nav_bar: function(p,c) { return _vnode('CupertinoNavigationBar', p, c); },
  cupertino_tab_bar: function(p,c) { return _vnode('CupertinoTabBar', p, c); },
  cupertino_tab_scaffold: function(p,c) { return _vnode('CupertinoTabScaffold', p, c); },
  cupertino_page_scaffold: function(p,c) { return _vnode('CupertinoPageScaffold', p, c); },
  material_app: function(p,c) { return _vnode('MaterialApp', p, c); },
  cupertino_app: function(p,c) { return _vnode('CupertinoApp', p, c); },
  // Dialogs & Overlays
  alert_dialog: function(p,c) { return _vnode('AlertDialog', p, c); },
  dialog: function(p,c) { return _vnode('Dialog', p, c); },
  simple_dialog: function(p,c) { return _vnode('SimpleDialog', p, c); },
  bottom_sheet: function(p,c) { return _vnode('BottomSheet', p, c); },
  modal_bottom_sheet: function(p,c) { return _vnode('ModalBottomSheet', p, c); },
  cupertino_action_sheet: function(p,c) { return _vnode('CupertinoActionSheet', p, c); },
  snack: function(t,p) { return _vnodeText('SnackBar', t, p, []); },
  snackbar: function(t,p) { return _vnodeText('SnackBar', t, p, []); },
  tooltip: function(p,c) { return _vnode('Tooltip', p, c); },
  overlay: function(p,c) { return _vnode('Overlay', p, c); },
  popup_menu: function(p,c) { return _vnode('PopupMenu', p, c); },
  dropdown_menu: function(p,c) { return _vnode('DropdownMenu', p, c); },
  menu_anchor: function(p,c) { return _vnode('MenuAnchor', p, c); },
  context_menu: function(p,c) { return _vnode('ContextMenu', p, c); },
  banner: function(p,c) { return _vnode('Banner', p, c); },
  material_banner: function(p,c) { return _vnode('MaterialBanner', p, c); },
  about_dialog: function(p,c) { return _vnode('AboutDialog', p, c); },
  // Indicators
  prog: function(p) { return _vnode('LinearProgressIndicator', p, []); },
  linear_progress: function(p) { return _vnode('LinearProgressIndicator', p, []); },
  linear_progress_indicator: function(p) { return _vnode('LinearProgressIndicator', p, []); },
  circular_progress: function(p) { return _vnode('CircularProgressIndicator', p, []); },
  circular_progress_indicator: function(p) { return _vnode('CircularProgressIndicator', p, []); },
  refresh_indicator: function(p,c) { return _vnode('RefreshIndicator', p, c); },
  cupertino_activity_indicator: function(p) { return _vnode('CupertinoActivityIndicator', p, []); },
  loading_indicator: function(p) { return _vnode('LoadingIndicator', p, []); },
  shimmer: function(p,c) { return _vnode('Shimmer', p, c); },
  skeleton: function(p,c) { return _vnode('Skeleton', p, c); },
  // Data Display
  list_tile: function(p,c) { return _vnode('ListTile', p, c); },
  expansion_tile: function(p,c) { return _vnode('ExpansionTile', p, c); },
  expansion_panel: function(p,c) { return _vnode('ExpansionPanel', p, c); },
  expansion_panel_list: function(p,c) { return _vnode('ExpansionPanelList', p, c); },
  chip: function(t,p) { return _vnodeText('Chip', t, p, []); },
  action_chip: function(t,p) { return _vnodeText('ActionChip', t, p, []); },
  filter_chip: function(t,p) { return _vnodeText('FilterChip', t, p, []); },
  input_chip: function(t,p) { return _vnodeText('InputChip', t, p, []); },
  choice_chip: function(t,p) { return _vnodeText('ChoiceChip', t, p, []); },
  avatar: function(t,p) { return _vnodeText('Avatar', t, p, []); },
  badge: function(t,p) { return _vnodeText('Badge', t, p, []); },
  badge_count: function(n,p) { return _vnodeText('BadgeCount', String(n), p, []); },
  circle_avatar: function(p) { return _vnode('CircleAvatar', p, []); },
  divider: function(p) { return _vnode('Divider', p, []); },
  vertical_divider: function(p) { return _vnode('VerticalDivider', p, []); },
  data_table: function(p,c) { return _vnode('DataTable', p, c); },
  paginated_data_table: function(p,c) { return _vnode('PaginatedDataTable', p, c); },
  data_row: function(p,c) { return _vnode('DataRow', p, c); },
  data_cell: function(p,c) { return _vnode('DataCell', p, c); },
  code_block: function(t,p) { return _vnodeText('CodeBlock', t, p, []); },
  markdown: function(t,p) { return _vnodeText('MarkdownView', t, p, []); },
  // Charts
  bar_chart: function(p) { return _vnode('BarChart', p, []); },
  line_chart: function(p) { return _vnode('LineChart', p, []); },
  pie_chart: function(p) { return _vnode('PieChart', p, []); },
  donut_chart: function(p) { return _vnode('DonutChart', p, []); },
  scatter_chart: function(p) { return _vnode('ScatterChart', p, []); },
  radar_chart: function(p) { return _vnode('RadarChart', p, []); },
  area_chart: function(p) { return _vnode('AreaChart', p, []); },
  sparkline: function(p) { return _vnode('Sparkline', p, []); },
  gauge: function(p) { return _vnode('Gauge', p, []); },
  heat_map: function(p) { return _vnode('HeatMap', p, []); },
  // Maps
  map_view: function(p) { return _vnode('MapView', p, []); },
  google_map: function(p) { return _vnode('GoogleMap', p, []); },
  // Platform
  webview: function(p) { return _vnode('WebView', p, []); },
  android_view: function(p) { return _vnode('AndroidView', p, []); },
  platform_view: function(p) { return _vnode('PlatformView', p, []); },
  // Sensors
  biometric_auth: function(p) { return _vnode('BiometricAuth', p, []); },
  nfc_reader: function(p) { return _vnode('NFCReader', p, []); },
  bluetooth_scanner: function(p) { return _vnode('BluetoothScanner', p, []); },
  ar_view: function(p) { return _vnode('ARView', p, []); },
  // Foldable
  dual_fold_layout: function(p,c) { return _vnode('DualFoldLayout', p, c); },
  triple_fold_layout: function(p,c) { return _vnode('TripleFoldLayout', p, c); },
  foldable_scaffold: function(p,c) { return _vnode('FoldableScaffold', p, c); },
  two_pane_view: function(p,c) { return _vnode('TwoPaneView', p, c); },
  // Responsive
  adaptive_layout: function(p,c) { return _vnode('AdaptiveLayout', p, c); },
  breakpoint_builder: function(p,c) { return _vnode('BreakpointBuilder', p, c); },
  window_size_class_builder: function(p,c) { return _vnode('WindowSizeClassBuilder', p, c); },
  responsive_grid: function(p,c) { return _vnode('ResponsiveGrid', p, c); },
  adaptive_scaffold: function(p,c) { return _vnode('AdaptiveScaffold', p, c); },
  // Animation
  hero: function(p,c) { return _vnode('Hero', p, c); },
  animated_opacity: function(p,c) { return _vnode('AnimatedOpacity', p, c); },
  animated_align: function(p,c) { return _vnode('AnimatedAlign', p, c); },
  animated_cross_fade: function(p,c) { return _vnode('AnimatedCrossFade', p, c); },
  animated_switcher: function(p,c) { return _vnode('AnimatedSwitcher', p, c); },
  animated_size: function(p,c) { return _vnode('AnimatedSize', p, c); },
  fade_transition: function(p,c) { return _vnode('FadeTransition', p, c); },
  scale_transition: function(p,c) { return _vnode('ScaleTransition', p, c); },
  slide_transition: function(p,c) { return _vnode('SlideTransition', p, c); },
  rotation_transition: function(p,c) { return _vnode('RotationTransition', p, c); },
  tween_animation_builder: function(p,c) { return _vnode('TweenAnimationBuilder', p, c); },
  // State/Logic
  future_builder: function(p,c) { return _vnode('FutureBuilder', p, c); },
  stream_builder: function(p,c) { return _vnode('StreamBuilder', p, c); },
  value_listenable_builder: function(p,c) { return _vnode('ValueListenableBuilder', p, c); },
  layout_builder: function(p,c) { return _vnode('LayoutBuilder', p, c); },
  orientation_builder: function(p,c) { return _vnode('OrientationBuilder', p, c); },
  builder: function(p,c) { return _vnode('Builder', p, c); },
  // Theme
  theme: function(p,c) { return _vnode('Theme', p, c); },
  material_theme: function(p,c) { return _vnode('MaterialTheme', p, c); },
  cupertino_theme: function(p,c) { return _vnode('CupertinoTheme', p, c); },
  color_scheme: function(p) { return _vnode('ColorScheme', p, []); },
  text_theme: function(p) { return _vnode('TextTheme', p, []); },
  // Misc
  placeholder: function(p) { return _vnode('Placeholder', p, []); },
  lumex_logo: function(p) { return _vnode('LumexLogo', p, []); },
  glass: function(p,c) { var n = _vnode('Container', p, c); n.extraClass = 'lx-glass'; return n; },
  // Custom component lookup
  use: function(name, p, c) {
    if (_comps[name]) return { kind: name, props: p || {}, children: c || [] };
    return _vnode('Container', Object.assign({ _unknown: name }, p || {}), c || []);
  },
};

// Theme override
rt.theme = function(tokens) {
  applyTokens(tokens);
  return null;
};

// app.js API surface
rt.AppStore = AppStore;
rt.def = function(name, fn) {
  _comps[name] = function(props, children) {
    var node = fn();
    if (!node) return document.createTextNode('');
    return renderNode(node);
  };
};
rt.mount = function(nameOrNode) {
  if (typeof nameOrNode === 'string') {
    if (_comps[nameOrNode]) {
      var el = _comps[nameOrNode]({}, []);
      var root = document.getElementById('lumex-root');
      if (root && el) { root.innerHTML = ''; root.appendChild(el); }
    }
  } else {
    mount(nameOrNode);
  }
};

global.lx = rt;
global.rt = rt;

// ─────────────────────────────────────────────────────────────────────────────
// 10. Mount & Render
// ─────────────────────────────────────────────────────────────────────────────
function mount(tree) {
  var root = document.getElementById('lumex-root');
  if (!root) return;
  root.innerHTML = '';
  document.documentElement.setAttribute('data-platform', PLATFORM);
  document.documentElement.setAttribute('data-window-class', _windowClass);
  if (Array.isArray(tree)) {
    tree.forEach(function(node) {
      var el = renderNode(node);
      if (el) root.appendChild(el);
    });
  } else if (tree) {
    var el = renderNode(tree);
    if (el) root.appendChild(el);
  }
  _rerenderFoldAware();
  _installResizeHandles();
}

global.lxMount = mount;
global.lxRegisterComponent = function(name, fn) { _comps[name] = fn; };

// ─────────────────────────────────────────────────────────────────────────────
// 11. Post-mount utilities
// ─────────────────────────────────────────────────────────────────────────────
function _installResizeHandles() {
  document.querySelectorAll('[data-resizable]').forEach(function(el) {
    var handle = document.createElement('div');
    handle.className = 'lx-resize-handle';
    el.style.position = 'relative';
    el.appendChild(handle);
    var startX, startY, startW, startH;
    handle.addEventListener('mousedown', function(e) {
      startX = e.clientX; startY = e.clientY;
      startW = el.offsetWidth; startH = el.offsetHeight;
      function onMove(e) {
        el.style.width = (startW + e.clientX - startX) + 'px';
        el.style.height = (startH + e.clientY - startY) + 'px';
      }
      function onUp() {
        document.removeEventListener('mousemove', onMove);
        document.removeEventListener('mouseup', onUp);
      }
      document.addEventListener('mousemove', onMove);
      document.addEventListener('mouseup', onUp);
      e.preventDefault();
    });
  });
}

function _installFpsCounter(elId) {
  var el = document.getElementById(elId || 'lx-fps');
  if (!el) return;
  var last = performance.now(), frames = 0;
  function tick() {
    frames++;
    var now = performance.now();
    if (now - last >= 1000) {
      el.textContent = 'FPS: ' + frames;
      frames = 0; last = now;
    }
    requestAnimationFrame(tick);
  }
  requestAnimationFrame(tick);
}

function _installTerminal(elId) {
  var el = document.getElementById(elId || 'lx-terminal');
  if (!el) return;
  var orig = console.log;
  console.log = function() {
    orig.apply(console, arguments);
    var line = Array.from(arguments).join(' ');
    el.textContent += line + '\n';
    el.scrollTop = el.scrollHeight;
  };
}

global.lxFps = _installFpsCounter;
global.lxTerminal = _installTerminal;

// ─────────────────────────────────────────────────────────────────────────────
// 12. IDE Enhancements: resizable panels, menus, context menus
// ─────────────────────────────────────────────────────────────────────────────
(function() {
  var MENU_CSS = `
.lx-dropdown-menu,.lx-context-menu{position:fixed;background:var(--bg2,#252526);border:1px solid var(--border,#454545);border-radius:4px;padding:4px 0;min-width:180px;z-index:99999;box-shadow:0 4px 20px rgba(0,0,0,.5);font-size:12px}
.lx-menu-item{padding:5px 20px;color:var(--text,#ccc);cursor:pointer;white-space:nowrap;user-select:none}
.lx-menu-item:hover{background:var(--accent,#094771);color:#fff}
.lx-menu-item.disabled{opacity:.45;cursor:default;pointer-events:none}
.lx-menu-item .lx-menu-shortcut{float:right;opacity:.6;margin-left:24px}
.lx-menu-sep{height:1px;background:var(--border,#454545);margin:3px 0}
.lx-resize-h{position:absolute;top:0;right:0;width:4px;height:100%;cursor:ew-resize;z-index:50;background:transparent}
.lx-resize-h:hover,.lx-resize-h.dragging{background:var(--accent2,#007acc)}
.lx-resize-h-left{position:absolute;top:0;left:0;width:4px;height:100%;cursor:ew-resize;z-index:50;background:transparent}
.lx-resize-h-left:hover,.lx-resize-h-left.dragging{background:var(--accent2,#007acc)}
.lx-resize-v{position:absolute;top:0;left:0;right:0;height:4px;cursor:ns-resize;z-index:50;background:transparent}
.lx-resize-v:hover,.lx-resize-v.dragging{background:var(--accent2,#007acc)}
.lx-panel-collapsed{display:none!important}
`;
  var s = document.createElement('style'); s.textContent = MENU_CSS; document.head.appendChild(s);

  var MENUS = {
    File:['New File\tCtrl+N','New Window\tCtrl+Shift+N','---','Open File...\tCtrl+O','Open Folder...\tCtrl+K Ctrl+O','---','Save\tCtrl+S','Save As...\tCtrl+Shift+S','Save All\tCtrl+K S','---','Close Editor\tCtrl+W','Close Folder','---','Exit'],
    Edit:['Undo\tCtrl+Z','Redo\tCtrl+Y','---','Cut\tCtrl+X','Copy\tCtrl+C','Paste\tCtrl+V','---','Find\tCtrl+F','Replace\tCtrl+H','---','Find in Files\tCtrl+Shift+F','Replace in Files\tCtrl+Shift+H','---','Toggle Line Comment\tCtrl+/','Format Document\tShift+Alt+F'],
    Selection:['Select All\tCtrl+A','Expand Selection\tShift+Alt+→','Shrink Selection\tShift+Alt+←','---','Copy Line Up\tShift+Alt+↑','Copy Line Down\tShift+Alt+↓','Move Line Up\tAlt+↑','Move Line Down\tAlt+↓','---','Add Cursor Above\tCtrl+Alt+↑','Add Cursor Below\tCtrl+Alt+↓'],
    View:['Command Palette...\tCtrl+Shift+P','---','Explorer\tCtrl+Shift+E','Search\tCtrl+Shift+F','Source Control\tCtrl+Shift+G','Run & Debug\tCtrl+Shift+D','---','Terminal\tCtrl+`','Problems\tCtrl+Shift+M','Output','Debug Console','---','Word Wrap\tAlt+Z','Minimap','Breadcrumbs'],
    Go:['Back\tAlt+←','Forward\tAlt+→','---','Go to File...\tCtrl+P','Go to Symbol...\tCtrl+Shift+O','Go to Definition\tF12','Peek Definition\tAlt+F12','---','Go to Line...\tCtrl+G'],
    Run:['Start Debugging\tF5','Run Without Debugging\tCtrl+F5','Stop\tShift+F5','Restart\tCtrl+Shift+F5','---','Add Configuration...','Open Configurations'],
    Terminal:['New Terminal\tCtrl+Shift+`','Split Terminal','---','Run Active File','Run Selected Text','---','Clear'],
    Help:['Welcome','Show All Commands\tCtrl+Shift+P','Documentation','Release Notes','---','Check for Updates','About Lumex IDE']
  };
  var EDITOR_CTX = ['Go to Definition\tF12','Peek Definition\tAlt+F12','---','Cut\tCtrl+X','Copy\tCtrl+C','Paste\tCtrl+V','---','Format Document\tShift+Alt+F','Format Selection','---','Rename Symbol\tF2','---','Find References\tShift+F12','Change All Occurrences\tCtrl+F2'];
  var FILE_CTX = ['New File','New Folder','---','Open','Open to the Side','---','Rename\tF2','Delete\tDelete','---','Copy\tCtrl+C','Cut\tCtrl+X','Paste\tCtrl+V','---','Copy Path\tCtrl+K P','Copy Relative Path\tCtrl+K Ctrl+Shift+C','---','Reveal in File Explorer'];

  function closeMenus() { document.querySelectorAll('.lx-dropdown-menu,.lx-context-menu').forEach(function(m){m.remove();}); }

  function buildMenu(items) {
    var el = document.createElement('div');
    el.className = 'lx-dropdown-menu';
    items.forEach(function(item) {
      if (item === '---') { var sep = document.createElement('div'); sep.className = 'lx-menu-sep'; el.appendChild(sep); return; }
      var parts = item.split('\t'); var mi = document.createElement('div'); mi.className = 'lx-menu-item';
      var label = document.createTextNode(parts[0]); mi.appendChild(label);
      if (parts[1]) { var sc = document.createElement('span'); sc.className = 'lx-menu-shortcut'; sc.textContent = parts[1]; mi.appendChild(sc); }
      mi.addEventListener('mousedown', function(e){ e.stopPropagation(); closeMenus(); });
      el.appendChild(mi);
    });
    document.addEventListener('mousedown', function h(){ closeMenus(); document.removeEventListener('mousedown',h); }, {once:true});
    return el;
  }

  function showMenu(items, x, y) {
    closeMenus();
    var m = buildMenu(items);
    m.style.left = x + 'px'; m.style.top = y + 'px';
    document.body.appendChild(m);
    var r = m.getBoundingClientRect();
    if (r.right > window.innerWidth) m.style.left = (window.innerWidth - r.width - 4) + 'px';
    if (r.bottom > window.innerHeight) m.style.top = (y - r.height) + 'px';
  }

  function addResizeHandle(panel, side) {
    if (!panel) return;
    panel.style.position = 'relative';
    var h = document.createElement('div');
    h.className = side === 'right' ? 'lx-resize-h' : (side === 'left' ? 'lx-resize-h-left' : 'lx-resize-v');
    panel.appendChild(h);
    var startPos, startSize;
    h.addEventListener('mousedown', function(e) {
      e.preventDefault(); h.classList.add('dragging');
      startPos = side === 'top' ? e.clientY : e.clientX;
      startSize = side === 'top' ? panel.offsetHeight : panel.offsetWidth;
      document.body.style.cursor = side === 'top' ? 'ns-resize' : 'ew-resize';
      document.body.style.userSelect = 'none';
      function onMove(e) {
        var delta = (side === 'top') ? (startPos - e.clientY) : (side === 'right' ? e.clientX - startPos : startPos - e.clientX);
        var min = side === 'top' ? 60 : 100; var max = side === 'top' ? 600 : 700;
        var newSize = Math.max(min, Math.min(max, startSize + delta));
        if (side === 'top') panel.style.height = newSize + 'px'; else panel.style.width = newSize + 'px';
      }
      function onUp() { h.classList.remove('dragging'); document.body.style.cursor = ''; document.body.style.userSelect = ''; document.removeEventListener('mousemove', onMove); document.removeEventListener('mouseup', onUp); }
      document.addEventListener('mousemove', onMove); document.addEventListener('mouseup', onUp);
    });
  }

  function enhanceIde() {
    // ── Resizable panels ──────────────────────────────────────────────────
    var leftPane = document.getElementById('left-dock-pane');
    var rightPane = document.getElementById('assistant-pane');
    var editorPane = document.getElementById('editor-pane');
    addResizeHandle(leftPane, 'right');
    addResizeHandle(rightPane, 'left');
    // Terminal panel (second child of editor-pane)
    if (editorPane && editorPane.children.length > 1) {
      var termPanel = editorPane.children[editorPane.children.length - 1];
      termPanel.style.flexShrink = '0';
      if (!termPanel.style.height) termPanel.style.height = '220px';
      addResizeHandle(termPanel, 'top');
    }

    // ── Collapsible left panel via activity bar ───────────────────────────
    var actBar = document.getElementById('activity-bar');
    if (actBar && leftPane) {
      var lastBtn = null;
      actBar.querySelectorAll('.lx-btn').forEach(function(btn) {
        btn.addEventListener('click', function(e) {
          e.stopPropagation();
          if (btn === lastBtn && leftPane.style.display !== 'none') {
            leftPane.style.display = 'none';
            btn.style.borderLeft = '';
          } else {
            leftPane.style.display = '';
            if (lastBtn) lastBtn.style.borderLeft = '';
            btn.style.borderLeft = '2px solid var(--accent2,#007acc)';
            lastBtn = btn;
          }
        });
      });
    }

    // ── Collapsible right panel ───────────────────────────────────────────
    var topNavBtns = document.querySelectorAll('#top-nav .lx-btn, #ide-top-nav .lx-btn');
    // Right dock toggle via phone/cloud/usb buttons in TopNav handled naturally

    // ── Menu bar dropdowns ────────────────────────────────────────────────
    var menuBar = document.getElementById('ide-menu-bar');
    if (menuBar) {
      menuBar.querySelectorAll('.lx-btn').forEach(function(btn) {
        var label = btn.textContent.trim().replace(/\s+/g,'');
        if (!MENUS[label]) return;
        btn.addEventListener('click', function(e) {
          e.stopPropagation();
          var r = btn.getBoundingClientRect();
          showMenu(MENUS[label], r.left, r.bottom + 2);
        });
      });
    }

    // ── Editor context menu ───────────────────────────────────────────────
    if (editorPane) {
      editorPane.addEventListener('contextmenu', function(e) {
        e.preventDefault(); e.stopPropagation();
        var m = buildMenu(EDITOR_CTX); m.className = 'lx-context-menu';
        m.style.left = e.clientX + 'px'; m.style.top = e.clientY + 'px';
        document.body.appendChild(m);
        var r = m.getBoundingClientRect();
        if (r.right > window.innerWidth) m.style.left = (e.clientX - r.width) + 'px';
        if (r.bottom > window.innerHeight) m.style.top = (e.clientY - r.height) + 'px';
        document.addEventListener('mousedown', function h(){ m.remove(); document.removeEventListener('mousedown',h); }, {once:true});
      });
    }

    // ── File tree context menu ────────────────────────────────────────────
    var fileTree = document.getElementById('file-tree');
    if (fileTree) {
      fileTree.addEventListener('contextmenu', function(e) {
        e.preventDefault(); e.stopPropagation();
        var m = buildMenu(FILE_CTX); m.className = 'lx-context-menu';
        m.style.left = e.clientX + 'px'; m.style.top = e.clientY + 'px';
        document.body.appendChild(m);
        var r = m.getBoundingClientRect();
        if (r.right > window.innerWidth) m.style.left = (e.clientX - r.width) + 'px';
        if (r.bottom > window.innerHeight) m.style.top = (e.clientY - r.height) + 'px';
        document.addEventListener('mousedown', function h(){ m.remove(); document.removeEventListener('mousedown',h); }, {once:true});
      });
    }

    // ── Keyboard shortcut: Escape closes menus ────────────────────────────
    document.addEventListener('keydown', function(e) { if (e.key === 'Escape') closeMenus(); });
  }

  // Run after first paint so DOM is ready
  if (document.readyState === 'complete') { setTimeout(enhanceIde, 50); }
  else { window.addEventListener('load', function(){ setTimeout(enhanceIde, 50); }); }
  global.lxEnhanceIde = enhanceIde;
})();

})(window);
"#;
