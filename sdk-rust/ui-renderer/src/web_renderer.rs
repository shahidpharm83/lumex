use crate::ui_runtime::{UiDocument, UiEvent};
use std::collections::BTreeMap;
use std::fs;
use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};
use std::path::Path;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, RwLock};

const APP_JS: &str = r#"
const root = document.getElementById('lumex-root');
root.dataset.platform = uiDocument.platform;
root.dataset.screen = uiDocument.screen.toLowerCase();
root.style.setProperty('--lumex-accent', uiDocument.theme.accent);
root.style.setProperty('--lumex-background', uiDocument.theme.background);
root.style.setProperty('--lumex-surface', uiDocument.theme.surface);
root.style.setProperty('--lumex-text', uiDocument.theme.text);
root.style.setProperty('--lumex-muted', uiDocument.theme.muted_text);
root.style.setProperty('--lumex-border', uiDocument.theme.border);
root.style.setProperty('--lumex-radius', uiDocument.theme.radius_dp + 'px');
root.style.setProperty('--lumex-spacing', uiDocument.theme.spacing_dp + 'px');
root.style.setProperty('--lumex-font-size', uiDocument.theme.font_size_dp + 'px');
root.style.setProperty('--lumex-motion', uiDocument.animation.duration_ms + 'ms');
if (root.dataset.screen === 'lumexide') {
  root.style.setProperty('--lumex-accent', '#007acc');
  root.style.setProperty('--lumex-background', '#1e1e1e');
  root.style.setProperty('--lumex-surface', '#252526');
  root.style.setProperty('--lumex-text', '#cccccc');
  root.style.setProperty('--lumex-muted', '#9da2a6');
  root.style.setProperty('--lumex-border', '#3c3c3c');
  root.style.setProperty('--lumex-font-size', '13px');
}

const screen = document.createElement('main');
screen.className = root.dataset.screen === 'lumexide'
  ? 'lumex-screen lumex-screen-ide' : 'lumex-screen';
screen.setAttribute('aria-label', uiDocument.screen);
let headingAdded = false;
const disposeBindings = new WeakMap();
let eventSequence = 0;
let eventQueue = Promise.resolve();
const disposeObserver = new MutationObserver(records => {
  for (const record of records) {
    for (const removed of record.removedNodes) dispatchDisposedTree(removed);
  }
});
disposeObserver.observe(root, { childList: true, subtree: true });

function dispatchDisposedTree(node) {
  if (!(node instanceof Element)) return;
  for (const binding of disposeBindings.get(node) ?? []) {
    dispatchLumexEvent(node, binding.name, binding.handler, { type: 'dispose' });
  }
  for (const child of node.children) dispatchDisposedTree(child);
}

function decodeProperty(value) {
  if (typeof value !== 'string') return value;
  try { return JSON.parse(value); } catch { return value; }
}

function dispatchLumexEvent(element, name, handler, event) {
  const detail = {
    screen: uiDocument.screen,
    widgetId: element.id || null,
    widget: element.dataset.lumexWidget || null,
    event: name,
    handler,
    payload: {
      type: event.type,
      value: event.target?.value ?? null,
      checked: event.target?.checked ?? null
    }
  };
  root.dispatchEvent(new CustomEvent('lumex-event', { detail }));
  if (!uiDocument.event_api_enabled) return;
  const sequence = ++eventSequence;
  eventQueue = eventQueue.then(() => fetch('/event', {
    method: 'POST',
    headers: { 'Content-Type': 'application/json' },
    body: JSON.stringify(detail)
  }))
    .then(response => {
      if (!response.ok) throw new Error(`Lumex event failed with HTTP ${response.status}`);
      return response.json();
    })
    .then(state => {
      if (sequence === eventSequence) applyBoundState(state);
    })
    .catch(error => console.error(`Lumex handler '${handler}' failed.`, error));
}

function applyBoundState(state) {
  for (const element of root.querySelectorAll('[data-lumex-bind-text]')) {
    const value = state[element.dataset.lumexBindText];
    if (value !== undefined) element.textContent = String(value);
  }
  for (const element of root.querySelectorAll('[data-lumex-bind-value]')) {
    const control = element.matches('input, textarea, select')
      ? element : element.querySelector('input, textarea, select');
    const value = state[element.dataset.lumexBindValue];
    if (control && value !== undefined && control.value !== String(value)) {
      control.value = String(value);
    }
  }
  for (const element of root.querySelectorAll('[data-lumex-bind-checked]')) {
    const control = element.matches('input') ? element : element.querySelector('input');
    const value = state[element.dataset.lumexBindChecked];
    if (control && value !== undefined) control.checked = value === true || value === 'true';
  }
  for (const element of root.querySelectorAll('[data-lumex-bind-visible]')) {
    const value = state[element.dataset.lumexBindVisible];
    if (value !== undefined) element.hidden = value === false || value === 'false';
  }
  for (const element of root.querySelectorAll('[data-lumex-bind-enabled]')) {
    const value = state[element.dataset.lumexBindEnabled];
    if (value !== undefined && 'disabled' in element) {
      element.disabled = value === false || value === 'false';
    }
  }
}

function decorateNode(node, element) {
  const rawProperties = node.properties ?? {};
  const properties = Object.fromEntries(
    Object.entries(rawProperties).map(([name, value]) => [name, decodeProperty(value)])
  );
  for (const [name, value] of Object.entries(properties)) {
    const attribute = name.replace(/[A-Z]/g, character => '-' + character.toLowerCase());
    element.setAttribute('data-lumex-' + attribute, String(value));
  }
  if (properties.widgetId) element.id = properties.widgetId;
  if (properties.semanticsLabel) element.setAttribute('aria-label', properties.semanticsLabel);
  if ((properties.visible === false || properties.visible === 'false')) element.hidden = true;
  if ((properties.enabled === false || properties.enabled === 'false') && 'disabled' in element) {
    element.disabled = true;
  }
  element.dataset.lumexWidget = node.name;

  for (const [name, handler] of Object.entries(node.events ?? {})) {
    const compactName = name.replace(/^on_?/, '');
    const eventName = compactName[0]?.toLowerCase() + compactName.slice(1);
    if (eventName === 'init') {
      Promise.resolve().then(() => dispatchLumexEvent(element, name, handler, { type: 'init' }));
      continue;
    }
    if (eventName === 'dispose') {
      const bindings = disposeBindings.get(element) ?? [];
      bindings.push({ name, handler });
      disposeBindings.set(element, bindings);
      continue;
    }
    if (eventName === 'foldOrViewportAdapt') {
      window.addEventListener('resize', event => dispatchLumexEvent(element, name, handler, event));
      continue;
    }
    const browserName = ({
      tap: 'click',
      pressed: 'click',
      longPress: 'contextmenu',
      changed: 'input',
      change: 'change',
      hover: 'pointerenter',
      scroll: 'scroll',
      submit: 'submit',
      foldOrViewportAdapt: 'resize',
      sensitivityGesture: 'pointermove',
      animationComplete: 'animationend'
    })[eventName] ?? eventName;
    if (!browserName) continue;
    element.addEventListener(browserName, event => {
      dispatchLumexEvent(element, name, handler, event);
    });
  }
}

function appendNode(node, parent, element) {
  decorateNode(node, element);
  parent.append(element);
}

