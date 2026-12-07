    (function () {
window.lumexFormatSource = async function (source) {
    const res = await fetch('/api/fmt', {
        method: 'POST',
        headers: { 'Content-Type': 'application/json' },
        body: JSON.stringify({ code: String(source || '') })
    });
    const data = await res.json();
    if (!res.ok || !data.success) {
        throw new Error(data.error || res.statusText || 'Format failed');
    }
    return typeof data.formatted === 'string' ? data.formatted : String(source || '');
};

window.lumexFormatDocument = async function () {
    const editor = document.getElementById('codeEditor');
    if (!editor) return;
    const source = editor.value || '';
    try {
        const formatted = await window.lumexFormatSource(source);
        if (formatted !== source) {
            editor.value = formatted;
            syncEditorFormatToProject(formatted);
            if (typeof logToConsole === 'function') {
                logToConsole('[lumex fmt] Formatted document (80-char wrap, round-trip AST verified).');
            }
        } else {
            if (typeof logToConsole === 'function') {
                logToConsole('[lumex fmt] Document already formatted (round-trip AST verified).');
            }
        }
    } catch (err) {
        if (typeof logToConsole === 'function') {
            logToConsole(`[lumex fmt] Request failed: ${err.message}`, 'error');
        }
    }
};

class BlochSphereView {
    constructor(canvas) {
        this.canvas = canvas;
        this.ctx = canvas.getContext('2d');
        this.theta = 0.79;
        this.phi = 0.52;
        this.viewYaw = 0.35;
        this.animate = true;
        this._raf = null;
    }

    setAngles(theta, phi) {
        this.theta = theta;
        this.phi = phi;
        this.draw();
    }

    project(x, y, z, cx, cy, r) {
        const cosY = Math.cos(this.viewYaw);
        const sinY = Math.sin(this.viewYaw);
        const rx = x * cosY - y * sinY;
        const ry = x * sinY + y * cosY;
        const tilt = 0.34;
        const px = cx + rx * r;
        const py = cy - z * r * 0.92 + ry * r * tilt;
        return { x: px, y: py, depth: ry };
    }

    draw() {
        const ctx = this.ctx;
        if (!ctx) return;
        const w = this.canvas.width;
        const h = this.canvas.height;
        const cx = w / 2;
        const cy = h / 2;
        const r = Math.min(w, h) * 0.36;

        ctx.clearRect(0, 0, w, h);
        ctx.fillStyle = '#020617';
        ctx.fillRect(0, 0, w, h);

        // Outer sphere
        ctx.strokeStyle = '#334155';
        ctx.lineWidth = 1.4;
        ctx.beginPath();
        ctx.arc(cx, cy, r, 0, Math.PI * 2);
        ctx.stroke();

        // Latitude & longitude wireframe rings
        ctx.strokeStyle = 'rgba(56, 189, 248, 0.22)';
        ctx.lineWidth = 1;
        for (const lat of [-0.5, 0, 0.5]) {
            const rr = Math.sqrt(1 - lat * lat);
            ctx.beginPath();
            for (let a = 0; a <= 48; a++) {
                const ang = (a / 48) * Math.PI * 2;
                const pt = this.project(rr * Math.cos(ang), rr * Math.sin(ang), lat, cx, cy, r);
                if (a === 0) ctx.moveTo(pt.x, pt.y);
                else ctx.lineTo(pt.x, pt.y);
            }
            ctx.stroke();
        }
        for (const lon of [0, Math.PI / 2]) {
            ctx.beginPath();
            for (let a = 0; a <= 48; a++) {
                const ang = (a / 48) * Math.PI * 2;
                const pt = this.project(Math.sin(ang) * Math.cos(lon), Math.sin(ang) * Math.sin(lon), Math.cos(ang), cx, cy, r);
                if (a === 0) ctx.moveTo(pt.x, pt.y);
                else ctx.lineTo(pt.x, pt.y);
            }
            ctx.stroke();
        }

        // Axes
        const p0 = this.project(0, 0, 1, cx, cy, r);
        const p1 = this.project(0, 0, -1, cx, cy, r);
        const pPlus = this.project(1, 0, 0, cx, cy, r);
        const pMinus = this.project(-1, 0, 0, cx, cy, r);
        ctx.strokeStyle = '#475569';
        ctx.setLineDash([3, 3]);
        ctx.beginPath();
        ctx.moveTo(p0.x, p0.y); ctx.lineTo(p1.x, p1.y);
        ctx.moveTo(pPlus.x, pPlus.y); ctx.lineTo(pMinus.x, pMinus.y);
        ctx.stroke();
        ctx.setLineDash([]);

        // Pole and equator labels
        ctx.fillStyle = '#cbd5e1';
        ctx.font = 'bold 11px monospace';
        ctx.textAlign = 'center';
        ctx.fillText('|0⟩', p0.x, p0.y - 8);
        ctx.fillText('|1⟩', p1.x, p1.y + 15);
        ctx.fillStyle = '#94a3b8';
        ctx.font = '10px monospace';
        ctx.fillText('|+⟩', pPlus.x + (pPlus.x >= cx ? 14 : -14), pPlus.y + 3);
        ctx.fillText('|-⟩', pMinus.x + (pMinus.x >= cx ? 14 : -14), pMinus.y + 3);

        // State vector
        const sx = Math.sin(this.theta) * Math.cos(this.phi);
        const sy = Math.sin(this.theta) * Math.sin(this.phi);
        const sz = Math.cos(this.theta);
        const tip = this.project(sx, sy, sz, cx, cy, r);

        ctx.strokeStyle = '#22d3ee';
        ctx.lineWidth = 2.6;
        ctx.beginPath();
        ctx.moveTo(cx, cy);
        ctx.lineTo(tip.x, tip.y);
        ctx.stroke();

        const angle = Math.atan2(tip.y - cy, tip.x - cx);
        ctx.fillStyle = '#22d3ee';
        ctx.beginPath();
        ctx.moveTo(tip.x, tip.y);
        ctx.lineTo(tip.x - 8 * Math.cos(angle - 0.4), tip.y - 8 * Math.sin(angle - 0.4));
        ctx.lineTo(tip.x - 8 * Math.cos(angle + 0.4), tip.y - 8 * Math.sin(angle + 0.4));
        ctx.closePath();
        ctx.fill();

        const alpha = Math.cos(this.theta / 2).toFixed(2);
        const betaMag = Math.sin(this.theta / 2);
        const betaRe = (betaMag * Math.cos(this.phi)).toFixed(2);
        const betaIm = (betaMag * Math.sin(this.phi)).toFixed(2);
        const readout = document.getElementById('blochCoordsReadout');
        if (readout) {
            readout.textContent = `|ψ⟩ = ${alpha}|0⟩ + (${betaRe} ${Number(betaIm) >= 0 ? '+' : '-'} ${Math.abs(Number(betaIm)).toFixed(2)}i)|1⟩`;
        }
    }

    startLoop() {
        if (this._raf) return;
        const tick = () => {
            if (this.animate) {
                this.viewYaw = (this.viewYaw + 0.012) % (Math.PI * 2);
                const pane = document.getElementById('paneQuantum');
                if (pane && !pane.classList.contains('hidden')) {
                    this.draw();
                }
            }
            this._raf = requestAnimationFrame(tick);
        };
        this._raf = requestAnimationFrame(tick);
    }
}

class QuantumCircuitCanvas {
    constructor(canvas) {
        this.canvas = canvas;
        this.ctx = canvas.getContext('2d');
        this.numQubits = 3;
        this.gates = [
            { type: 'H', target: 0 },
            { type: 'CNOT', control: 0, target: 1 },
            { type: 'X', target: 2 },
            { type: 'M', target: 0 },
            { type: 'M', target: 1 }
        ];
    }

    draw() {
        const ctx = this.ctx;
        if (!ctx) return;
        const w = this.canvas.width;
        const h = this.canvas.height;
        ctx.clearRect(0, 0, w, h);
        ctx.fillStyle = '#020617';
        ctx.fillRect(0, 0, w, h);

        const padX = 36;
        const rightPad = 40;
        const rowGap = h / (this.numQubits + 1);
        const wireEnd = w - rightPad;

        // Qubit wires + labels
        ctx.font = '11px monospace';
        for (let q = 0; q < this.numQubits; q++) {
            const y = Math.round((q + 1) * rowGap);
            ctx.fillStyle = '#94a3b8';
            ctx.textAlign = 'right';
            ctx.fillText(`q${q}`, padX - 8, y + 4);

            ctx.strokeStyle = '#334155';
            ctx.lineWidth = 1.5;
            ctx.beginPath();
            ctx.moveTo(padX, y);
            ctx.lineTo(wireEnd, y);
            ctx.stroke();
        }

        // Measurement output column header
        ctx.fillStyle = '#64748b';
        ctx.font = '9px monospace';
        ctx.textAlign = 'center';
        ctx.fillText('OUT', wireEnd + 18, 14);

        const cols = Math.max(this.gates.length, 1);
        const usableW = Math.max(wireEnd - padX - 20, 60);
        const stepX = Math.min(44, usableW / cols);

        this.gates.forEach((g, idx) => {
            const x = padX + 20 + idx * stepX;
            const yTarget = Math.round((g.target + 1) * rowGap);
            if (g.type === 'CNOT' && typeof g.control === 'number') {
                const yCtrl = Math.round((g.control + 1) * rowGap);
                ctx.strokeStyle = '#34d399';
                ctx.lineWidth = 2;
                ctx.beginPath();
                ctx.moveTo(x, yCtrl);
                ctx.lineTo(x, yTarget);
                ctx.stroke();

                ctx.fillStyle = '#34d399';
                ctx.beginPath();
                ctx.arc(x, yCtrl, 4.5, 0, Math.PI * 2);
                ctx.fill();

                ctx.strokeStyle = '#34d399';
                ctx.beginPath();
                ctx.arc(x, yTarget, 9, 0, Math.PI * 2);
                ctx.stroke();
                ctx.beginPath();
                ctx.moveTo(x - 6, yTarget); ctx.lineTo(x + 6, yTarget);
                ctx.moveTo(x, yTarget - 6); ctx.lineTo(x, yTarget + 6);
                ctx.stroke();
            } else if (g.type === 'M') {
                ctx.fillStyle = '#1e293b';
                ctx.strokeStyle = '#f59e0b';
                ctx.lineWidth = 1.5;
                ctx.fillRect(x - 11, yTarget - 11, 22, 22);
                ctx.strokeRect(x - 11, yTarget - 11, 22, 22);
                ctx.fillStyle = '#fbbf24';
                ctx.font = 'bold 11px monospace';
                ctx.textAlign = 'center';
                ctx.fillText('M', x, yTarget + 4);
            } else {
                const colors = { H: '#22d3ee', X: '#818cf8', Y: '#c084fc', Z: '#f472b6' };
                const c = colors[g.type] || '#38bdf8';
                ctx.fillStyle = '#0f172a';
                ctx.strokeStyle = c;
                ctx.lineWidth = 1.6;
                ctx.fillRect(x - 11, yTarget - 11, 22, 22);
                ctx.strokeRect(x - 11, yTarget - 11, 22, 22);
                ctx.fillStyle = c;
                ctx.font = 'bold 11px monospace';
                ctx.textAlign = 'center';
                ctx.fillText(g.type, x, yTarget + 4);
            }
        });

        // Measurement output probabilities
        for (let q = 0; q < this.numQubits; q++) {
            const y = Math.round((q + 1) * rowGap);
            const hasH = this.gates.some(g => g.type === 'H' && g.target === q);
            const hasX = this.gates.some(g => g.type === 'X' && g.target === q);
            const prob = hasH ? '0.50' : (hasX ? '1.00' : '0.00');
            ctx.fillStyle = '#38bdf8';
            ctx.font = '10px monospace';
            ctx.textAlign = 'center';
            ctx.fillText(prob, wireEnd + 18, y + 4);
        }
    }
}

let blochView = null;
let circuitView = null;
let probHistView = null;
let foldLayoutView = null;

class ProbabilityHistogram {
    constructor(canvas) {
        this.canvas = canvas;
        this.ctx = canvas.getContext('2d');
        this.probs = [1, 0, 0, 0, 0, 0, 0, 0];
    }
    setProbs(probs) {
        this.probs = probs && probs.length ? probs : [1, 0, 0, 0, 0, 0, 0, 0];
        this.draw();
    }
    draw() {
        const { ctx, canvas } = this;
        const W = canvas.width, H = canvas.height;
        ctx.clearRect(0, 0, W, H);
        ctx.fillStyle = '#020617';
        ctx.fillRect(0, 0, W, H);
        const n = Math.min(8, this.probs.length);
        const padL = 16, padR = 12, padT = 14, padB = 22;
        const plotW = W - padL - padR;
        const plotH = H - padT - padB;
        const slotW = plotW / n;
        const barW = Math.max(10, slotW - 10);
        for (let i = 0; i < n; i++) {
            const p = Math.max(0, Math.min(1, this.probs[i] || 0));
            const bh = p * plotH;
            const x = padL + i * slotW + (slotW - barW) / 2;
            const y = padT + plotH - bh;
            const grad = ctx.createLinearGradient(x, padT, x, padT + plotH);
            grad.addColorStop(0, '#22d3ee');
            grad.addColorStop(1, '#6366f1');
            ctx.fillStyle = '#0f172a';
            ctx.fillRect(x, padT, barW, plotH);
            ctx.fillStyle = grad;
            ctx.fillRect(x, y, barW, bh);
            ctx.fillStyle = '#94a3b8';
            ctx.font = '9px monospace';
            ctx.textAlign = 'center';
            ctx.fillText('|' + i.toString(2).padStart(3, '0') + '⟩', x + barW / 2, H - 6);
            if (p > 0.01) {
                ctx.fillStyle = '#e2e8f0';
                ctx.fillText((p * 100).toFixed(0) + '%', x + barW / 2, Math.max(10, y - 3));
            }
        }
    }
}

function computeCircuitProbabilities(gates, numQubits) {
    const n = Math.min(3, Math.max(1, numQubits || 3));
    const dim = 1 << n;
    let state = Array.from({ length: dim }, (_, i) => (i === 0 ? 1 : 0));
    for (const g of (gates || [])) {
        const t = (g.target ?? 0) % n;
        const bit = 1 << (n - 1 - t);
        if (g.type === 'H') {
            const next = new Array(dim).fill(0);
            const s = Math.SQRT1_2;
            for (let i = 0; i < dim; i++) {
                const partner = i ^ bit;
                if ((i & bit) === 0) {
                    next[i] = (state[i] + state[partner]) * s;
                    next[partner] = (state[i] - state[partner]) * s;
                }
            }
            state = next;
        } else if (g.type === 'X' || g.type === 'Y') {
            const next = new Array(dim).fill(0);
            for (let i = 0; i < dim; i++) next[i ^ bit] = state[i];
            state = next;
        } else if (g.type === 'Z') {
            for (let i = 0; i < dim; i++) if (i & bit) state[i] = -state[i];
        } else if (g.type === 'CNOT') {
            const c = (g.control ?? 0) % n;
            const cbit = 1 << (n - 1 - c);
            const next = state.slice();
            for (let i = 0; i < dim; i++) {
                if ((i & cbit) !== 0 && (i & bit) === 0) {
                    const j = i ^ bit;
                    const tmp = next[i]; next[i] = next[j]; next[j] = tmp;
                }
            }
            state = next;
        }
    }
    const probs = state.map(a => a * a);
    while (probs.length < 8) probs.push(0);
    return probs;
}

class FoldLayoutCanvas {
    constructor(canvas) {
        this.canvas = canvas;
        this.ctx = canvas.getContext('2d');
        this.mode = 'dual';
        this.angle = 110;
    }
    draw(mode = this.mode, angle = this.angle) {
        this.mode = mode;
        this.angle = Number(angle);
        const { ctx, canvas } = this;
        const W = canvas.width, H = canvas.height;
        ctx.clearRect(0, 0, W, H);
        ctx.fillStyle = '#020617';
        ctx.fillRect(0, 0, W, H);

        const rad = (this.angle * Math.PI) / 180;
        const cx = W / 2, cy = H / 2 + 12;
        const panelW = this.mode === 'triple' ? 70 : 95;
        const panelH = 68;
        const posture = this.angle >= 170 ? 'Flat (Open)' : (this.angle <= 20 ? 'Closed' : (this.mode === 'tabletop' ? 'Tabletop' : (this.mode === 'triple' ? 'TripleFold Z-Tent' : 'DualFold Book')));

        ctx.strokeStyle = '#6366f1';
        ctx.lineWidth = 2;

        if (this.mode === 'flat') {
            ctx.fillStyle = '#1e1b4b';
            ctx.fillRect(cx - 105, cy - panelH / 2, 210, panelH);
            ctx.strokeRect(cx - 105, cy - panelH / 2, 210, panelH);
        } else if (this.mode === 'triple') {
            const tilt = Math.cos(rad / 2) * 26;
            ctx.fillStyle = '#1e1b4b';
            // Left panel
            ctx.beginPath();
            ctx.moveTo(cx - panelW * 1.4, cy - panelH / 2 + tilt);
            ctx.lineTo(cx - panelW * 0.45, cy - panelH / 2);
            ctx.lineTo(cx - panelW * 0.45, cy + panelH / 2);
            ctx.lineTo(cx - panelW * 1.4, cy + panelH / 2 + tilt);
            ctx.closePath(); ctx.fill(); ctx.stroke();
            // Center panel
            ctx.fillRect(cx - panelW * 0.45, cy - panelH / 2, panelW * 0.9, panelH);
            ctx.strokeRect(cx - panelW * 0.45, cy - panelH / 2, panelW * 0.9, panelH);
            // Right panel
            ctx.beginPath();
            ctx.moveTo(cx + panelW * 0.45, cy - panelH / 2);
            ctx.lineTo(cx + panelW * 1.4, cy - panelH / 2 - tilt);
            ctx.lineTo(cx + panelW * 1.4, cy + panelH / 2 - tilt);
            ctx.lineTo(cx + panelW * 0.45, cy + panelH / 2);
            ctx.closePath(); ctx.fill(); ctx.stroke();
        } else {
            const tilt = Math.cos(rad / 2) * 28;
            ctx.fillStyle = '#1e1b4b';
            // Left wing
            ctx.beginPath();
            ctx.moveTo(cx - panelW, cy - panelH / 2 - tilt);
            ctx.lineTo(cx - 2, cy - panelH / 2);
            ctx.lineTo(cx - 2, cy + panelH / 2);
            ctx.lineTo(cx - panelW, cy + panelH / 2 - tilt);
            ctx.closePath(); ctx.fill(); ctx.stroke();
            // Right wing
            ctx.beginPath();
            ctx.moveTo(cx + 2, cy - panelH / 2);
            ctx.lineTo(cx + panelW, cy - panelH / 2 - tilt);
            ctx.lineTo(cx + panelW, cy + panelH / 2 - tilt);
            ctx.lineTo(cx + 2, cy + panelH / 2);
            ctx.closePath(); ctx.fill(); ctx.stroke();
            // Hinge spine
            ctx.fillStyle = '#38bdf8';
            ctx.fillRect(cx - 2, cy - panelH / 2 - 2, 4, panelH + 4);
        }

        ctx.fillStyle = '#a5b4fc';
        ctx.font = 'bold 10px sans-serif';
        ctx.textAlign = 'center';
        ctx.fillText(`${posture} · ${this.angle}°`, cx, 16);
    }
}

function initQuantumViews() {
    const bCanvas = document.getElementById('blochSphereCanvas');
    const cCanvas = document.getElementById('quantumCircuitCanvas');
    const pCanvas = document.getElementById('probHistCanvas');
    const fCanvas = document.getElementById('foldLayoutCanvas');
    if (bCanvas && !blochView) {
        blochView = new BlochSphereView(bCanvas);
        blochView.draw();
        blochView.startLoop();
    }
    if (cCanvas && !circuitView) {
        circuitView = new QuantumCircuitCanvas(cCanvas);
        circuitView.draw();
    }
    if (pCanvas && !probHistView) {
        probHistView = new ProbabilityHistogram(pCanvas);
        probHistView.setProbs(computeCircuitProbabilities(circuitView?.gates, circuitView?.numQubits));
    }
    if (fCanvas && !foldLayoutView) {
        foldLayoutView = new FoldLayoutCanvas(fCanvas);
        foldLayoutView.draw('dual', 110);
    }
    const thetaEl = document.getElementById('blochThetaSlider');
    const phiEl = document.getElementById('blochPhiSlider');
    const animEl = document.getElementById('blochAnimateChk');
    if (thetaEl && phiEl) {
        const update = () => {
            const t = Number(thetaEl.value) / 100;
            const p = Number(phiEl.value) / 100;
            document.getElementById('blochThetaVal').textContent = t.toFixed(2);
            document.getElementById('blochPhiVal').textContent = p.toFixed(2);
            blochView?.setAngles(t, p);
        };
        thetaEl.addEventListener('input', update);
        phiEl.addEventListener('input', update);
    }
    if (animEl) {
        animEl.addEventListener('change', () => {
            if (blochView) blochView.animate = animEl.checked;
        });
    }
}

window.lumexQuantumRenderAll = function () {
    initQuantumViews();
    blochView?.draw();
    circuitView?.draw();
    if (probHistView && circuitView) {
        probHistView.setProbs(computeCircuitProbabilities(circuitView.gates, circuitView.numQubits));
    }
};

window.lumexProbHistDemo = function () {
    initQuantumViews();
    probHistView?.setProbs([0.5, 0, 0, 0.5, 0, 0, 0, 0]);
};

window.lumexProbHistClear = function () {
    initQuantumViews();
    probHistView?.setProbs([1, 0, 0, 0, 0, 0, 0, 0]);
};

window.lumexQuantumAddGate = function (type, target, target2) {
    initQuantumViews();
    if (!circuitView) return;
    if (type === 'CNOT') circuitView.gates.push({ type: 'CNOT', control: target, target: target2 ?? 1 });
    else circuitView.gates.push({ type, target });
    if (type === 'H' && blochView) {
        blochView.setAngles(Math.PI / 2, 0);
    } else if (type === 'X' && blochView) {
        blochView.setAngles(Math.PI, 0);
    }
    circuitView.draw();
    probHistView?.setProbs(computeCircuitProbabilities(circuitView.gates, circuitView.numQubits));
};

window.lumexQuantumResetCircuit = function () {
    initQuantumViews();
    if (!circuitView) return;
    circuitView.gates = [];
    circuitView.draw();
    blochView?.setAngles(0, 0);
    probHistView?.setProbs([1, 0, 0, 0, 0, 0, 0, 0]);
};

window.lumexQuantumSyncFromEditor = function () {
    initQuantumViews();
    const code = document.getElementById('codeEditor')?.value || '';
    const gates = [];
    let qubits = 3;
    const allocMatch = code.match(/lx_qubit_alloc\s*\(\s*(\d+)\s*\)/);
    if (allocMatch) qubits = Math.max(1, Math.min(6, Number(allocMatch[1])));
    for (const line of code.split('\n')) {
        const h = line.match(/lx_gate_hadamard\s*\([^,]*,\s*(\d+)/);
        if (h) gates.push({ type: 'H', target: Number(h[1]) % qubits });
        const cx = line.match(/lx_gate_cx\s*\([^,]*,\s*(\d+)\s*,\s*(\d+)/);
        if (cx) gates.push({ type: 'CNOT', control: Number(cx[1]) % qubits, target: Number(cx[2]) % qubits });
        const rz = line.match(/lx_gate_rz\s*\([^,]*,\s*(\d+)/);
        if (rz) gates.push({ type: 'Z', target: Number(rz[1]) % qubits });
        const rx = line.match(/lx_gate_rx\s*\([^,]*,\s*(\d+)/);
        if (rx) gates.push({ type: 'X', target: Number(rx[1]) % qubits });
        const meas = line.match(/lx_measure\s*\([^,]*,\s*(\d+)/);
        if (meas) gates.push({ type: 'M', target: Number(meas[1]) % qubits });
    }
    if (circuitView) {
        circuitView.numQubits = qubits;
        if (gates.length > 0) circuitView.gates = gates;
        const badge = document.getElementById('quantumQubitCountBadge');
        if (badge) badge.textContent = `${qubits} Qubit${qubits === 1 ? '' : 's'}`;
        circuitView.draw();
        probHistView?.setProbs(computeCircuitProbabilities(circuitView.gates, circuitView.numQubits));
    }
};

// --- AgiStreamBubble & AgiActionChip ---
let agiStreamTimer = null;
window.lumexAgiStream = function (text) {
    const bubble = document.getElementById('agiStreamBubble');
    const out = document.getElementById('agiStreamText');
    if (!bubble || !out) return;
    bubble.classList.remove('hidden', 'is-done');
    if (agiStreamTimer) clearInterval(agiStreamTimer);
    const words = String(text || '').split(/\s+/);
    let idx = 0;
    out.textContent = '';
    agiStreamTimer = setInterval(() => {
        if (idx >= words.length) {
            clearInterval(agiStreamTimer);
            agiStreamTimer = null;
            return;
        }
        out.textContent += (idx > 0 ? ' ' : '') + words[idx++];
    }, 35);
};

window.lumexAgiActionChips = function (chips) {
    const wrap = document.getElementById('agiActionChips');
    if (!wrap) return;
    wrap.innerHTML = '';
    if (!chips || !chips.length) {
        wrap.classList.add('hidden');
        return;
    }
    wrap.classList.remove('hidden');
    for (const c of chips) {
        const btn = document.createElement('button');
        btn.type = 'button';
        btn.className = 'px-2 py-1 rounded-full bg-indigo-950 hover:bg-indigo-800 text-indigo-200 border border-indigo-700 text-[10px] font-medium transition';
        btn.textContent = c.label;
        btn.onclick = () => { try { c.action?.(); } catch (_) {} };
        wrap.appendChild(btn);
    }
};

// --- DualFoldLayout / TripleFoldLayout Posture Simulator ---
window.lumexRenderFoldLayout = function () {
    initQuantumViews();
    foldLayoutView?.draw();
};
window.lumexSetFoldMode = function (mode) {
    initQuantumViews();
    const angle = mode === 'flat' ? 180 : (mode === 'tabletop' ? 110 : (document.getElementById('foldAngleSlider')?.value || 110));
    const slider = document.getElementById('foldAngleSlider');
    const lbl = document.getElementById('foldAngleLabel');
    if (slider) slider.value = angle;
    if (lbl) lbl.textContent = angle + '°';
    foldLayoutView?.draw(mode, angle);
};
window.lumexSetFoldAngle = function (angle) {
    initQuantumViews();
    const lbl = document.getElementById('foldAngleLabel');
    if (lbl) lbl.textContent = angle + '°';
    const mode = document.getElementById('foldModeSelect')?.value || 'dual';
    foldLayoutView?.draw(mode, angle);
};
window.lumexSetAvdScreenMode = async function (mode) {
    if (!LUMEX_ANDROID_STATE.enabled || !LUMEX_ANDROID_STATE.booted) {
        showEmulatorStatus('AVD viewport', 'Start the real Android AVD first.', 'error');
        return;
    }
    try {
        const result = await androidAvdApi('/api/android/screen-mode', 'POST', { mode });
        if (!result.success) throw new Error(result.error || 'Could not switch the AVD viewport.');
        LUMEX_ANDROID_STATE.screenMode = mode;
        const size = result.actual_size || result.size || 'custom';
        const density = result.actual_density || result.density || '';
        setAndroidAvdStatus('Android AVD live', `${LUMEX_ANDROID_STATE.avd || 'AVD'} · ${size}${density ? ` @ ${density}dpi` : ''}`);
        showEmulatorStatus('AVD viewport', `${mode} · ${size}${density ? ` · ${density}dpi` : ''}`, 'success');
    } catch (error) {
        setAndroidAvdStatus('AVD viewport failed', error.message, true);
        showEmulatorStatus('AVD viewport', error.message, 'error');
    }
};

// --- 677-Unicode Symbol Palette ---
const LUMEX_SYMBOL_CATS = (() => {
    const cats = {
        'Dirac': ['|0⟩','|1⟩','|+⟩','|-⟩','|ψ⟩','|φ⟩','⟨0|','⟨1|','⟨ψ|','⟨φ|','⟨ψ|φ⟩','⊗','⊕','†','ℏ','ℓ'],
        'Greek': 'αβγδεζηθικλμνξοπρστυφχψωΓΔΘΛΞΠΣΦΨΩ'.split(''),
        'Math': '∑∏∫∬∭∮∂∇√∛∜∞≈≠≤≥≡≢±∓×÷·∙∘∈∉∋∌⊂⊃⊆⊇⊄⊅∪∩∀∃∄∅∧∨¬⇒⇔⊢⊨⊥∥∦∠∡∢∴∵∶∷∼≃≅∝'.split(''),
        'Arrows': '→←↑↓↔↕↖↗↘↙⇒⇐⇑⇓⇔⇕↦↤↥↧↪↩⇄⇆⇅⇆⇇⇈⇉⇊↺↻'.split(''),
        'Box': '─│┌┐└┘├┤┬┴┼═║╔╗╚╝╠╣╦╩╬╭╮╯╰╱╲╳▀▄█▌▐░▒▓■□▪▫▬▲▼◄►◆◇○●◎★☆'.split(''),
        'Sub/Sup': '₀₁₂₃₄₅₆₇₈₉₊₋₌₍₎ₐₑₒₓₔ⁰¹²³⁴⁵⁶⁷⁸⁹⁺⁻⁼⁽⁾ⁿⁱ'.split(''),
        'Quantum': ['𝐻','𝑋','𝑌','𝑍','𝐶𝑁𝑂𝑇','𝑇','𝑆','𝑅𝑥','𝑅𝑦','𝑅𝑧','𝑈','𝕀','ℂ','ℝ','ℚ','ℤ','ℕ','ℙ'],
        'Currency': '$€£¥¢₹₽₩₪₫฿₴₦₱₡₲₵₸₺₼₾™©®°¶§†‡•…‰‱′″‴'.split('')
    };
    const seen = new Set();
    for (const list of Object.values(cats)) {
        for (const s of list) seen.add(s);
    }
    const extra = [];
    const ranges = [[0x2200, 0x22FF], [0x25A0, 0x25FF], [0x27C0, 0x27EF], [0x2980, 0x29FF], [0x2A00, 0x2AFF]];
    for (const [start, end] of ranges) {
        for (let cp = start; cp <= end && seen.size < 677; cp++) {
            const ch = String.fromCodePoint(cp);
            if (!seen.has(ch)) {
                seen.add(ch);
                extra.push(ch);
            }
        }
    }
    cats['Extended'] = extra;
    return cats;
})();

let activeSymbolCat = 'All';
function renderSymbolPickerGrid(query = '') {
    const grid = document.getElementById('symbolGrid');
    const tabs = document.getElementById('symbolCategoryTabs');
    const countEl = document.getElementById('symbolCount');
    if (!grid || !tabs) return;
    const catNames = ['All', ...Object.keys(LUMEX_SYMBOL_CATS)];
    tabs.innerHTML = catNames.map(c =>
        `<button type="button" onclick="window.lumexSelectSymbolCat('${c}')" class="px-2 py-0.5 rounded text-[10px] ${activeSymbolCat === c ? 'bg-cyan-700 text-white' : 'bg-slate-800 text-slate-300 hover:bg-slate-700'}">${c}</button>`
    ).join('');
    let pool = activeSymbolCat === 'All' ? Object.values(LUMEX_SYMBOL_CATS).flat() : (LUMEX_SYMBOL_CATS[activeSymbolCat] || []);
    const q = String(query || '').trim().toLowerCase();
    if (q) pool = pool.filter(s => s.toLowerCase().includes(q));
    grid.innerHTML = pool.map(sym =>
        `<button type="button" onclick="window.lumexInsertSymbol(${JSON.stringify(sym)})" class="min-w-[28px] h-7 px-1.5 rounded bg-slate-800 hover:bg-indigo-700 text-slate-100 text-xs font-mono border border-slate-700 flex items-center justify-center" title="Insert ${sym}">${sym}</button>`
    ).join('');
    if (countEl) countEl.textContent = `${pool.length} / 677 symbols`;
}

window.lumexSelectSymbolCat = function (cat) {
    activeSymbolCat = cat;
    renderSymbolPickerGrid(document.getElementById('symbolSearch')?.value || '');
};
window.lumexFilterSymbols = function (query) {
    renderSymbolPickerGrid(query);
};
window.lumexOpenSymbolPicker = function () {
    const panel = document.getElementById('symbolPickerPanel');
    if (!panel) return;
    panel.classList.toggle('hidden');
    if (!panel.classList.contains('hidden')) {
        renderSymbolPickerGrid(document.getElementById('symbolSearch')?.value || '');
        document.getElementById('symbolSearch')?.focus();
    }
};
window.lumexInsertSymbol = function (sym) {
    const editor = document.getElementById('codeEditor');
    if (!editor) return;
    const start = editor.selectionStart ?? editor.value.length;
    const end = editor.selectionEnd ?? editor.value.length;
    editor.value = editor.value.slice(0, start) + sym + editor.value.slice(end);
    editor.selectionStart = editor.selectionEnd = start + sym.length;
    editor.focus();
    editor.dispatchEvent(new Event('input', { bubbles: true }));
};

const materialIconsForPicker = window.LUMEX_WIDGET_CATALOG?.materialIcons?.icons || [];
const materialColorsForPicker = (() => {
    const entries = [];
    (window.LUMEX_WIDGET_CATALOG?.materialColors?.colors || []).forEach(color => {
        entries.push({ name: color.name, lumexConstant: color.lumexConstant, hex: color.hex, kind: color.kind });
    });
    (window.LUMEX_WIDGET_CATALOG?.materialColors?.swatches || []).forEach(swatch => {
        swatch.shades.forEach(shade => {
            entries.push({ name: shade.name, lumexConstant: shade.lumexConstant, hex: shade.hex, kind: swatch.kind });
        });
    });
    return entries;
})();
const materialIconStylesForPicker = ['filled', 'outlined', 'rounded', 'sharp'];
let activeMaterialTab = 'icons';
let activeMaterialIconStyle = 'filled';
const materialIconClassForPicker = style => style === 'filled'
    ? 'lumex-material-icon'
    : `lumex-material-icon lumex-material-icon-${style}`;
function renderMaterialPickerTabs() {
    const tabs = document.getElementById('materialCategoryTabs');
    const styleTabs = document.getElementById('materialIconStyleTabs');
    if (tabs) {
        tabs.innerHTML = ['icons', 'colors'].map(tab =>
            `<button type="button" onclick="window.lumexSelectMaterialTab('${tab}')" class="px-2 py-0.5 rounded text-[10px] ${activeMaterialTab === tab ? 'bg-emerald-700 text-white' : 'bg-slate-800 text-slate-300 hover:bg-slate-700'}">${tab === 'icons' ? 'Icons' : 'Colors'}</button>`
        ).join('');
    }
    if (styleTabs) {
        styleTabs.classList.toggle('hidden', activeMaterialTab !== 'icons');
        styleTabs.innerHTML = materialIconStylesForPicker.map(style =>
            `<button type="button" onclick="window.lumexSelectMaterialIconStyle('${style}')" class="px-2 py-0.5 rounded text-[10px] ${activeMaterialIconStyle === style ? 'bg-cyan-700 text-white' : 'bg-slate-800 text-slate-300 hover:bg-slate-700'}">${style}</button>`
        ).join('');
    }
}
function renderMaterialPickerGrid(query = '') {
    const grid = document.getElementById('materialGrid');
    const countEl = document.getElementById('materialCount');
    if (!grid) return;
    renderMaterialPickerTabs();
    const q = String(query || '').trim().toLowerCase();
    if (activeMaterialTab === 'icons') {
        const pool = materialIconsForPicker.filter(icon =>
            (!q || icon.name.toLowerCase().includes(q) || icon.iconName.toLowerCase().includes(q) || icon.label.toLowerCase().includes(q))
            && icon.style === activeMaterialIconStyle
        );
        const visible = pool.slice(0, 400);
        grid.innerHTML = visible.map(icon =>
            `<button type="button" onclick="window.lumexInsertSymbol(${JSON.stringify(icon.lumexConstant)})" class="h-10 min-w-[40px] px-2 rounded bg-slate-800 hover:bg-emerald-700 text-slate-100 border border-slate-700 flex flex-col items-center justify-center" title="Insert ${icon.lumexConstant} · ${icon.codepointHex}"><span class="text-base ${materialIconClassForPicker(icon.style)}">${String.fromCodePoint(icon.codepoint)}</span><span class="text-[8px] text-slate-400">${icon.name}</span></button>`
        ).join('');
        if (countEl) countEl.textContent = `${pool.length} / ${materialIconsForPicker.length} icons · showing ${visible.length}`;
    } else {
        const pool = materialColorsForPicker.filter(color =>
            !q || color.name.toLowerCase().includes(q) || color.lumexConstant.toLowerCase().includes(q) || color.hex.toLowerCase().includes(q)
        );
        const visible = pool.slice(0, 400);
        grid.innerHTML = visible.map(color =>
            `<button type="button" onclick="window.lumexInsertSymbol(${JSON.stringify(color.lumexConstant)})" class="h-10 px-2 rounded bg-slate-800 hover:bg-rose-700 text-slate-200 border border-slate-700 flex items-center gap-2 text-[10px]" title="Insert ${color.lumexConstant} · ${color.hex}"><span class="w-5 h-5 rounded border border-slate-600" style="background:${color.hex}"></span><span>${color.lumexConstant}</span></button>`
        ).join('');
        if (countEl) countEl.textContent = `${pool.length} / ${materialColorsForPicker.length} colors · showing ${visible.length}`;
    }
}
window.lumexSelectMaterialTab = function (tab) {
    activeMaterialTab = tab;
    renderMaterialPickerGrid(document.getElementById('materialSearch')?.value || '');
};
window.lumexSelectMaterialIconStyle = function (style) {
    activeMaterialIconStyle = style;
    renderMaterialPickerGrid(document.getElementById('materialSearch')?.value || '');
};
window.lumexFilterMaterial = function (query) {
    renderMaterialPickerGrid(query);
};
window.lumexOpenMaterialPicker = function (tab = 'icons') {
    const panel = document.getElementById('materialPickerPanel');
    if (!panel) return;
    panel.classList.toggle('hidden');
    if (!panel.classList.contains('hidden')) {
        activeMaterialTab = tab;
        renderMaterialPickerGrid(document.getElementById('materialSearch')?.value || '');
        document.getElementById('materialSearch')?.focus();
    }
};

window.addEventListener('keydown', (e) => {
    if (e.ctrlKey && e.shiftKey && (e.key === 'S' || e.key === 's')) {
        e.preventDefault();
        window.lumexOpenSymbolPicker();
    }
});

window.addEventListener('DOMContentLoaded', () => {
    initQuantumViews();
});
    })();
