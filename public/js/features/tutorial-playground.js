function playgroundCode() {
    const area = document.getElementById('lessonPlayground');
    return area ? area.value : (activeLesson ? annotateCode(activeLesson.code) : '');
}

function setPlaygroundStatus(text) {
    const el = document.getElementById('playgroundStatus');
    if (el) el.innerText = text;
}

function resetPlayground() {
    if (!activeLesson) return;
    const code = annotateCode(activeLesson.code);
    const area = lessonDom('lessonPlayground');
    if (area) area.value = code;
    playgroundSource = code;
    updateLessonLineCount(code);
    setPlaygroundStatus('Reset to lesson source');
}

function insertPlayground() {
    if (!activeLesson) return;
    const code = playgroundCode();
    const editor = lessonDom('codeEditor');
    if (editor) editor.value = code;
    try {
        renderLessonEmulatorPreview(code, activeLesson);
    } catch (error) {
        logToConsole(`[Tutorial Preview] ${error.message}`);
    }
    const fileName = lessonDom('activeFileName');
    if (fileName) fileName.textContent = `playground/${activeLesson.id}.lumex`;
    closeLessonModal();
    logToConsole(`[Playground] Inserted edited ${activeLesson.id}.lumex into editor (${lessonLineCount(code)} lines).`);
}

async function compilePlayground() {
    const code = playgroundCode();
    const target = lessonDom('targetSelect')?.value || 'native';
    setPlaygroundStatus('Compiling...');
    logToConsole(`[Playground] Compiling edited source for '${target}'...`);
    try {
        const res = await fetch('/api/compile', {
            method: 'POST',
            headers: { 'Content-Type': 'application/json' },
            body: JSON.stringify({ code, target })
        });
        const data = await res.json();
        (Array.isArray(data.diagnostics) ? data.diagnostics : []).forEach(d => logToConsole(`[Playground Diagnostic] ${d}`));
        if (data.success === false) {
            setPlaygroundStatus('Compile failed');
            return;
        }
        if (data.execution_output) logToConsole(`[Playground Output]\n${data.execution_output}`);
        const status = data.output_binary_size_bytes > 0
            ? `Compiled · ${data.output_binary_size_bytes} bytes · .lumexb bundle target`
            : 'Validated and interpreted · Edition 2.0 .lumex source';
        logToConsole(`[Playground] AST nodes: ${data.ast_nodes} | ${status}`);
        setPlaygroundStatus(status);
    } catch (e) {
        logToConsole(`[Playground Compile Error] ${e.message}`);
        setPlaygroundStatus('Compile failed');
    }
}

function ensureEmulatorVisible() {
    const dock = document.getElementById('dockRight');
    if (dock && dock.classList.contains('collapsed')) toggleDock('dockRight');
    switchRightTab('emulator');
    openFloatingEmulator();
}