function renderCatalogWidget(node, parent) {
  const properties = Object.fromEntries(
    Object.entries(node.properties ?? {}).map(([name, value]) => [name, decodeProperty(value)])
  );
  const name = node.name.toLowerCase();
  const renderChildren = element => {
    for (const child of node.children ?? []) renderNode(child, element);
  };
  const valueOf = (...names) => names.map(name => properties[name]).find(value => value != null);

  const buttonWidgets = new Set([
    'elevatedbutton', 'filledbutton', 'outlinedbutton', 'textbutton',
    'iconbutton', 'floatingactionbutton', 'cupertinobutton', 'actionchip'
  ]);
  if (buttonWidgets.has(name)) {
    const element = document.createElement('button');
    element.type = 'button';
    element.className = 'lumex-button lumex-button-' + name;
    element.textContent = String(valueOf('label', 'tooltip') ?? node.text ?? '');
    element.addEventListener('click', () => root.dispatchEvent(new CustomEvent('lumex-action', {
      detail: { screen: uiDocument.screen, label: element.textContent }
    })));
    renderChildren(element);
    appendNode(node, parent, element);
    return true;
  }

  if (['scaffold', 'adaptivescaffold', 'appbar', 'container', 'safearea', 'decoratedbox',
       'material', 'align', 'sizedbox', 'expanded', 'flexible', 'visibility',
       'ignorepointer', 'absorbpointer', 'listview', 'singlechildscrollview',
       'customscrollview', 'listtile'].includes(name)) {
    const tag = name === 'scaffold' || name === 'adaptivescaffold' ? 'main'
      : name === 'appbar' ? 'header' : 'div';
    const element = document.createElement(tag);
    element.className = 'lumex-wrapper lumex-widget-' + name;
    if (name === 'appbar') {
      const title = valueOf('title', 'label');
      if (title) {
        const heading = document.createElement('h2');
        heading.textContent = String(title);
        element.append(heading);
      }
    }
    if (properties.color || properties.backgroundColor) {
      element.style.backgroundColor = String(properties.color ?? properties.backgroundColor);
    }
    if (properties.padding != null) {
      element.style.padding = typeof properties.padding === 'number'
        ? properties.padding + 'px' : String(properties.padding);
    }
    if (name === 'sizedbox') {
      if (properties.width != null) element.style.width = Number(properties.width) + 'px';
      if (properties.height != null) element.style.height = Number(properties.height) + 'px';
    }
    if (name === 'ignorepointer') {
      element.style.pointerEvents = 'none';
    }
    if (name === 'listview' || name === 'singlechildscrollview' || name === 'customscrollview') {
      element.classList.add('lumex-scroll');
    }
    renderChildren(element);
    if (name === 'absorbpointer') {
      for (const child of element.children) child.style.pointerEvents = 'none';
    }
    appendNode(node, parent, element);
    return true;
  }

  if (['textfield', 'textformfield', 'searchbar', 'searchfield', 'richeditor'].includes(name)) {
    const wrapper = document.createElement('label');
    wrapper.className = 'lumex-field';
    const caption = valueOf('labelText', 'label', 'semanticsLabel');
    if (caption) {
      const label = document.createElement('span');
      label.className = 'lumex-field-label';
      label.textContent = String(caption);
      wrapper.append(label);
    }
    const multiline = properties.multiline === true || name === 'richeditor';
    const control = document.createElement(multiline ? 'textarea' : 'input');
    if (!multiline) control.type = properties.obscureText ? 'password' : 'text';
    control.className = 'lumex-input';
    control.value = String(valueOf('value', 'initialValue') ?? '');
    control.placeholder = String(valueOf('hintText', 'placeholder') ?? '');
    if (properties.readOnly) control.readOnly = true;
    if (Number.isInteger(Number(properties.maxLength)) && Number(properties.maxLength) >= 0) {
      control.maxLength = Number(properties.maxLength);
    }
    if (multiline && properties.maxLines) control.rows = Number(properties.maxLines);
    if (properties.enabled === false || properties.enabled === 'false') control.disabled = true;
    wrapper.append(control);
    renderChildren(wrapper);
    appendNode(node, parent, wrapper);
    return true;
  }

  if (['checkbox', 'checkboxlisttile', 'switch', 'switchlisttile', 'radio', 'radiolisttile'].includes(name)) {
    const wrapper = document.createElement('label');
    wrapper.className = 'lumex-choice lumex-choice-' + name;
    const control = document.createElement('input');
    control.type = name.startsWith('radio') ? 'radio' : 'checkbox';
    control.checked = Boolean(valueOf('value', 'checked', 'selected') ?? false);
    if (properties.enabled === false || properties.enabled === 'false') control.disabled = true;
    const caption = document.createElement('span');
    caption.textContent = String(valueOf('label', 'title', 'labelText') ?? node.text ?? '');
    wrapper.append(control, caption);
    renderChildren(wrapper);
    appendNode(node, parent, wrapper);
    return true;
  }

  if (name === 'slider' || name === 'rangeslider') {
    const wrapper = document.createElement('div');
    wrapper.className = 'lumex-slider';
    const rawRangeValues = valueOf('values');
    let parsedRangeValues = Array.isArray(rawRangeValues) ? rawRangeValues : null;
    if (!parsedRangeValues && typeof rawRangeValues === 'string') {
      let candidate;
      try {
        candidate = JSON.parse(rawRangeValues);
      } catch {
        throw new TypeError('RangeSlider.values must be a JSON array of two numbers');
      }
      if (!Array.isArray(candidate)) {
        throw new TypeError('RangeSlider.values must be a JSON array of two numbers');
      }
      parsedRangeValues = candidate;
    }
    if (parsedRangeValues && (
      parsedRangeValues.length !== 2 ||
      parsedRangeValues.some(value => typeof value !== 'number' || !Number.isFinite(value))
    )) {
      throw new TypeError('RangeSlider.values must be a JSON array of two numbers');
    }
    const values = name === 'rangeslider'
      ? parsedRangeValues?.length >= 2
        ? parsedRangeValues.slice(0, 2)
        : [valueOf('start', 'startValue') ?? properties.min ?? 0, valueOf('end', 'endValue') ?? properties.max ?? 100]
      : [valueOf('value') ?? properties.min ?? 0];
    for (const value of values) {
      const control = document.createElement('input');
      control.type = 'range';
      control.min = String(properties.min ?? 0);
      control.max = String(properties.max ?? 100);
      const divisions = Number(properties.divisions);
      control.step = String(Number.isFinite(divisions) && divisions > 0
        ? (Number(control.max) - Number(control.min)) / divisions
        : properties.step ?? 1);
      control.value = String(value);
      if (properties.enabled === false || properties.enabled === 'false') control.disabled = true;
      wrapper.append(control);
    }
    renderChildren(wrapper);
    appendNode(node, parent, wrapper);
    return true;
  }

  if (name.includes('progressindicator')) {
    const value = valueOf('value', 'progress');
    const wrapper = document.createElement('div');
    wrapper.className = 'lumex-progress' + (name.includes('circular') ? ' lumex-progress-circular' : '');
    wrapper.setAttribute('role', 'progressbar');
    wrapper.setAttribute('aria-valuemin', '0');
    wrapper.setAttribute('aria-valuemax', '1');
    const progressValue = Number(value);
    if (value != null && Number.isFinite(progressValue)) {
      const progress = Math.max(0, Math.min(1, progressValue));
      wrapper.setAttribute('aria-valuenow', String(progress));
      wrapper.style.setProperty('--lumex-progress', String(progress));
      if (!name.includes('circular')) {
        const fill = document.createElement('span');
        fill.className = 'lumex-progress-value';
        fill.style.width = (progress * 100) + '%';
        wrapper.append(fill);
      }
    } else {
      wrapper.setAttribute('aria-label', String(valueOf('semanticsLabel') ?? 'Loading'));
      if (!name.includes('circular')) wrapper.classList.add('lumex-progress-indeterminate');
    }
    appendNode(node, parent, wrapper);
    return true;
  }

  if (['image', 'fadeinimage', 'circleavatar'].includes(name)) {
    const image = document.createElement('img');
    image.className = 'lumex-image' + (name === 'circleavatar' ? ' lumex-avatar' : '');
    image.src = String(valueOf('src', 'source', 'image', 'backgroundImage', 'foregroundImage') ?? '');
    image.alt = String(valueOf('alt', 'semanticsLabel') ?? '');
    image.loading = 'lazy';
    image.style.objectFit = String(valueOf('fit') ?? 'cover');
    appendNode(node, parent, image);
    return true;
  }

  if (name === 'icon') {
    const icon = document.createElement('span');
    icon.className = 'lumex-icon';
    icon.setAttribute('role', 'img');
    icon.setAttribute('aria-label', String(valueOf('semanticsLabel', 'icon', 'name') ?? 'Icon'));
    icon.textContent = String(valueOf('glyph', 'icon', 'name') ?? node.text ?? '');
    appendNode(node, parent, icon);
    return true;
  }
  return false;
}

