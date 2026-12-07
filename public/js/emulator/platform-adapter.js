class PlatformAdapter {
    /** @param {string} target  –  Lumex canonical target name */
    constructor(target) {
        this.target = target || 'Android';
        this._spec = PlatformAdapter._specFor(this.target);
    }

    /** Factory: returns a PlatformAdapter for a canonical Lumex target string. */
    static forTarget(target) {
        return new PlatformAdapter(target);
    }

    /** Factory: returns a PlatformAdapter derived from a compiled native_ui_theme. */
    static fromTheme(nativeUiTheme) {
        const adapter = new PlatformAdapter(nativeUiTheme.target || 'Android');
        if (nativeUiTheme.tokens) {
            adapter._spec.tokens = Object.assign({}, adapter._spec.tokens, nativeUiTheme.tokens);
        }
        if (nativeUiTheme.navigationStyle || nativeUiTheme.navigation) {
            adapter._spec.navigationStyle = nativeUiTheme.navigationStyle || nativeUiTheme.navigation;
        }
        if (nativeUiTheme.capabilities) {
            adapter._spec.capabilities = Object.assign({}, adapter._spec.capabilities, nativeUiTheme.capabilities);
        }
        return adapter;
    }

    // ── Core token database ─────────────────────────────────────────────────
    static _specFor(target) {
        const T = target.toLowerCase();
        // Android / Material 3
        if (T === 'android' || T.startsWith('android')) return {
            platform: 'android', family: 'material3', layout: 'stack', density: 'mobile',
            engine: 'Material 3 / Android',
            navigationStyle: 'gesture',         // Android 10+ default: gesture nav
            safeAreaTop: 28, safeAreaBottom: 24, safeAreaLeft: 0, safeAreaRight: 0,
            tokens: {
                accent: '#a5b4fc', accentVariant: '#6d28d9',
                surface: '#1e1b4b', background: '#0f0a2e',
                text: '#e0e7ff', muted: '#818cf8', border: '#3730a3',
                radius: '14px', font: 'Roboto, system-ui, sans-serif',
                density: 'medium',  // md.sys.state: compact/medium/expanded
            },
            capabilities: { status_bar: true, window_controls: false, touch: true, pointer: false, foldable: false }
        };
        // iOS / Cupertino
        if (T === 'ios' || T.startsWith('ios')) return {
            platform: 'ios', family: 'cupertino', layout: 'stack', density: 'mobile',
            engine: 'UIKit / iOS',
            navigationStyle: 'swipe-back',
            safeAreaTop: 59, safeAreaBottom: 34, safeAreaLeft: 0, safeAreaRight: 0,
            tokens: {
                accent: '#38bdf8', accentVariant: '#0ea5e9',
                surface: '#0c1a2e', background: '#061020',
                text: '#f1f5f9', muted: '#7dd3fc', border: '#1e3a5f',
                radius: '20px', font: 'SF Pro Text, -apple-system, BlinkMacSystemFont, sans-serif',
                density: 'expanded',
            },
            capabilities: { status_bar: true, window_controls: false, touch: true, pointer: false, foldable: false }
        };
        // HarmonyOS / ArkUI
        if (T === 'harmonyos' || T.startsWith('harmony')) return {
            platform: 'harmonyos', family: 'arkui', layout: 'stack', density: 'mobile',
            engine: 'ArkUI / HarmonyOS',
            navigationStyle: 'gesture',
            safeAreaTop: 32, safeAreaBottom: 28, safeAreaLeft: 0, safeAreaRight: 0,
            tokens: {
                accent: '#22d3ee', accentVariant: '#06b6d4',
                surface: '#0a2030', background: '#05111a',
                text: '#e0f7fa', muted: '#67e8f9', border: '#164e63',
                radius: '18px', font: 'HarmonyOS Sans, system-ui, sans-serif',
                density: 'medium',
            },
            capabilities: { status_bar: true, window_controls: false, touch: true, pointer: false, foldable: true }
        };
        // Windows / WinUI 3 / Fluent
        if (T === 'windows' || T.startsWith('win')) return {
            platform: 'windows', family: 'fluent', layout: 'split-pane', density: 'desktop',
            engine: 'WinUI 3 / Windows',
            navigationStyle: 'breadcrumb',
            safeAreaTop: 32, safeAreaBottom: 0, safeAreaLeft: 0, safeAreaRight: 0,
            tokens: {
                accent: '#60a5fa', accentVariant: '#3b82f6',
                surface: '#0f1a2e', background: '#080f1c',
                text: '#dbeafe', muted: '#93c5fd', border: '#1e3a5f',
                radius: '4px', font: 'Segoe UI Variable, Segoe UI, system-ui, sans-serif',
                density: 'compact',
            },
            capabilities: { status_bar: false, window_controls: true, touch: false, pointer: true, foldable: false }
        };
        // macOS / AppKit
        if (T === 'macos' || T.startsWith('mac')) return {
            platform: 'macos', family: 'appkit', layout: 'split-pane', density: 'desktop',
            engine: 'AppKit / macOS',
            navigationStyle: 'sidebar',
            safeAreaTop: 28, safeAreaBottom: 0, safeAreaLeft: 0, safeAreaRight: 0,
            tokens: {
                accent: '#c084fc', accentVariant: '#9333ea',
                surface: '#1a0a2e', background: '#0d0518',
                text: '#f3e8ff', muted: '#d8b4fe', border: '#44116a',
                radius: '10px', font: 'SF Pro Text, -apple-system, BlinkMacSystemFont, sans-serif',
                density: 'compact',
            },
            capabilities: { status_bar: false, window_controls: true, touch: false, pointer: true, foldable: false }
        };
        // Linux / GTK
        if (T === 'linux') return {
            platform: 'linux', family: 'gtk', layout: 'split-pane', density: 'desktop',
            engine: 'GTK / Linux',
            navigationStyle: 'sidebar',
            safeAreaTop: 36, safeAreaBottom: 0, safeAreaLeft: 0, safeAreaRight: 0,
            tokens: {
                accent: '#fbbf24', accentVariant: '#f59e0b',
                surface: '#1c1a0a', background: '#100f04',
                text: '#fef9c3', muted: '#fde68a', border: '#713f12',
                radius: '8px', font: 'Inter, system-ui, sans-serif',
                density: 'compact',
            },
            capabilities: { status_bar: false, window_controls: true, touch: false, pointer: true, foldable: false }
        };
        if (T === 'chrome' || T === 'web-chrome') return PlatformAdapter._browserSpec(
            'web', 'chromium', 'Chrome / Web',
            { accent: '#4285f4', accentVariant: '#1a73e8', surface: '#f1f3f4', background: '#ffffff', text: '#202124', muted: '#5f6368', border: '#dadce0' },
            'Arial, system-ui, sans-serif'
        );
        if (T === 'safari' || T === 'web-safari') return PlatformAdapter._browserSpec(
            'web', 'webkit', 'Safari / WebKit',
            { accent: '#007aff', accentVariant: '#0062cc', surface: '#f5f5f7', background: '#ffffff', text: '#1d1d1f', muted: '#6e6e73', border: '#d2d2d7' },
            '-apple-system, BlinkMacSystemFont, "Segoe UI", sans-serif'
        );
        if (T === 'firefox' || T === 'web-firefox') return PlatformAdapter._browserSpec(
            'web', 'gecko', 'Firefox / Gecko',
            { accent: '#ff7139', accentVariant: '#e6602f', surface: '#f9f9fa', background: '#ffffff', text: '#20123a', muted: '#6b5e7a', border: '#e0dce6' },
            'Inter, system-ui, sans-serif'
        );
        if (T === 'edge' || T === 'web-edge') return PlatformAdapter._browserSpec(
            'web', 'edgechromium', 'Edge / Chromium',
            { accent: '#0f6cbd', accentVariant: '#005a9e', surface: '#f3f4f6', background: '#ffffff', text: '#172b4d', muted: '#5e6c84', border: '#dfe1e5' },
            '"Segoe UI", system-ui, sans-serif'
        );
        if (T === 'pwa') return PlatformAdapter._browserSpec(
            'web', 'chromium', 'PWA / Web',
            { accent: '#6366f1', accentVariant: '#4f46e5', surface: '#eef2ff', background: '#ffffff', text: '#111827', muted: '#4b5563', border: '#d9ddf5' },
            'Inter, system-ui, sans-serif'
        );
        // Web / Progressive Web App
        if (T === 'web' || T === 'pwa' || T.startsWith('web')) return {
            platform: 'web', family: 'chromium', layout: 'browser', density: 'web',
            engine: 'Chromium / Web',
            navigationStyle: 'browser-chrome',
            safeAreaTop: 48, safeAreaBottom: 0, safeAreaLeft: 0, safeAreaRight: 0,
            tokens: {
                accent: '#f97316', accentVariant: '#ea580c',
                surface: '#0f1a10', background: '#050c06',
                text: '#ecfdf5', muted: '#86efac', border: '#14532d',
                radius: '10px', font: 'Inter, system-ui, sans-serif',
                density: 'fluid',
            },
            capabilities: { status_bar: false, window_controls: false, touch: true, pointer: true, foldable: false }
        };
        // Embedded / Bare-metal
        if (T === 'embedded' || T.startsWith('embed')) return {
            platform: 'embedded', family: 'embedded', layout: 'terminal', density: 'embedded',
            engine: 'Zero-GC / Embedded',
            navigationStyle: 'none',
            safeAreaTop: 0, safeAreaBottom: 0, safeAreaLeft: 0, safeAreaRight: 0,
            tokens: {
                accent: '#4ade80', accentVariant: '#22c55e',
                surface: '#021a06', background: '#010d03',
                text: '#dcfce7', muted: '#86efac', border: '#14532d',
                radius: '2px', font: 'ui-monospace, SFMono-Regular, Consolas, monospace',
                density: 'minimal',
            },
            capabilities: { status_bar: false, window_controls: false, touch: false, pointer: false, foldable: false }
        };
        // Default / Lumex custom
        return {
            platform: 'custom', family: 'lumex', layout: 'stack', density: 'mobile',
            engine: 'Lumex Runtime',
            navigationStyle: 'gesture',
            safeAreaTop: 24, safeAreaBottom: 16, safeAreaLeft: 0, safeAreaRight: 0,
            tokens: {
                accent: '#818cf8', accentVariant: '#6366f1',
                surface: '#0f172a', background: '#020617',
                text: '#e2e8f0', muted: '#94a3b8', border: '#334155',
                radius: '12px', font: 'Inter, system-ui, sans-serif',
                density: 'medium',
            },
            capabilities: { status_bar: true, window_controls: false, touch: true, pointer: false, foldable: false }
        };
    }

    static _browserSpec(platform, family, engine, tokens, font) {
        return {
            platform: 'web',
            family,
            layout: 'browser',
            density: 'web',
            engine,
            navigationStyle: 'browser-chrome',
            safeAreaTop: 0, safeAreaBottom: 0, safeAreaLeft: 0, safeAreaRight: 0,
            tokens: { ...tokens, radius: '8px', font, density: 'fluid' },
            capabilities: { status_bar: false, window_controls: false, touch: true, pointer: true, foldable: false }
        };
    }

    /** Returns the full token spec for this adapter. */
    get spec() { return this._spec; }

    /** Returns just the CSS token map ready for `setProperty`. */
    get cssTokens() {
        const t = this._spec.tokens;
        return {
            '--emu-accent':         t.accent,
            '--emu-accent-variant': t.accentVariant,
            '--emu-surface':        t.surface,
            '--emu-bg':             t.background,
            '--emu-text':           t.text,
            '--emu-muted':          t.muted,
            '--emu-border':         t.border,
            '--emu-radius':         t.radius,
            '--emu-font':           t.font,
            '--emu-density':        t.density || this._spec.density,
            '--emu-safe-top':       this._spec.safeAreaTop + 'px',
            '--emu-safe-bottom':    this._spec.safeAreaBottom + 'px',
            '--emu-safe-left':      this._spec.safeAreaLeft + 'px',
            '--emu-safe-right':     this._spec.safeAreaRight + 'px',
        };
    }

    /**
     * Apply this adapter's tokens, safe-area insets, and platform data-attrs
     * to the given DOM element (the emulator device frame or screen root).
     * @param {HTMLElement} frame
     */
    apply(frame) {
        if (!frame) return;
        // Data attributes for CSS selectors and chrome rendering
        frame.dataset.nativePlatform  = this._spec.platform;
        frame.dataset.nativeFamily    = this._spec.family;
        frame.dataset.nativeLayout    = this._spec.layout;
        frame.dataset.nativeDensity   = this._spec.density;
        frame.dataset.nativeNav       = this._spec.navigationStyle;
        frame.dataset.nativeSource    = 'lumex-platform-adapter';
        // CSS custom properties; device packs own their own safe-area insets.
        const hasDevicePack = frame.dataset.pack === '1';
        for (const [prop, val] of Object.entries(this.cssTokens)) {
            if (hasDevicePack && prop.startsWith('--emu-safe-')) continue;
            frame.style.setProperty(prop, val);
        }
        if (!hasDevicePack) {
            const screen = frame.querySelector('#emuScreen') || frame;
            screen.style.paddingTop    = `var(--emu-safe-top, ${this._spec.safeAreaTop}px)`;
            screen.style.paddingBottom = `var(--emu-safe-bottom, ${this._spec.safeAreaBottom}px)`;
            screen.style.paddingLeft   = `var(--emu-safe-left, 0px)`;
            screen.style.paddingRight  = `var(--emu-safe-right, 0px)`;
        }
        // Navigation-chrome class toggling
        frame.classList.toggle('nav-gesture',   this._spec.navigationStyle === 'gesture');
        frame.classList.toggle('nav-swipe',     this._spec.navigationStyle === 'swipe-back');
        frame.classList.toggle('nav-sidebar',   this._spec.navigationStyle === 'sidebar');
        frame.classList.toggle('nav-browser',   this._spec.navigationStyle === 'browser-chrome');
        frame.classList.toggle('nav-breadcrumb',this._spec.navigationStyle === 'breadcrumb');
        frame.classList.toggle('nav-none',      this._spec.navigationStyle === 'none');
    }

    /**
     * Build a native_ui_theme-shaped object matching server format.
     * Useful for seeding the emulator state when no compile response is available.
     */
    toTheme() {
        return {
            version: 'lumex-ui-theme/1',
            source:  'lumex-platform-adapter',
            target:  this.target,
            platform: this._spec.platform,
            family:   this._spec.family,
            layout:   this._spec.layout,
            density:  this._spec.density,
            engine:   this._spec.engine,
            tokens:   this._spec.tokens,
            capabilities: this._spec.capabilities,
            safeArea: {
                top:    this._spec.safeAreaTop,
                bottom: this._spec.safeAreaBottom,
                left:   this._spec.safeAreaLeft,
                right:  this._spec.safeAreaRight,
            }
        };
    }

    toString() {
        return `PlatformAdapter<${this.target} / ${this._spec.family}>`;
    }
}

// ─────────────────────────────────────────────────────────────────────────
// Expose globally for Lumex scaffold code, plugins, and DevTools console
window.LumexPlatformAdapter = PlatformAdapter;
// ─────────────────────────────────────────────────────────────────────────