function renderLessonEmulatorPreview(code, lesson) {
    const root = document.getElementById('emuLumexRoot');
    const title = document.getElementById('emuAppTitle');
    if (!root || !title) return;

    const tokens = [...code.matchAll(/\/\*[\s\S]*?\*\/|\/\/[^\r\n]*|"(?:\\.|[^"\\])*"|'(?:\\.|[^'\\])*'|[A-Za-z_]\w*|\d+(?:\.\d+)?|=>|\S/g)]
        .map(match => match[0])
        .filter(token => !token.startsWith('//') && !token.startsWith('/*'));
    const screenIndex = tokens.findIndex(token => token === 'screen' || token === 'ui' || token === 'adaptive');
    const vars = Object.fromEntries([...code.matchAll(/\b(?:let|state)\s+([A-Za-z_]\w*)(?:\s*:\s*[\w<>, ]+)?\s*=\s*("[^"]*"|'[^']*'|[^\n;]+)/g)]
        .map(match => [match[1], match[2].trim().replace(/^["']|["']$/g, '')]));
    root.replaceChildren();

    if (screenIndex < 0) {
        title.textContent = lesson ? localizedLesson(lesson, 'titles') : 'Lumex Preview';
        root.textContent = 'No screen or ui declaration found in the current Lumex source.';
        root.className = 'text-slate-400 p-3';
        return;
    }

    const screenName = tokens[screenIndex + 1] || 'Lumex Screen';
    title.textContent = screenName;
    const bodyStart = tokens.indexOf('{', screenIndex + 2);
    const matchingBrace = (start, end) => {
        let depth = 0;
        for (let index = start; index < end; index++) {
            if (tokens[index] === '{') depth++;
            if (tokens[index] === '}' && --depth === 0) return index;
        }
        return -1;
    };
    const bodyEnd = matchingBrace(bodyStart, tokens.length);
    if (bodyStart < 0 || bodyEnd < 0) {
        root.textContent = `Could not find the body for ${screenName}.`;
        root.className = 'text-rose-300 p-3';
        return;
    }

    const widgetCatalog = window.LUMEX_WIDGET_CATALOG?.widgets || [];
    const widgetByName = new Map();
    widgetCatalog.forEach(widget => {
        widgetByName.set(widget.name, widget);
        widgetByName.set(widget.lumexCall, widget);
    });
    const materialIconByKey = new Map();
    (window.LUMEX_WIDGET_CATALOG?.materialIcons?.icons || []).forEach(icon => {
        materialIconByKey.set(icon.name, icon);
        materialIconByKey.set(icon.lumexConstant, icon);
        materialIconByKey.set(icon.iconName, icon);
        materialIconByKey.set(icon.codepointHex, icon);
    });
    const materialColorByKey = new Map();
    const materialColorCss = hex => {
        const value = String(hex || '').replace('#', '').toUpperCase();
        if (value.length === 8) {
            const alpha = Number.parseInt(value.slice(0, 2), 16) / 255;
            const red = Number.parseInt(value.slice(2, 4), 16);
            const green = Number.parseInt(value.slice(4, 6), 16);
            const blue = Number.parseInt(value.slice(6, 8), 16);
            return `rgba(${red}, ${green}, ${blue}, ${Number(alpha.toFixed(3))})`;
        }
        return `#${value}`;
    };
    const linkMaterialColor = (record, name) => {
        const entry = { ...record, name, css: materialColorCss(record.hex) };
        materialColorByKey.set(name, entry);
        materialColorByKey.set(record.lumexConstant, entry);
        return entry;
    };
    (window.LUMEX_WIDGET_CATALOG?.materialColors?.colors || []).forEach(color => {
        linkMaterialColor(color, color.name);
    });
    (window.LUMEX_WIDGET_CATALOG?.materialColors?.swatches || []).forEach(swatch => {
        const base = linkMaterialColor({ ...swatch, hex: swatch.baseHex }, swatch.name);
        base.lumexConstant = swatch.lumexConstant;
        materialColorByKey.set(swatch.lumexConstant, base);
        swatch.shades.forEach(shade => {
            const entry = linkMaterialColor(shade, shade.name);
            materialColorByKey.set(shade.indexExpression, entry);
        });
    });
    const resolveMaterialIcon = value => {
        const token = String(value ?? '').trim();
        return materialIconByKey.get(token) || materialIconByKey.get(token.replace(/^Icons\./, '')) || null;
    };
    const resolveMaterialColor = value => {
        const token = String(value ?? '').trim();
        if (token.startsWith('#')) {
            return { name: token, lumexConstant: token, hex: token, css: materialColorCss(token), kind: 'hex' };
        }
        return materialColorByKey.get(token)
            || materialColorByKey.get(token.replace(/^Colors\./, ''))
            || materialColorByKey.get(token.replace(/^Colors\./, '').replace(/\.shade(\d+)$/, '[$1]'))
            || null;
    };
    const widgetPresets = {
        layout: ['div', 'flex flex-col gap-2 rounded-lg border border-slate-800 bg-slate-900/60 p-2'],
        row: ['div', 'flex flex-wrap items-center gap-2'],
        grid: ['div', 'grid grid-cols-1 gap-2 sm:grid-cols-2'],
        stack: ['div', 'relative min-h-20 rounded border border-dashed border-slate-700 p-2'],
        text: ['div', 'text-slate-100'],
        input: ['input', 'w-full rounded border border-slate-700 bg-slate-950 px-3 py-2 text-slate-100'],
        select: ['select', 'w-full rounded border border-slate-700 bg-slate-950 px-3 py-2 text-slate-100'],
        button: ['button', 'w-full rounded-lg bg-indigo-600 px-3 py-2 text-white hover:bg-indigo-500'],
        checkbox: ['input', 'h-4 w-4 accent-indigo-500'],
        slider: ['input', 'w-full accent-indigo-500'],
        list: ['ul', 'space-y-1'],
        navigation: ['nav', 'flex flex-wrap items-center gap-2 rounded-lg border border-slate-700 bg-slate-900 px-3 py-2'],
        overlay: ['div', 'rounded-lg border border-indigo-700 bg-slate-900 p-3 shadow-xl'],
        feedback: ['div', 'rounded-lg border border-slate-700 bg-slate-800 p-2 text-slate-300'],
        display: ['div', 'flex items-center gap-2 rounded border border-slate-700 bg-slate-900 px-2 py-1'],
        canvas: ['canvas', 'h-32 w-full rounded border border-slate-700 bg-slate-950'],
        media: ['div', 'aspect-video w-full rounded border border-slate-700 bg-slate-950 text-center text-slate-400'],
        sliver: ['div', 'rounded border border-dashed border-slate-600 bg-slate-900/70 p-2'],
        agi: ['div', 'rounded-lg border border-fuchsia-700 bg-fuchsia-950/30 p-2 text-fuchsia-100'],
        default: ['div', 'rounded-lg border border-slate-700 bg-slate-900 p-3 text-slate-100']
    };
    const widgetFamily = (name, spec) => {
        if (/^(AppBar|NavigationBar|Tabs|TabBar|Drawer|DrawerTile|BottomAppBar|NavRail|FluentCommandBar|MacosToolbar|NavigationBar)/.test(name)) return 'navigation';
        if (/(Button|Btn|IconBtn|TextBtn|OutlinedBtn|FloatingActionBtn)$/.test(name)) return 'button';
        if (/(TextField|AutocompleteInput|SearchBar|Form|Input|Picker|SignaturePad)$/.test(name)) return 'input';
        if (/(Checkbox|Switch|RadioGroup|RangeSlider|Slider)$/.test(name)) return name === 'Checkbox' ? 'checkbox' : 'slider';
        if (/(Dropdown|PopupMenu|Menu)$/.test(name)) return 'select';
        if (/(Text|RichText|SelectableText|MarkdownView)$/.test(name)) return 'text';
        if (/(Image|Icon|Avatar|Badge|Chip|QrView|Barcode|ProgressIndicator|LinearProgress|CircularProgress)$/.test(name)) return 'display';
        if (/(ListView|GridView|ListTile|DataTable|TreeView|ReorderableList|CarouselSlider)$/.test(name)) return 'list';
        if (/(Scaffold|Container|Column|Row|SplitRow|Wrap|Flex|Padding|Align|Center|SizedBox|ConstrainedBox|AspectRatio|FittedBox|Expanded|Flexible|SplitPane|LayoutBuilder|SafeArea|Stack)$/.test(name)) return name === 'Stack' ? 'stack' : 'layout';
        if (/Sliver|CustomScrollView/.test(name)) return 'sliver';
        if (/agi_|Agi|AGI/.test(name)) return 'agi';
        if (/(Canvas|CustomPaint|RepaintBoundary|ShaderMask)/.test(name)) return 'canvas';
        if (/(WebView|VideoPlayer|MapView|Camera|Audio|Chart|Lottie|Rive)/.test(name)) return 'media';
        if (/Dialog|BottomSheet|SnackBar|Tooltip|Banner|Overlay|Drawer/.test(name)) return 'overlay';
        if (/Progress|RefreshIndicator|Skeleton|Shimmer/.test(name)) return 'feedback';
        const category = String(spec?.category || '').toLowerCase();
        if (['layout', 'navigation', 'display', 'input', 'feedback', 'overlay'].includes(category)) return category;
        if (String(spec?.library || '') === 'cupertino') return 'input';
        return 'default';
    };
    const widgetStyle = (name, spec) => {
        const family = widgetFamily(name, spec);
        const preset = widgetPresets[family] || widgetPresets.default;
        if (name === 'Row' || name === 'NavigationBar' || name === 'Tabs' || name === 'AppBar') return widgetPresets.row;
        if (name === 'GridView') return widgetPresets.grid;
        if (name === 'Divider') return ['hr', 'border-slate-700'];
        if (name === 'Spacer') return ['div', 'h-3'];
        if (name === 'Badge' || name === 'Chip') return ['span', 'inline-flex w-fit rounded-full bg-indigo-950 px-2 py-1 text-indigo-200'];
        if (name === 'SwitchTile' || name === 'Switch') return ['input', 'h-4 w-4 accent-indigo-500'];
        if (name === 'Slider' || name === 'RangeSlider') return widgetPresets.slider;
        return preset;
    };
    const matchingParen = (start, end) => {
        let depth = 0;
        for (let index = start; index < end; index++) {
            if (tokens[index] === '(') depth++;
            if (tokens[index] === ')' && --depth === 0) return index;
        }
        return -1;
    };
    const widgetText = (start, end) => {
        let argumentEnd = end;
        let depth = 0;
        for (let index = start; index < end; index++) {
            if ('([{'.includes(tokens[index])) depth++;
            if (')]}'.includes(tokens[index])) depth--;
            if (tokens[index] === ',' && depth === 0) {
                argumentEnd = index;
                break;
            }
        }
        let argument = tokens.slice(start, argumentEnd);
        if (argument[1] === ':') argument = argument.slice(2);
        const literals = argument.filter(token => /^["']/.test(token)).map(token => token.slice(1, -1));
        const references = [];
        for (let index = 0; index < argument.length; index++) {
            if (argument[index] === '.' && argument[index + 1]) references.push(argument[index + 1]);
        }
        if (!literals.length && !references.length && argument[0] && /^[A-Za-z_]\w*$/.test(argument[0])) references.push(argument[0]);
        const values = references.map(name => vars[name] || name);
        return literals.length ? `${literals[0]}${values.join(' ')}` : values[0] || '';
    };
    const toCamel = key => key.replace(/_([a-z])/g, (_, character) => character.toUpperCase());
    const tokenValue = token => {
        if (!token) return '';
        if (/^["']/.test(token)) return token.slice(1, -1);
        if (/^-?\d+(?:\.\d+)?$/.test(token) || token === 'true' || token === 'false') return token;
        return vars[token] || token;
    };
    const joinArgumentTokens = tokens => {
        let joined = '';
        for (const token of tokens) {
            if (token === '.' || token === '[' || token === ']') {
                joined = joined.replace(/\s+$/, '') + token;
                continue;
            }
            const needsSpace = joined && !/[.[]$/.test(joined);
            joined += (needsSpace ? ' ' : '') + token;
        }
        return joined;
    };
    const widgetArguments = (start, end) => {
        const named = {};
        const positional = [];
        let segment = [];
        const flush = () => {
            if (!segment.length) return;
            if (segment[1] === ':' && segment.length >= 3) {
                named[toCamel(segment[0])] = tokenValue(joinArgumentTokens(segment.slice(2)));
            } else {
                positional.push(tokenValue(joinArgumentTokens(segment)));
            }
            segment = [];
        };
        for (let index = start; index < end; index++) {
            if (tokens[index] === ',' && segment.length) {
                flush();
                continue;
            }
            segment.push(tokens[index]);
        }
        flush();
        for (const [key, value] of Object.entries(named)) vars[key] = value;
        return { named, positional };
    };
    const argumentValue = (args, keys, fallback = '') => {
        for (const key of keys) {
            if (args.named[key] !== undefined) return args.named[key];
        }
        return args.positional[0] ?? fallback;
    };
    const renderWidgets = (start, end, parent) => {
        for (let index = start; index < end; index++) {
            const widget = tokens[index];
            const spec = widgetByName.get(widget);
            if (!spec && !/^[A-Z][A-Za-z0-9]*$/.test(widget)) continue;
            const hasArguments = tokens[index + 1] === '(';
            if (!hasArguments && tokens[index + 1] !== '{') continue;
            const closeParen = hasArguments ? matchingParen(index + 1, end) : index;
            if (closeParen < 0 || closeParen >= end) continue;
            const args = hasArguments ? widgetArguments(index + 2, closeParen) : { named: {}, positional: [] };
            const family = widgetFamily(widget, spec);
            const style = widgetStyle(widget, spec);
            const element = document.createElement(style[0]);
            element.className = style[1];
            element.dataset.lumexWidget = widget;
            element.dataset.lumexFamily = family;
            if (spec) {
                element.dataset.lumexParent = spec.parent || '';
                element.dataset.lumexLibrary = spec.library || '';
                element.dataset.lumexChildMode = spec.childMode || 'none';
                if (spec.description) element.setAttribute('aria-label', spec.description);
            }
            const materialColors = [];
            for (const [key, value] of Object.entries(args.named)) {
                element.setAttribute(`data-lumex-prop-${key}`, value);
                const color = resolveMaterialColor(value);
                if (color) {
                    materialColors.push({ key, value: color });
                    if (/background/i.test(key)) element.style.backgroundColor = color.css;
                    else if (/color/i.test(key)) element.style.color = color.css;
                    element.dataset.lumexColorKey = key;
                    element.dataset.lumexColor = color.lumexConstant;
                    element.dataset.lumexColorHex = color.hex;
                }
            }
            const iconToken = argumentValue(args, ['icon', 'data', 'name', 'glyph'], args.positional[0] ?? '');
            const materialIcon = resolveMaterialIcon(iconToken);
            const adapter = window.LUMEX_WIDGET_ADAPTER;
            const adapterHandled = adapter && typeof adapter.renderWidget === 'function'
                ? adapter.renderWidget({
                    name: widget,
                    spec: spec || null,
                    family,
                    style,
                    props: args.named,
                    positional: args.positional,
                    element,
                    materialIcon,
                    materialColors,
                    target: 'lumex'
                }) === true
                : false;
            if (!adapterHandled && materialIcon) {
                element.classList.add('lumex-material-icon');
                if (materialIcon.style !== 'filled') element.classList.add(`lumex-material-icon-${materialIcon.style}`);
                element.style.fontFamily = materialIcon.fontFamily;
                element.textContent = String.fromCodePoint(materialIcon.codepoint);
                element.dataset.lumexIcon = materialIcon.lumexConstant;
                element.dataset.lumexIconStyle = materialIcon.style;
                element.setAttribute('aria-label', materialIcon.label);
            } else if (!adapterHandled && family === 'input' && element.tagName === 'INPUT') {
                element.type = 'text';
                element.value = argumentValue(args, ['value', 'label', 'text'], '');
                element.placeholder = argumentValue(args, ['hint', 'hintText', 'placeholder'], '');
                element.setAttribute('aria-label', element.placeholder || element.value || spec?.description || widget);
            } else if (!adapterHandled && family === 'checkbox') {
                element.type = 'checkbox';
                element.checked = argumentValue(args, ['checked', 'value'], 'false') === 'true';
                element.setAttribute('aria-label', argumentValue(args, ['label', 'text'], spec?.description || widget));
            } else if (!adapterHandled && family === 'slider') {
                element.type = 'range';
                element.min = argumentValue(args, ['min'], '0');
                element.max = argumentValue(args, ['max'], '100');
                element.value = argumentValue(args, ['value'], element.min);
            } else if (!adapterHandled && family === 'select' && element.tagName === 'SELECT') {
                const options = args.positional.length ? args.positional : String(argumentValue(args, ['items', 'options'], '')).split(',').filter(Boolean);
                options.forEach(option => {
                    const item = document.createElement('option');
                    item.textContent = option;
                    item.value = option;
                    element.appendChild(item);
                });
            } else if (!adapterHandled && family === 'button') {
                element.type = 'button';
                element.textContent = argumentValue(args, ['label', 'text', 'title'], args.positional.join(' '));
            } else if (!adapterHandled && family === 'list') {
                const entries = args.positional.filter(value => value && !/^[A-Z][A-Za-z0-9]*$/.test(value));
                if (entries.length) {
                    entries.forEach(entry => {
                        const item = document.createElement('li');
                        item.className = 'rounded bg-slate-900 px-2 py-1 text-slate-200';
                        item.textContent = entry;
                        element.appendChild(item);
                    });
                }
            } else if (!adapterHandled && widget !== 'Divider' && widget !== 'Spacer') {
                element.textContent = argumentValue(args, ['label', 'text', 'title', 'value'], args.positional.join(' '));
            }
            parent.appendChild(element);
            const childStart = closeParen + 1;
            if (tokens[childStart] === '{') {
                const childEnd = matchingBrace(childStart, end);
                if (childEnd >= 0) {
                    if (element.textContent && !['INPUT', 'SELECT', 'TEXTAREA'].includes(element.tagName)) element.textContent = '';
                    renderWidgets(childStart + 1, childEnd, element);
                    index = childEnd;
                    continue;
                }
            }
            index = closeParen;
        }
    };
    root.className = 'flex min-h-full flex-col gap-3';
    renderWidgets(bodyStart + 1, bodyEnd, root);
    if (!root.childElementCount) {
        root.textContent = `No supported Lumex UI widgets found in ${screenName}.`;
        root.className = 'text-slate-400 p-3';
    }
}

function runPlayground() {
    if (!activeLesson) return;
    const code = playgroundCode();
    const count = lessonLineCount(code);
    playgroundSource = code;
    setPlaygroundStatus(`${count} lines · running`);
    const editor = lessonDom('codeEditor');
    if (editor) editor.value = code;
    const fileName = lessonDom('activeFileName');
    if (fileName) fileName.textContent = `playground/${activeLesson.id}.lumex`;
    closeLessonModal();
    ensureEmulatorVisible();
    try {
        renderLessonEmulatorPreview(code, activeLesson);
    } catch (error) {
        logToConsole(`[Tutorial Preview] ${error.message}`);
    }
    loadDeviceProfile(lessonDom('deviceProfileSelect')?.value || 'android_phone');
    logToConsole(`[Playground] Running edited ${activeLesson.id}.lumex in 240Hz emulator (${count} lines).`);
}

function runLessonInEmulator() {
    runPlayground();
}