function renderNode(node, parent) {
  if (node.kind === 'custom') {
    if (renderCatalogWidget(node, parent)) return;
    const element = document.createElement('section');
    element.className = 'lumex-widget';
    element.setAttribute('aria-label', node.name);
    if (node.text) {
      const label = document.createElement('div');
      label.className = 'lumex-widget-label';
      label.textContent = node.text;
      element.append(label);
    }
    for (const child of node.children ?? []) renderNode(child, element);
    appendNode(node, parent, element);
    return;
  }
  if (['column', 'row', 'card', 'surface', 'padding', 'center', 'wrap', 'stack'].includes(node.kind)) {
    const group = document.createElement('div');
    group.className = 'lumex-' + node.kind;
    for (const child of node.children ?? []) renderNode(child, group);
    appendNode(node, parent, group);
    return;
  }
  if (node.kind === 'divider') {
    const element = document.createElement('hr');
    element.className = 'lumex-divider';
    appendNode(node, parent, element);
    return;
  }
  if (node.kind === 'spacer') {
    const element = document.createElement('div');
    element.className = 'lumex-spacer';
    element.setAttribute('aria-hidden', 'true');
    appendNode(node, parent, element);
    return;
  }
  if (node.kind === 'text') {
    const style = String(decodeProperty(node.properties?.style) ?? '').toLowerCase();
    const bodyStyle = ['body', 'bodylarge', 'bodymedium', 'bodysmall',
      'caption', 'label', 'labelmedium', 'labelsmall'].includes(style);
    const isHeading = !headingAdded && !bodyStyle;
    const element = document.createElement(isHeading ? 'h1' : 'p');
    element.className = isHeading ? 'lumex-text lumex-title' : 'lumex-text';
    element.textContent = node.text ?? '';
    headingAdded = true;
    appendNode(node, parent, element);
    return;
  }
  if (node.kind === 'button') {
    const element = document.createElement('button');
    element.className = 'lumex-button';
    element.type = 'button';
    element.textContent = node.text ?? '';
    element.addEventListener('click', () => root.dispatchEvent(new CustomEvent('lumex-action', {
      detail: { screen: uiDocument.screen, label: node.text }
    })));
    appendNode(node, parent, element);
  }
}

renderNode(uiDocument.root, screen);
root.replaceChildren(screen);

function installIdeWorkbenchInteractions() {
  if (root.dataset.screen !== 'lumexide') return;
  const workbench = document.getElementById('ide-workbench');
  const left = document.getElementById('left-dock-pane');
  const editor = document.getElementById('editor-pane');
  const assistant = document.getElementById('assistant-pane');
  const terminal = document.getElementById('terminal-panel');
  const shell = document.getElementById('ide-root');
  if (!workbench || !left || !editor || !assistant || !terminal || !shell) return;

  const storageKey = 'lumex-ide-layout-v1';
  let saved = {};
  try {
    saved = JSON.parse(localStorage.getItem(storageKey) ?? '{}');
  } catch (error) {
    console.warn('Lumex IDE panel preferences could not be read.', error);
  }
  const clamp = (value, min, max) => Math.min(max, Math.max(min, value));
  const applyWidth = (pane, value, min, max) => {
    const width = clamp(Number(value) || min, min, max);
    pane.style.flex = `0 0 ${width}px`;
    return width;
  };
  const applyHeight = value => {
    const height = clamp(Number(value) || 165, 90, 360);
    terminal.style.flex = `0 0 ${height}px`;
    terminal.style.height = `${height}px`;
    return height;
  };
  const persist = () => {
    try {
      localStorage.setItem(storageKey, JSON.stringify({
        leftWidth,
        assistantWidth,
        terminalHeight,
        leftCollapsed: left.classList.contains('lumex-panel-collapsed'),
        assistantCollapsed: assistant.classList.contains('lumex-panel-collapsed'),
        terminalCollapsed: terminal.classList.contains('lumex-panel-collapsed')
      }));
    } catch (error) {
      console.error('Lumex IDE panel preferences could not be saved.', error);
    }
  };

  let leftWidth = applyWidth(left, saved.leftWidth ?? 255, 180, 480);
  let assistantWidth = applyWidth(assistant, saved.assistantWidth ?? 285, 220, 480);
  let terminalHeight = applyHeight(saved.terminalHeight ?? 165);

  const leftSplitter = document.createElement('div');
  leftSplitter.className = 'lumex-splitter lumex-splitter-vertical';
  leftSplitter.setAttribute('role', 'separator');
  leftSplitter.setAttribute('aria-label', 'Resize Explorer');
  left.after(leftSplitter);
  const rightSplitter = document.createElement('div');
  rightSplitter.className = 'lumex-splitter lumex-splitter-vertical';
  rightSplitter.setAttribute('role', 'separator');
  rightSplitter.setAttribute('aria-label', 'Resize assistant panel');
  editor.after(rightSplitter);
  const terminalSplitter = document.createElement('div');
  terminalSplitter.className = 'lumex-splitter lumex-splitter-horizontal';
  terminalSplitter.setAttribute('role', 'separator');
  terminalSplitter.setAttribute('aria-label', 'Resize terminal');
  terminal.before(terminalSplitter);

  const hidden = {
    left: Boolean(saved.leftCollapsed),
    assistant: Boolean(saved.assistantCollapsed),
    terminal: Boolean(saved.terminalCollapsed)
  };
  const syncCollapsed = () => {
    left.classList.toggle('lumex-panel-collapsed', hidden.left);
    assistant.classList.toggle('lumex-panel-collapsed', hidden.assistant);
    terminal.classList.toggle('lumex-panel-collapsed', hidden.terminal);
    leftSplitter.hidden = hidden.left;
    rightSplitter.hidden = hidden.assistant;
    terminalSplitter.hidden = hidden.terminal;
  };
  syncCollapsed();

  const bindResize = (handle, currentSize, onMove) => {
    handle.addEventListener('pointerdown', event => {
      event.preventDefault();
      handle.setPointerCapture(event.pointerId);
      const startX = event.clientX;
      const startY = event.clientY;
      onMove.start = [startX, startY];
      onMove.startSize = currentSize();
    });
    handle.addEventListener('pointermove', event => {
      if (!handle.hasPointerCapture(event.pointerId) || !onMove.start) return;
      onMove(
        event.clientX - onMove.start[0],
        event.clientY - onMove.start[1],
        onMove.startSize
      );
    });
    handle.addEventListener('pointerup', event => {
      if (handle.hasPointerCapture(event.pointerId)) handle.releasePointerCapture(event.pointerId);
      onMove.start = null;
      onMove.startSize = null;
      persist();
    });
    handle.addEventListener('pointercancel', () => {
      onMove.start = null;
      onMove.startSize = null;
      persist();
    });
  };

  bindResize(leftSplitter, () => leftWidth, (deltaX, _, startWidth) => {
    leftWidth = applyWidth(left,
      startWidth + deltaX, 180, Math.min(480, workbench.clientWidth * 0.4));
  });
  bindResize(rightSplitter, () => assistantWidth, (deltaX, _, startWidth) => {
    assistantWidth = applyWidth(assistant,
      startWidth - deltaX, 220, Math.min(480, workbench.clientWidth * 0.4));
  });
  bindResize(terminalSplitter, () => terminalHeight, (_, deltaY, startHeight) => {
    terminalHeight = applyHeight(startHeight - deltaY);
  });

  const bindToggle = (buttonId, paneName) => {
    const button = document.getElementById(buttonId);
    if (!button) return;
    button.addEventListener('click', () => {
      hidden[paneName] = !hidden[paneName];
      syncCollapsed();
      persist();
    });
  };
  bindToggle('activity-explorer', 'left');
  bindToggle('activity-ai', 'assistant');
  bindToggle('menu-terminal', 'terminal');
}

installIdeWorkbenchInteractions();

if (uiDocument.event_api_enabled) {
  const initialRevision = uiDocument.revision;
  window.setInterval(async () => {
    try {
      const response = await fetch('/version', { cache: 'no-store' });
      if (!response.ok) throw new Error(`revision check failed with HTTP ${response.status}`);
      const revision = Number(await response.text());
      if (Number.isFinite(revision) && revision !== initialRevision) window.location.reload();
    } catch (error) {
      console.error('Lumex UI hot-reload check failed.', error);
    }
  }, 750);
}
"#;

const STYLES_CSS: &str = r#"
:root {
  color-scheme: light dark;
  font-family: "Segoe UI", system-ui, sans-serif;
  font-size: var(--lumex-font-size);
  color: var(--lumex-text);
  background: var(--lumex-background);
}
* { box-sizing: border-box; }
body { min-width: 320px; min-height: 100vh; margin: 0; background: var(--lumex-background); }
#lumex-root { min-height: 100vh; display: grid; place-items: center; padding: clamp(12px, 2.5vw, 32px); }
.lumex-screen {
  width: min(1120px, 100%);
  padding: clamp(24px, 5vw, 72px);
  border: 1px solid var(--lumex-border);
  border-radius: var(--lumex-radius);
  background: var(--lumex-surface);
  box-shadow: 0 24px 70px rgba(0, 0, 0, .16);
  animation: lumex-enter var(--lumex-motion) cubic-bezier(.16, 1, .3, 1) both;
}
.lumex-column { display: flex; flex-direction: column; gap: clamp(var(--lumex-spacing), 1.25vw, 24px); }
.lumex-row { display: flex; flex-direction: row; align-items: center; gap: clamp(var(--lumex-spacing), 1.25vw, 24px); }
.lumex-wrap { display: flex; flex-flow: row wrap; gap: clamp(var(--lumex-spacing), 1.25vw, 24px); }
.lumex-stack { display: grid; grid-template-columns: minmax(0, 1fr); grid-template-rows: minmax(0, 1fr); }
.lumex-stack > * { grid-area: 1 / 1; }
.lumex-card, .lumex-surface { padding: var(--lumex-spacing); border: 1px solid var(--lumex-border); border-radius: var(--lumex-radius); background: var(--lumex-surface); }
.lumex-widget { display: flex; flex-direction: column; gap: var(--lumex-spacing); padding: var(--lumex-spacing); border: 1px dashed var(--lumex-border); border-radius: var(--lumex-radius); }
.lumex-wrapper { display: flex; flex-direction: column; gap: var(--lumex-spacing); min-width: 0; }
.lumex-widget-appbar { padding: .5em 0; border-bottom: 1px solid var(--lumex-border); }
.lumex-widget-appbar h2 { margin: 0; font-size: 1.15em; }
.lumex-widget-scaffold, .lumex-widget-adaptivescaffold { width: 100%; min-height: 100%; }
.lumex-scroll { overflow: auto; overscroll-behavior: contain; }
.lumex-widget-label { color: var(--lumex-muted); font-size: .85em; }
.lumex-padding { padding: var(--lumex-spacing); }
.lumex-center { display: flex; align-items: center; justify-content: center; }
.lumex-divider { width: 100%; margin: 0; border: 0; border-top: 1px solid var(--lumex-border); }
.lumex-spacer { flex: 1 1 0; min-width: 0; min-height: 0; }
.lumex-text { margin: 0; color: var(--lumex-muted); font-size: clamp(16px, 1.5vw, 24px); line-height: 1.55; }
.lumex-title { color: var(--lumex-text); font-size: clamp(30px, 6vw, 64px); line-height: 1.08; }
.lumex-button {
  align-self: flex-start;
  min-height: 44px;
  padding: .75em 1.25em;
  border: 0;
  border-radius: max(4px, calc(var(--lumex-radius) * .55));
  background: var(--lumex-accent);
  color: #fff;
  cursor: pointer;
  font: inherit;
  font-size: clamp(14px, 1.1vw, 18px);
  transition: filter var(--lumex-motion) ease, transform var(--lumex-motion) ease;
}
.lumex-button:hover { filter: brightness(1.12); transform: translateY(-1px); }
.lumex-button:focus-visible { outline: 3px solid var(--lumex-text); outline-offset: 3px; }
.lumex-button-textbutton, .lumex-button-outlinedbutton { border: 1px solid var(--lumex-accent); background: transparent; color: var(--lumex-accent); }
.lumex-button-textbutton { border-color: transparent; }
.lumex-field { display: flex; flex-direction: column; gap: .35em; min-width: 0; color: var(--lumex-text); }
.lumex-field-label { color: var(--lumex-muted); font-size: .85em; }
.lumex-input { width: 100%; min-height: 44px; padding: .65em .8em; border: 1px solid var(--lumex-border); border-radius: max(4px, calc(var(--lumex-radius) * .5)); background: var(--lumex-background); color: var(--lumex-text); font: inherit; }
.lumex-input:focus-visible { outline: 2px solid var(--lumex-accent); outline-offset: 1px; }
.lumex-choice { display: inline-flex; align-items: center; gap: .65em; min-height: 40px; color: var(--lumex-text); cursor: pointer; }
.lumex-choice input { accent-color: var(--lumex-accent); width: 1.1em; height: 1.1em; }
.lumex-choice-switch input { appearance: none; width: 2.4em; height: 1.35em; border-radius: 999px; background: var(--lumex-border); transition: background var(--lumex-motion); }
.lumex-choice-switch input::before { content: ""; display: block; width: 1.05em; height: 1.05em; margin: .15em; border-radius: 50%; background: var(--lumex-surface); transition: transform var(--lumex-motion); }
.lumex-choice-switch input:checked { background: var(--lumex-accent); }
.lumex-choice-switch input:checked::before { transform: translateX(1.05em); }
.lumex-slider { display: flex; align-items: center; gap: var(--lumex-spacing); min-height: 40px; }
.lumex-slider input { flex: 1; accent-color: var(--lumex-accent); }
.lumex-progress { width: 100%; height: 8px; min-height: 8px; overflow: hidden; border-radius: 999px; background: var(--lumex-border); }
.lumex-progress-value { display: block; height: 100%; border-radius: inherit; background: var(--lumex-accent); }
.lumex-progress-indeterminate .lumex-progress-value { width: 35%; animation: lumex-progress 1s ease-in-out infinite alternate; }
.lumex-progress-circular { width: 1.5em; height: 1.5em; min-height: 0; border: 3px solid var(--lumex-border); border-top-color: var(--lumex-accent); border-radius: 50%; animation: lumex-spin 700ms linear infinite; }
.lumex-image { display: block; max-width: 100%; height: auto; border-radius: var(--lumex-radius); }
.lumex-avatar { width: 3em; height: 3em; border-radius: 50%; }
.lumex-icon { display: inline-flex; align-items: center; justify-content: center; min-width: 1.5em; min-height: 1.5em; color: var(--lumex-accent); font-size: 1.25em; }
#lumex-root[data-screen="lumexide"] { display: block; width: 100%; height: 100vh; min-height: 100vh; padding: 0; overflow: hidden; }
.lumex-screen-ide { width: 100%; height: 100vh; min-height: 0; padding: 0; overflow: hidden; border: 0; border-radius: 0; background: #1e1e1e; box-shadow: none; animation: none; }
.lumex-screen-ide #ide-root { width: 100%; height: 100%; min-height: 0; gap: 0; overflow: hidden; }
.lumex-screen-ide #top-nav { flex: 0 0 42px; min-height: 42px; align-items: center; gap: 10px; padding: 0 12px; background: #323233; }
.lumex-screen-ide #top-nav .lumex-text { color: #cccccc; font-size: 13px; white-space: nowrap; }
.lumex-screen-ide #brand-mark { color: #4fc1ff; font-size: 18px; }
.lumex-screen-ide #command-palette { flex: 0 1 440px; min-width: 180px; }
.lumex-screen-ide #command-palette .lumex-input { min-height: 27px; padding: 3px 10px; text-align: center; font-size: 12px; }
.lumex-screen-ide #topbar-spacer { flex: 1 1 auto; }
.lumex-screen-ide #ide-menu-bar { flex: 0 0 30px; min-height: 30px; flex-wrap: nowrap; align-items: center; gap: 2px; padding: 0 8px; background: #252526; }
.lumex-screen-ide #ide-menu-bar .lumex-button { min-height: 26px; padding: 3px 9px; border-radius: 2px; background: transparent; color: #cccccc; font-size: 12px; }
.lumex-screen-ide #target-selector { flex: 0 0 34px; min-height: 34px; flex-wrap: nowrap; align-items: center; gap: 4px; padding: 2px 10px; overflow-x: auto; background: #252526; border-top: 1px solid #333333; }
.lumex-screen-ide #target-selector .lumex-button { min-height: 25px; padding: 3px 8px; border: 1px solid #454545; border-radius: 3px; background: #333333; color: #cccccc; font-size: 11px; }
.lumex-screen-ide #ide-workbench { flex: 1 1 0; min-height: 0; width: 100%; align-items: stretch; gap: 0; overflow: hidden; }
.lumex-screen-ide #activity-bar { flex: 0 0 48px; width: 48px; min-height: 0; align-items: center; gap: 3px; padding: 6px 0; overflow: hidden; background: #333333; }
.lumex-screen-ide #activity-bar .lumex-button { width: 42px; min-height: 42px; align-self: center; padding: 4px; border-radius: 0; background: transparent; color: #cccccc; font-size: 18px; }
.lumex-screen-ide #activity-spacer { flex: 1 1 auto; }
.lumex-screen-ide #left-dock-pane { flex: 0 0 255px; width: 255px; height: 100%; min-width: 200px; min-height: 0; overflow: hidden; }
.lumex-screen-ide #editor-pane { flex: 1 1 0; height: 100%; min-width: 320px; min-height: 0; overflow: hidden; }
.lumex-screen-ide #assistant-pane { flex: 0 0 285px; width: 285px; height: 100%; min-width: 235px; min-height: 0; overflow: hidden; }
.lumex-screen-ide #left-dock, .lumex-screen-ide #center-area, .lumex-screen-ide #right-dock { width: 100%; height: 100%; min-width: 0; min-height: 0; overflow: auto; padding: 8px; border-radius: 0; }
.lumex-screen-ide #center-area { overflow: hidden; }
.lumex-screen-ide #center-content { height: 100%; min-height: 0; gap: 7px; }
.lumex-screen-ide #editor-tabs, .lumex-screen-ide #editor-breadcrumb-bar, .lumex-screen-ide #editor-actions { flex: 0 0 auto; gap: 4px; }
.lumex-screen-ide #editor-actions { max-height: 34px; overflow-x: auto; flex-wrap: nowrap; }
.lumex-screen-ide #editor-actions .lumex-button, .lumex-screen-ide #editor-tabs .lumex-button { min-height: 26px; padding: 3px 8px; border-radius: 2px; background: #333333; color: #cccccc; font-size: 11px; }
.lumex-screen-ide #tab-main { border-bottom: 1px solid #007acc; background: #1e1e1e; }
.lumex-screen-ide #lumex-code-editor { flex: 1 1 0; min-height: 0; }
.lumex-screen-ide #lumex-code-editor .lumex-input { min-height: 100%; height: 100%; resize: none; border: 0; border-radius: 0; background: #1e1e1e; color: #d4d4d4; font: 13px/1.6 "Cascadia Code", Consolas, monospace; }
.lumex-screen-ide #sidebar-activity-bar { display: none; }
.lumex-screen-ide #right-activity-bar { display: none; }
.lumex-screen-ide #terminal-panel { flex: 0 0 165px; width: 100%; height: 165px; min-height: 120px; overflow: auto; padding: 5px 10px; border-right: 0; border-left: 0; border-radius: 0; background: #181818; }
.lumex-screen-ide #terminal-content { gap: 4px; }
.lumex-screen-ide #terminal-panel .lumex-button { min-height: 24px; padding: 2px 8px; border-radius: 2px; background: #333333; color: #cccccc; font-size: 11px; }
.lumex-screen-ide #terminal-command .lumex-input { min-height: 28px; }
.lumex-screen-ide #ide-status-bar { flex: 0 0 23px; min-height: 23px; align-items: center; gap: 12px; padding: 2px 10px; overflow: hidden; background: #007acc; }
.lumex-screen-ide #ide-status-bar .lumex-text { color: #ffffff; font-size: 11px; white-space: nowrap; }
.lumex-screen-ide #left-dock .lumex-text, .lumex-screen-ide #right-dock .lumex-text { font-size: 12px; line-height: 1.35; }
.lumex-screen-ide #left-dock .lumex-button, .lumex-screen-ide #right-dock .lumex-button { min-height: 27px; padding: 3px 7px; border-radius: 2px; font-size: 11px; }
.lumex-screen-ide #left-dock .lumex-wrap, .lumex-screen-ide #right-dock .lumex-wrap { gap: 4px; }
.lumex-screen-ide #left-dock .lumex-input, .lumex-screen-ide #right-dock .lumex-input { min-height: 28px; padding: 4px 7px; font-size: 11px; }
.lumex-splitter { position: relative; z-index: 2; flex: 0 0 5px; background: transparent; touch-action: none; user-select: none; }
.lumex-splitter-vertical { cursor: col-resize; }
.lumex-splitter-horizontal { flex-basis: 5px; height: 5px; cursor: row-resize; }
.lumex-splitter::after { position: absolute; content: ""; background: transparent; }
.lumex-splitter-vertical::after { inset: 0 2px; }
.lumex-splitter-horizontal::after { inset: 2px 0; }
.lumex-splitter:hover::after, .lumex-splitter:active::after { background: #007acc; }
.lumex-panel-collapsed { display: none !important; }
@keyframes lumex-spin { to { transform: rotate(360deg); } }
@keyframes lumex-progress { from { transform: translateX(-100%); } to { transform: translateX(200%); } }
@keyframes lumex-enter { from { opacity: 0; transform: translateY(10px); } to { opacity: 1; transform: translateY(0); } }
@media (max-width: 560px) { .lumex-row { flex-wrap: wrap; } }
@media (prefers-reduced-motion: reduce) { *, *::before, *::after { animation-duration: 1ms !important; transition-duration: 1ms !important; } }
"#;

pub fn write_web_bundle(document: &UiDocument, output_dir: &Path) -> Result<(), String> {
    fs::create_dir_all(output_dir)
        .map_err(|error| format!("cannot create '{}': {error}", output_dir.display()))?;
    let bundle = render_web_bundle(document);
    for (name, content) in [
        ("index.html", bundle.index_html.as_str()),
        ("styles.css", STYLES_CSS),
        ("app.js", bundle.app_js.as_str()),
    ] {
        let output = output_dir.join(name);
        fs::write(&output, content)
            .map_err(|error| format!("cannot write '{}': {error}", output.display()))?;
    }
    Ok(())
}

pub fn serve_web(document: &UiDocument, port: u16) -> Result<(), String> {
    serve_web_live(
        Arc::new(RwLock::new(document.clone())),
        Arc::new(AtomicU64::new(0)),
        port,
    )
}

pub fn serve_web_live(
    document: Arc<RwLock<UiDocument>>,
    revision: Arc<AtomicU64>,
    port: u16,
) -> Result<(), String> {
    serve_web_live_with_event_handler(document, revision, port, |_| Ok(BTreeMap::new()))
}

pub fn serve_web_live_with_event_handler<F>(
    document: Arc<RwLock<UiDocument>>,
    revision: Arc<AtomicU64>,
    port: u16,
    event_handler: F,
) -> Result<(), String>
where
    F: Fn(UiEvent) -> Result<BTreeMap<String, String>, String> + Send + Sync,
{
    let address = format!("127.0.0.1:{port}");
    let listener = TcpListener::bind(&address)
        .map_err(|error| format!("cannot start Web server at {address}: {error}"))?;
    println!("Lumex Web app: http://{address}");

    for connection in listener.incoming() {
        let mut stream = connection.map_err(|error| format!("Web connection failed: {error}"))?;
        let current_revision = revision.load(Ordering::Acquire);
        let bundle = match document.read() {
            Ok(document) => render_web_bundle_revision(&document, current_revision, true),
            Err(_) => return Err("Web UI document lock was poisoned".to_string()),
        };
        if let Err(error) = serve_connection(&mut stream, &bundle, current_revision, &event_handler)
        {
            eprintln!("lumex-ui: Web request failed: {error}");
        }
    }
    Ok(())
}

struct WebBundle {
    index_html: String,
    app_js: String,
    event_api_enabled: bool,
}

fn render_web_bundle(document: &UiDocument) -> WebBundle {
    render_web_bundle_revision(document, 0, false)
}

fn render_web_bundle_revision(
    document: &UiDocument,
    revision: u64,
    event_api_enabled: bool,
) -> WebBundle {
    WebBundle {
        index_html: render_index_html(&document.screen),
        app_js: render_app_js_with_revision(document, revision, event_api_enabled),
        event_api_enabled,
    }
}

fn render_app_js_with_revision(
    document: &UiDocument,
    revision: u64,
    event_api_enabled: bool,
) -> String {
    let mut output = String::new();
    use std::fmt::Write as _;
    write!(
        output,
        "const uiDocument = {{screen:{},revision:{revision},event_api_enabled:{event_api_enabled},platform:{},viewport_width:{},viewport_height:{},theme:{{platform:{},accent:{},background:{},surface:{},text:{},muted_text:{},border:{},radius_dp:{},spacing_dp:{},font_size_dp:{},animation_duration_ms:{}}},animation:{{duration_ms:{},easing:{}}},root:",
        js_string(&document.screen),
        js_string(platform_name(document.platform)),
        document.viewport_width,
        document.viewport_height,
        js_string(platform_name(document.theme.platform)),
        js_string(&document.theme.accent),
        js_string(&document.theme.background),
        js_string(&document.theme.surface),
        js_string(&document.theme.text),
        js_string(&document.theme.muted_text),
        js_string(&document.theme.border),
        document.theme.radius_dp,
        document.theme.spacing_dp,
        document.theme.font_size_dp,
        document.theme.animation_duration_ms,
        document.animation.duration_ms,
        js_string(easing_name(document.animation.easing)),
    )
    .expect("writing to a String cannot fail");
    render_node(&mut output, &document.root);
    output.push_str("};\n");
    output.push_str(APP_JS);
    output
}

#[cfg(test)]
fn render_app_js(document: &UiDocument) -> String {
    render_app_js_with_revision(document, 0, false)
}

fn render_node(output: &mut String, node: &crate::ui_runtime::LayoutNode) {
    use std::fmt::Write as _;
    write!(
        output,
        "{{kind:{},bounds:{{x:{},y:{},width:{},height:{}}}",
        js_string(widget_kind_name(node.kind)),
        node.bounds.x,
        node.bounds.y,
        node.bounds.width,
        node.bounds.height
    )
    .expect("writing to a String cannot fail");
    if let Some(text) = &node.text {
        output.push_str(",text:");
        output.push_str(&js_string(text));
    }
    output.push_str(",name:");
    output.push_str(&js_string(&node.name));
    if !node.properties.is_empty() {
        output.push_str(",properties:{");
        for (index, (name, value)) in node.properties.iter().enumerate() {
            if index > 0 {
                output.push(',');
            }
            output.push_str(&js_string(name));
            output.push(':');
            output.push_str(&js_string(value));
        }
        output.push('}');
    }
    if !node.events.is_empty() {
        output.push_str(",events:{");
        for (index, (name, handler)) in node.events.iter().enumerate() {
            if index > 0 {
                output.push(',');
            }
            output.push_str(&js_string(name));
            output.push(':');
            output.push_str(&js_string(handler));
        }
        output.push('}');
    }
    if !node.child_slots.is_empty() {
        output.push_str(",childSlots:{");
        for (index, (name, children)) in node.child_slots.iter().enumerate() {
            if index > 0 {
                output.push(',');
            }
            output.push_str(&js_string(name));
            output.push_str(": [");
            for (child_index, child) in children.iter().enumerate() {
                if child_index > 0 {
                    output.push(',');
                }
                use std::fmt::Write as _;
                write!(output, "{child}").expect("writing to a String cannot fail");
            }
            output.push(']');
        }
        output.push('}');
    }
    if !node.children.is_empty() {
        output.push_str(",children:[");
        for (index, child) in node.children.iter().enumerate() {
            if index > 0 {
                output.push(',');
            }
            render_node(output, child);
        }
        output.push(']');
    }
    output.push('}');
}

fn js_string(value: &str) -> String {
    let mut output = String::with_capacity(value.len() + 2);
    output.push('"');
    for character in value.chars() {
        match character {
            '"' => output.push_str("\\\""),
            '\\' => output.push_str("\\\\"),
            '\u{08}' => output.push_str("\\b"),
            '\u{0c}' => output.push_str("\\f"),
            '\n' => output.push_str("\\n"),
            '\r' => output.push_str("\\r"),
            '\t' => output.push_str("\\t"),
            '\u{2028}' => output.push_str("\\u2028"),
            '\u{2029}' => output.push_str("\\u2029"),
            character if character <= '\u{1f}' => {
                use std::fmt::Write as _;
                write!(output, "\\u{:04x}", character as u32)
                    .expect("writing to a String cannot fail");
            }
            character => output.push(character),
        }
    }
    output.push('"');
    output
}

fn platform_name(platform: crate::ui_runtime::TargetPlatform) -> &'static str {
    use crate::ui_runtime::TargetPlatform;
    match platform {
        TargetPlatform::Android => "android",
        TargetPlatform::Ios => "ios",
        TargetPlatform::Windows => "windows",
        TargetPlatform::Macos => "macos",
        TargetPlatform::Linux => "linux",
        TargetPlatform::Harmonyos => "harmonyos",
        TargetPlatform::Web => "web",
        TargetPlatform::Embedded => "embedded",
    }
}

fn widget_kind_name(kind: crate::ui_runtime::WidgetKind) -> &'static str {
    use crate::ui_runtime::WidgetKind;
    match kind {
        WidgetKind::Column => "column",
        WidgetKind::Row => "row",
        WidgetKind::Text => "text",
        WidgetKind::Button => "button",
        WidgetKind::Card => "card",
        WidgetKind::Surface => "surface",
        WidgetKind::Padding => "padding",
        WidgetKind::Center => "center",
        WidgetKind::Divider => "divider",
        WidgetKind::Spacer => "spacer",
        WidgetKind::Wrap => "wrap",
        WidgetKind::Stack => "stack",
        WidgetKind::Custom => "custom",
    }
}

fn easing_name(easing: crate::ui_runtime::Easing) -> &'static str {
    use crate::ui_runtime::Easing;
    match easing {
        Easing::Linear => "linear",
        Easing::EaseOut => "ease_out",
        Easing::EaseInOut => "ease_in_out",
        Easing::Spring => "spring",
    }
}

fn render_index_html(screen: &str) -> String {
    format!(
        "<!doctype html>\n<html lang=\"en\">\n<head>\n  <meta charset=\"utf-8\">\n  <meta name=\"viewport\" content=\"width=device-width, initial-scale=1\">\n  <title>{}</title>\n  <link rel=\"stylesheet\" href=\"/styles.css\">\n</head>\n<body>\n  <div id=\"lumex-root\"></div>\n  <script type=\"module\" src=\"/app.js\"></script>\n</body>\n</html>\n",
        escape_html(screen)
    )
}

fn serve_connection(
    stream: &mut TcpStream,
    bundle: &WebBundle,
    revision: u64,
    event_handler: &(dyn Fn(UiEvent) -> Result<BTreeMap<String, String>, String> + Send + Sync),
) -> std::io::Result<()> {
    let mut request = Vec::new();
    let mut chunk = [0u8; 1024];
    while request.len() <= 8192 && !request.windows(4).any(|window| window == b"\r\n\r\n") {
        let read = stream.read(&mut chunk)?;
        if read == 0 {
            break;
        }
        request.extend_from_slice(&chunk[..read]);
    }

    let Some(header_end) = request.windows(4).position(|window| window == b"\r\n\r\n") else {
        return write_response(
            stream,
            "400",
            "Bad Request",
            "text/plain; charset=utf-8",
            b"Invalid HTTP request",
            false,
        );
    };
    let header = String::from_utf8_lossy(&request[..header_end]);
    let request_line = header.lines().next().unwrap_or_default();
    let mut parts = request_line.split_whitespace();
    let method = parts.next().unwrap_or_default().to_string();
    let target = parts.next().unwrap_or_default().to_string();
    let path = target.split('?').next().unwrap_or_default();
    let content_length = header
        .lines()
        .skip(1)
        .filter_map(|line| line.split_once(':'))
        .find(|(name, _)| name.trim().eq_ignore_ascii_case("content-length"))
        .and_then(|(_, value)| value.trim().parse::<usize>().ok())
        .unwrap_or(0);
    if content_length > 1024 * 1024 {
        return write_response(
            stream,
            "413",
            "Payload Too Large",
            "text/plain; charset=utf-8",
            b"Event payload exceeds 1 MiB",
            false,
        );
    }
    let body_start = header_end + 4;
    let expected_length = body_start.saturating_add(content_length);
    while request.len() < expected_length {
        let read = stream.read(&mut chunk)?;
        if read == 0 {
            break;
        }
        request.extend_from_slice(&chunk[..read]);
    }
    if request.len() < expected_length {
        return write_response(
            stream,
            "400",
            "Bad Request",
            "text/plain; charset=utf-8",
            b"Incomplete request body",
            false,
        );
    }

    let version_body = revision.to_string();
    let (status, reason, content_type, body) = match (method.as_str(), path) {
        ("GET" | "HEAD", "/" | "/index.html") => (
            "200",
            "OK",
            "text/html; charset=utf-8",
            bundle.index_html.as_bytes().to_vec(),
        ),
        ("GET" | "HEAD", "/styles.css") => (
            "200",
            "OK",
            "text/css; charset=utf-8",
            STYLES_CSS.as_bytes().to_vec(),
        ),
        ("GET" | "HEAD", "/app.js") => (
            "200",
            "OK",
            "text/javascript; charset=utf-8",
            bundle.app_js.as_bytes().to_vec(),
        ),
        ("GET" | "HEAD", "/version") => (
            "200",
            "OK",
            "text/plain; charset=utf-8",
            version_body.as_bytes().to_vec(),
        ),
        ("POST", "/event") if bundle.event_api_enabled => {
            match parse_ui_event(&request[body_start..expected_length])
                .and_then(|event| event_handler(event))
            {
                Ok(state) => match serde_json::to_vec(&state) {
                    Ok(body) => ("200", "OK", "application/json; charset=utf-8", body),
                    Err(error) => {
                        let body = format!("Could not encode UI state: {error}").into_bytes();
                        (
                            "500",
                            "Internal Server Error",
                            "text/plain; charset=utf-8",
                            body,
                        )
                    }
                },
                Err(error) => {
                    eprintln!("lumex-ui: UI event dispatch failed: {error}");
                    let body = error.into_bytes();
                    (
                        "500",
                        "Internal Server Error",
                        "text/plain; charset=utf-8",
                        body,
                    )
                }
            }
        }
        ("GET" | "HEAD", "/favicon.ico") => ("204", "No Content", "image/x-icon", Vec::new()),
        ("GET" | "HEAD", _) => (
            "404",
            "Not Found",
            "text/plain; charset=utf-8",
            b"Not found".to_vec(),
        ),
        _ => (
            "405",
            "Method Not Allowed",
            "text/plain; charset=utf-8",
            b"Method not allowed".to_vec(),
        ),
    };
    write_response(
        stream,
        status,
        reason,
        content_type,
        &body,
        method == "HEAD",
    )
}

fn parse_ui_event(body: &[u8]) -> Result<UiEvent, String> {
    let value: serde_json::Value =
        serde_json::from_slice(body).map_err(|error| format!("invalid UI event JSON: {error}"))?;
    let required = |key: &str| {
        value
            .get(key)
            .and_then(serde_json::Value::as_str)
            .filter(|value| !value.is_empty())
            .map(str::to_string)
            .ok_or_else(|| format!("UI event is missing '{key}'"))
    };
    let mut payload = BTreeMap::new();
    if let Some(values) = value.get("payload").and_then(serde_json::Value::as_object) {
        for (key, value) in values {
            if !value.is_null() {
                payload.insert(
                    key.clone(),
                    value
                        .as_str()
                        .map(str::to_string)
                        .unwrap_or_else(|| value.to_string()),
                );
            }
        }
    }
    Ok(UiEvent {
        screen: required("screen")?,
        widget: value
            .get("widget")
            .and_then(serde_json::Value::as_str)
            .unwrap_or_default()
            .to_string(),
        widget_id: value
            .get("widgetId")
            .and_then(serde_json::Value::as_str)
            .map(str::to_string),
        name: required("event")?,
        handler: required("handler")?,
        payload,
    })
}

fn write_response(
    stream: &mut TcpStream,
    status: &str,
    reason: &str,
    content_type: &str,
    body: &[u8],
    head_only: bool,
) -> std::io::Result<()> {
    write!(
        stream,
        "HTTP/1.1 {status} {reason}\r\nContent-Type: {content_type}\r\nContent-Length: {}\r\nCache-Control: no-store\r\nX-Content-Type-Options: nosniff\r\nConnection: close\r\n\r\n",
        body.len()
    )?;
    if !head_only && status != "204" {
        stream.write_all(body)?;
    }
    Ok(())
}

fn escape_html(value: &str) -> String {
    value
        .replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
        .replace('\'', "&#39;")
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ui_runtime::{compile_ui, TargetPlatform};

    #[test]
    fn generated_bundle_contains_current_widget_tree_and_layout_styles() {
        let source = r#"
    pub screen HomeScreen
        column
            card
                padding
                    column
                        text "SDK renderer"
                        divider
                        center
                            button "Continue"
            wrap
                text "Web"
                text "Windows"
                text "Adaptive"
            stack
                surface
                    text "Layered surface"
                center
                    button "Overlay"
            row
                spacer
                button "Cancel"
        "#;
        let document = compile_ui(source, TargetPlatform::Web, 1280.0, 800.0, false).unwrap();
        let js = render_app_js(&document);

        assert!(js.contains("SDK renderer"));
        assert!(js.contains("Continue"));
        assert!(js.contains("Cancel"));
        assert!(js.contains("kind:\"card\""));
        assert!(js.contains("kind:\"divider\""));
        assert!(js.contains("kind:\"wrap\""));
        assert!(js.contains("kind:\"stack\""));
        assert!(js.contains("kind:\"surface\""));
        assert!(APP_JS.contains("lumex-divider"));
        assert!(APP_JS.contains("lumex-spacer"));
        assert!(STYLES_CSS.contains(".lumex-stack > *"));
        assert!(STYLES_CSS.contains(".lumex-wrap"));
        assert!(STYLES_CSS.contains("@media (max-width: 560px)"));
        assert!(STYLES_CSS.contains(".lumex-screen-ide #left-dock, .lumex-screen-ide #center-area"));
        assert!(!STYLES_CSS.contains("#search-divider ~ * { display: none; }"));
        assert!(!STYLES_CSS.contains("#emulator-divider ~ * { display: none; }"));
    }

    #[test]
    fn html_screen_title_is_escaped() {
        let html = render_index_html("<Home & More>");
        assert!(html.contains("<title>&lt;Home &amp; More&gt;</title>"));
    }

    #[test]
    fn bundle_preserves_dynamic_event_bindings_and_widget_properties() {
        let source = r#"pub screen DynamicEvents
    button "Continue"
        widgetId: "continue-action"
        onTap: continueFlow
"#;
        let document = compile_ui(source, TargetPlatform::Web, 640.0, 480.0, false).unwrap();
        let js = render_app_js(&document);

        assert!(
            js.contains(r#"properties:{"label":"\"Continue\"","widgetId":"\"continue-action\""}"#)
        );
        assert!(js.contains(r#"events:{"onTap":"continueFlow"}"#));
        assert!(js.contains("new CustomEvent('lumex-event'"));
        assert!(js.contains("widgetId: element.id || null"));
        assert!(js.contains("handler,"));
    }

    #[test]
    fn renders_unimplemented_catalog_widgets_through_generic_schema_fallback() {
        let source = r#"pub screen QuantumWorkbench
    QuantumCircuitCanvas
        widgetId: "circuit-main"
        onGateDrop: addGate
        slot circuitCanvas:
            text "Drop a gate"
"#;
        let document = compile_ui(source, TargetPlatform::Web, 960.0, 640.0, false).unwrap();
        let js = render_app_js(&document);

        assert!(js.contains(r#"kind:"custom",bounds:"#));
        assert!(js.contains(r#"name:"QuantumCircuitCanvas""#));
        assert!(js.contains(r#"events:{"onGateDrop":"addGate"}"#));
        assert!(APP_JS.contains("node.kind === 'custom'"));
        assert!(STYLES_CSS.contains(".lumex-widget"));
    }

    #[test]
    fn renders_common_catalog_controls_as_native_web_elements() {
        let source = r#"pub screen CatalogControls
    Scaffold
        AppBar
            title: "Settings"
        TextField
            widgetId: "email-field"
            labelText: "Email"
            hintText: "name@example.com"
            onChanged: updateEmail
        Switch
            widgetId: "notifications"
            value: true
            onChanged: setNotifications
        Slider
            widgetId: "volume"
            min: 0
            max: 100
            value: 30
            onChanged: setVolume
        LinearProgressIndicator
            widgetId: "upload-progress"
            value: 0.6
        Icon
            widgetId: "settings-icon"
            icon: "settings"
"#;
        let document = compile_ui(source, TargetPlatform::Web, 960.0, 640.0, false).unwrap();
        let js = render_app_js(&document);

        assert!(js.contains(r#"name:"TextField""#));
        assert!(js.contains(r#"name:"Switch""#));
        assert!(js.contains(r#"name:"LinearProgressIndicator""#));
        assert!(APP_JS.contains("document.createElement(multiline ? 'textarea' : 'input')"));
        assert!(APP_JS.contains("control.type = name.startsWith('radio') ? 'radio' : 'checkbox'"));
        assert!(APP_JS.contains("control.type = 'range'"));
        assert!(APP_JS.contains("className = 'lumex-progress'"));
        assert!(APP_JS.contains("name === 'appbar' ? 'header'"));
        assert!(STYLES_CSS.contains(".lumex-choice-switch"));
        assert!(STYLES_CSS.contains(".lumex-progress-value"));
    }

    #[test]
    fn renders_range_slider_values_and_avatar_background_images() {
        let source = r#"pub screen DisplayControls
    RangeSlider
        widgetId: "range"
        values: "[20,70]"
        min: 0
        max: 100
        onChanged: updateRange
    CircleAvatar
        widgetId: "avatar"
        backgroundImage: "data:image/svg+xml,%3Csvg%3E%3C/svg%3E"
        semanticsLabel: "Sample avatar"
"#;
        let document = compile_ui(source, TargetPlatform::Web, 640.0, 480.0, false).unwrap();
        let js = render_app_js(&document);

        assert!(js.contains(r#"name:"RangeSlider""#));
        assert!(js.contains(r#"name:"CircleAvatar""#));
        assert!(APP_JS.contains("JSON.parse(rawRangeValues)"));
        assert!(APP_JS.contains("'backgroundImage', 'foregroundImage'"));
    }

    #[test]
    fn live_bundle_exposes_revision_and_serves_current_version() {
        let document = compile_ui(
            "pub screen Live\n    text \"Initial\"\n",
            TargetPlatform::Web,
            640.0,
            480.0,
            false,
        )
        .unwrap();
        let bundle = render_web_bundle_revision(&document, 7, true);
        assert!(bundle.app_js.contains("revision:7"));
        assert!(bundle.app_js.contains("fetch('/version'"));
        assert!(bundle.app_js.contains("fetch('/event'"));

        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let address = listener.local_addr().unwrap();
        let mut client = TcpStream::connect(address).unwrap();
        let (mut server, _) = listener.accept().unwrap();
        client
            .write_all(b"GET /version HTTP/1.1\r\nHost: localhost\r\n\r\n")
            .unwrap();
        serve_connection(&mut server, &bundle, 7, &|_| Ok(BTreeMap::new())).unwrap();
        drop(server);
        let mut response = String::new();
        client.read_to_string(&mut response).unwrap();

        assert!(response.ends_with("\r\n\r\n7"));
    }

    #[test]
    fn live_event_route_dispatches_lumex_handler_and_returns_state() {
        let document = compile_ui(
            "pub screen Live\n    button \"Increment\"\n        onTap: increment\n",
            TargetPlatform::Web,
            640.0,
            480.0,
            false,
        )
        .unwrap();
        let bundle = render_web_bundle_revision(&document, 0, true);
        let body = r#"{"screen":"Live","widget":"Button","widgetId":null,"event":"onTap","handler":"increment","payload":{"type":"click","value":null,"checked":null}}"#;

        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let address = listener.local_addr().unwrap();
        let mut client = TcpStream::connect(address).unwrap();
        let (mut server, _) = listener.accept().unwrap();
        write!(
            client,
            "POST /event HTTP/1.1\r\nHost: localhost\r\nContent-Type: application/json\r\nContent-Length: {}\r\n\r\n{}",
            body.len(),
            body
        )
        .unwrap();
        let dispatch = |event: UiEvent| {
            assert_eq!(event.handler, "increment");
            let mut state = BTreeMap::new();
            state.insert("AppStore.count".to_string(), "1".to_string());
            Ok(state)
        };
        serve_connection(&mut server, &bundle, 0, &dispatch).unwrap();
        drop(server);
        let mut response = String::new();
        client.read_to_string(&mut response).unwrap();

        assert!(response.starts_with("HTTP/1.1 200 OK"));
        assert!(response.ends_with(r#"{"AppStore.count":"1"}"#));
    }
}
