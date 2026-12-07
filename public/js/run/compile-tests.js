window.openRunTargetModal = openRunTargetModal;
window.closeRunTargetModal = closeRunTargetModal;

async function refreshRunDevices() {
    const platform = lumexPlatformForTarget(document.getElementById('targetSelect')?.value);
    const virtualSelect = document.getElementById('runVirtualDevice');
    const physicalSelect = document.getElementById('runPhysicalDevice');
    try {
        const status = await androidAvdApi('/api/vdevices/status', 'POST', { platform: 'all' });
        LUMEX_RUN_TARGET_STATE.virtualDevices = (status.devices || []).filter(device => !platform || device.platform === platform);
        if (virtualSelect) {
            const previous = virtualSelect.value;
            virtualSelect.innerHTML = '<option value="">Default platform profile</option>' + LUMEX_RUN_TARGET_STATE.virtualDevices.map(device =>
                `<option value="${escapeAttr(device.name)}">${escapeHtml(device.name)} · ${escapeHtml(device.platform || '')}</option>`
            ).join('');
            if (LUMEX_RUN_TARGET_STATE.virtualDevices.some(device => device.name === previous)) virtualSelect.value = previous;
        }
    } catch (error) {
        LUMEX_RUN_TARGET_STATE.virtualDevices = [];
        if (virtualSelect) virtualSelect.innerHTML = '<option value="">Default platform profile</option>';
        logToConsole(`[Run Target] Virtual device list unavailable: ${error.message}`);
    }
    try {
        const scan = await androidAvdApi('/api/devices/scan', 'POST', {});
        LUMEX_RUN_TARGET_STATE.physicalDevices = scan.devices || [];
        if (physicalSelect) {
            physicalSelect.innerHTML = '<option value="">Auto-select ready device</option>' + LUMEX_RUN_TARGET_STATE.physicalDevices.map(device =>
                `<option value="${escapeAttr(device.serial)}">${escapeHtml(device.serial)} · ${escapeHtml(device.kind || 'unknown')}${device.model ? ` · ${escapeHtml(device.model)}` : ''}</option>`
            ).join('');
        }
    } catch (error) {
        LUMEX_RUN_TARGET_STATE.physicalDevices = [];
        if (physicalSelect) physicalSelect.innerHTML = '<option value="">No devices found</option>';
        logToConsole(`[Run Target] USB/wireless scan unavailable: ${error.message}`);
    }
}

function selectedRunVirtualDevice() {
    const name = document.getElementById('runVirtualDevice')?.value || '';
    return LUMEX_RUN_TARGET_STATE.virtualDevices.find(device => device.name === name) || null;
}

async function activateEmulatorRunTarget(target) {
    const platform = lumexPlatformForTarget(target);
    const device = selectedRunVirtualDevice();
    if (!device) {
        simBoot();
        return { success: true, message: `${target} visual emulator booted.` };
    }
    const status = await androidAvdApi('/api/vdevices/status', 'POST', { platform: 'all' });
    const installed = (status.devices || []).find(item => item.name === device.name);
    if (!installed) throw new Error(`Virtual device "${device.name}" is no longer installed.`);
    LUMEX_SDK_MANAGER_STATE.data = status;
    await vdevPost('/api/vdevices/set-active', { platform: installed.platform || platform, name: device.name, active: true });
    if (installed.platform === 'android') {
        const current = await androidAvdApi('/api/android/status');
        const result = current.running && current.active_avd === device.name
            ? { success: true, avd: device.name, image: installed.image_name || '', booted: !!current.boot_completed }
            : await androidAvdApi('/api/android/boot-device', 'POST', { name: device.name, platform: 'android', wait: false });
        if (!result.success) throw new Error(result.error || `Android AVD "${device.name}" could not boot.`);
        activateAndroidAvdViewport(installed, result.avd || device.name, result.image || installed.image_name || '', !!result.booted);
        return { success: true, message: `Android AVD ${result.avd || device.name} booted.` };
    }
    vdevUseDevice(device.name, installed.platform || platform);
    return { success: true, message: `${installed.platform || platform} virtual device ${device.name} activated.` };
}

async function activateCloudRunTarget(target, operation = 'run') {
    return runCloudCiWorkflow({ target, operation });
}

async function activatePhysicalRunTarget(target) {
    const ip = document.getElementById('runWirelessIp')?.value.trim() || '';
    const port = Number(document.getElementById('runWirelessPort')?.value || 0);
    let endpoint = null;
    let connected = null;
    if (ip) {
        if (!port || port < 1 || port > 65535) throw new Error('Wireless debugging port must be between 1 and 65535.');
        endpoint = { ip, port };
        connected = await androidAvdApi('/api/devices/connect', 'POST', { wireless_endpoint: endpoint });
        if (!connected.success) throw new Error(connected.error || 'Wireless ADB connection failed.');
    }
    const serial = document.getElementById('runPhysicalDevice')?.value || connected?.device?.serial || '';
    const request = { prefer_wireless: Boolean(endpoint), preferred_serial: serial || undefined };
    if (endpoint) request.wireless_endpoint = endpoint;
    const resolved = await androidAvdApi('/api/devices/resolve', 'POST', request);
    if (!resolved.success) throw new Error(resolved.error || 'No ready USB or wireless device was found.');
    LUMEX_RUN_TARGET_STATE.selectedSerial = resolved.device.serial;
    const bundlePath = document.getElementById('runBundlePath')?.value.trim() || '';
    if (bundlePath) {
        const deployRequest = {
            bundle_path: bundlePath,
            preferred_serial: resolved.device.serial,
            prefer_wireless: resolved.device.kind === 'wireless',
            wireless_endpoint: endpoint || undefined
        };
        const packageName = document.getElementById('runPackageName')?.value.trim() || '';
        if (packageName) deployRequest.package_name = packageName;
        const deployed = await androidAvdApi('/api/deploy/lumex/fast', 'POST', deployRequest);
        if (!deployed.success) throw new Error(deployed.error || 'Device deployment failed.');
        showEmulatorStatus('Real device', `${deployed.summary || 'Bundle deployed'} · ${resolved.device.serial}`, 'success');
        return { success: true, message: deployed.summary || `Deployed to ${resolved.device.serial}.` };
    }
    showEmulatorStatus('Real device', `${resolved.device.kind || 'device'} ${resolved.device.serial} selected for ${target}.`, 'success');
    return { success: true, message: `${resolved.device.serial} selected. Provide a bundle path to deploy automatically.` };
}

async function activateRunTarget(target, operation = 'run') {
    const mode = LUMEX_RUN_TARGET_STATE.mode;
    try {
        if (mode === 'cloud') return await activateCloudRunTarget(target, operation);
        if (mode === 'device') return await activatePhysicalRunTarget(target);
        return await activateEmulatorRunTarget(target);
    } catch (error) {
        const message = error instanceof Error ? error.message : String(error);
        logToConsole(`[Run Target] Activation failed: ${message}`);
        showEmulatorStatus('Run target error', message, 'error');
        return { success: false, message };
    }
}

async function bootRunEmulatorDevice() {
    const target = document.getElementById('targetSelect')?.value || targetForEmulatorProfile();
    const result = await activateEmulatorRunTarget(target);
    logToConsole(`[Emulator Boot] ${result.message}`);
}

async function connectRunWirelessDevice() {
    const ip = document.getElementById('runWirelessIp')?.value.trim() || '';
    const port = Number(document.getElementById('runWirelessPort')?.value || 0);
    if (!ip || !port) {
        showEmulatorStatus('Wireless debugging', 'Enter the device IP and port shown in Wireless debugging.', 'error');
        return;
    }
    try {
        const result = await androidAvdApi('/api/devices/connect', 'POST', { wireless_endpoint: { ip, port } });
        if (!result.success) throw new Error(result.error || 'Wireless ADB connection failed.');
        await refreshRunDevices();
        const select = document.getElementById('runPhysicalDevice');
        if (select && [...select.options].some(option => option.value === result.device.serial)) select.value = result.device.serial;
        showEmulatorStatus('Wireless debugging', `${result.device.serial} connected.`, 'success');
    } catch (error) {
        showEmulatorStatus('Wireless debugging', error.message, 'error');
    }
}

window.lumexRunOnTarget = async function (target, mode) {
    setRunTargetMode(mode || 'emulator');
    return runCompilation({ mode: 'run', hotReload: true });
};

async function runCompilation(options = {}) {
    const code = document.getElementById('codeEditor').value;
    const targetSelect = document.getElementById('targetSelect');
    const target = targetSelect.value || targetForEmulatorProfile();
    const mode = options.mode === 'build' ? 'build' : 'run';
    const hotReload = typeof options.hotReload === 'boolean' ? options.hotReload : mode === 'run';
    if (!targetSelect.value) {
        targetSelect.value = target;
        logToConsole(`[Target] Restored empty build target from emulator profile: ${target}.`);
    }
    syncEmulatorToTarget(target, false, true);
    logToConsole(`[${mode === 'run' ? 'Run' : 'Build'}] Preparing ${target} app package for emulator installation.`);
    logToConsole(`[Rust SDK AOT] Compiling source for target '${target}'...`);

    try {
        const res = await fetch('/api/compile', {
            method: 'POST',
            headers: { 'Content-Type': 'application/json' },
            body: JSON.stringify({ code, target })
        });
        const data = await res.json();
        if (data.native_ui_theme) applyEmulatorNativeTheme(data.native_ui_theme);
        if (data.success === false) {
            logToConsole('[Build Failed] Source was not executed.');
            (data.diagnostics || []).forEach(d => logToConsole(`[Diagnostic] ${d}`));
            showEmulatorStatus(`${mode === 'run' ? 'Run' : 'Build'} failed`, `Target ${target} · ${(data.diagnostics || [])[0] || 'See terminal'}`, 'error');
            return;
        }
        if (typeof data.native_codegen_status !== 'string' || !Array.isArray(data.native_diagnostics)) {
            throw new Error('Compiler backend response is outdated. Restart the Rust API and IDE server.');
        }

        const artifactStatus = data.output_binary_size_bytes > 0
            ? `Object size: ${data.output_binary_size_bytes} bytes`
            : 'No native object emitted';
        logToConsole(`[Core validation passed] AST nodes: ${data.ast_nodes} | ${artifactStatus}`);
        (data.diagnostics || []).forEach(d => logToConsole(`[Diagnostic] ${d}`));
        data.native_diagnostics.forEach(d => logToConsole(`[Native codegen] ${d}`));
        if (data.native_target_triple) logToConsole(`[Native target] ${data.native_target_triple}`);
        if (data.execution_output) logToConsole(`[Program Output]\n${data.execution_output}`);
        if (data.generated_ir) logToConsole(`[Compiler Output]\n${data.generated_ir}`);
        const hasNativeArtifact = data.native_codegen_status === 'emitted'
            && typeof data.native_artifact_base64 === 'string'
            && data.native_artifact_base64.length > 0;
        if (hasNativeArtifact) logToConsole(`[Native Artifact] ${data.native_target_triple || target} · ${artifactStatus}`);
        const activation = mode === 'run' || LUMEX_RUN_TARGET_STATE.mode === 'cloud'
            ? await activateRunTarget(target, mode)
            : null;
        if (activation && !activation.success) logToConsole(`[Run Target] Continuing with local preview after activation failure.`);
        const packageInfo = packageLumexApp(target, data);
        installLumexAppInEmulator(packageInfo, hotReload);
    } catch (e) {
        logToConsole(`[Build Error] ${e.message}`);
        showEmulatorStatus('Build error', `${target} · ${e.message}`, 'error');
    }
}

async function runTests() {
    const code = document.getElementById('codeEditor').value;
    logToConsole('[Lumex Test Runner] Executing declared lx_test functions...');
    try {
        const res = await fetch('/api/test', {
            method: 'POST',
            headers: { 'Content-Type': 'application/json' },
            body: JSON.stringify({ code })
        });
        const data = await res.json();
        if (data.error) {
            logToConsole(`[Test Error] ${data.error}`);
            syncEmulatorToTarget(document.getElementById('targetSelect').value, false);
            showEmulatorStatus('Test error', data.error, 'error');
            return;
        }
        data.tests.forEach(item => logToConsole(`[${item.passed ? 'PASS' : 'FAIL'}] ${item.name}: ${item.message}`));
        logToConsole(`[Test Summary] passed=${data.passed} count=${data.tests.length}`);
        syncEmulatorToTarget(document.getElementById('targetSelect').value, false);
        showEmulatorStatus('Tests finished', `passed=${data.passed} count=${data.tests.length}`, data.passed === data.tests.length ? 'success' : 'error');
    } catch (e) {
        logToConsole(`[Test Error] ${e.message}`);
        syncEmulatorToTarget(document.getElementById('targetSelect').value, false);
        showEmulatorStatus('Test error', e.message, 'error');
    }
}

async function runApiTest() {
    const url = await idePrompt('API Test', 'Local HTTP endpoint to test', `${window.location.origin}/api/health`, 'http://localhost/api/health');
    if (!url) return;
    try {
        const res = await fetch('/api/api-test', {
            method: 'POST',
            headers: { 'Content-Type': 'application/json' },
            body: JSON.stringify({ url })
        });
        const data = await res.json();
        if (data.ok) {
            logToConsole(`[API Tester] ${url}\n${data.response}`);
        } else {
            logToConsole(`[API Tester Error] ${data.error}`);
        }
    } catch (e) {
        logToConsole(`[API Tester Error] ${e.message}`);
    }
}

async function runSecurityCheck() {
    const value = await idePrompt('Security Check', 'Text to hash and validate', 'https://example.com/api', 'Enter text');
    if (!value) return;
    try {
        const hashResult = await fetch('/api/crypto', {
            method: 'POST',
            headers: { 'Content-Type': 'application/json' },
            body: JSON.stringify({ operation: 'hash', value })
        }).then(response => response.json());
        const guardResult = await fetch('/api/crypto', {
            method: 'POST',
            headers: { 'Content-Type': 'application/json' },
            body: JSON.stringify({ operation: 'guards', value, extra: value })
        }).then(response => response.json());
        logToConsole(`[Security] sha256=${hashResult.value}`);
        logToConsole(`[Security] ${guardResult.value}`);
    } catch (e) {
        logToConsole(`[Security Error] ${e.message}`);
    }
}

async function showBackendRoutes() {
    try {
        const data = await fetch('/api/backend').then(response => response.json());
        data.routes.forEach(route => logToConsole(`[Backend] ${route.method} ${route.pattern} -> ${route.handler}`));
    } catch (e) {
        logToConsole(`[Backend Error] ${e.message}`);
    }
}

async function showAiProviders() {
    try {
        const data = await fetch('/api/ai/providers').then(response => response.json());
        const providers = Array.isArray(data.providers) ? data.providers : [];
        providers.forEach(provider => logToConsole(`[AI] ${provider.id === data.provider ? '*' : ' '} ${provider.label || provider.id} ${provider.kind} ${provider.configured ? 'configured' : 'needs key'} ${provider.model || ''}`));
        if (!providers.length) logToConsole('[AI] No providers reported by the Rust agent.');
    } catch (e) {
        logToConsole(`[AI Error] ${e.message}`);
    }
}

async function showAiLab() {
    try {
        const capabilities = await fetch('/api/ai-ml/capabilities').then(response => response.json());
        logToConsole(`[AI/ML] gpu=${capabilities.gpu_available} dims=${capabilities.embedding_dimensions} ops=${capabilities.operations.length}`);
        const query = await idePrompt('AI Lab', 'RAG query', 'secure hash password', 'Enter a query');
        if (!query) return;
        const result = await fetch('/api/ai-ml/rag', {
            method: 'POST',
            headers: { 'Content-Type': 'application/json' },
            body: JSON.stringify({
                query,
                documents: 'routing http api|sha256 hmac crypto password|tensor softmax vector embedding',
                top_k: 2
            })
        }).then(response => response.json());
        result.context.forEach((chunk, index) => logToConsole(`[RAG ${index + 1}] ${chunk}`));
    } catch (e) {
        logToConsole(`[AI/ML Error] ${e.message}`);
    }
}

async function showDataLab() {
    try {
        const capabilities = await fetch('/api/db/capabilities').then(response => response.json());
        logToConsole(`[DB] persistent=${capabilities.persistent} tx=${capabilities.transactions} ops=${capabilities.operations.length}`);
        const path = await idePrompt('Data Lab', 'Database path', 'lumex_ide_demo.lumexdb', 'database.lumexdb');
        if (!path) return;
        const inserted = await fetch('/api/db/insert', {
            method: 'POST',
            headers: { 'Content-Type': 'application/json' },
            body: JSON.stringify({ path, table: 'users', fields: 'name=amina;role=admin' })
        }).then(response => response.json());
        logToConsole(`[DB] inserted id=${inserted.id}`);
        const query = await fetch('/api/db/query', {
            method: 'POST',
            headers: { 'Content-Type': 'application/json' },
            body: JSON.stringify({ path, table: 'users', condition: 'role=admin', order_by: 'name', direction: 'asc' })
        }).then(response => response.json());
        logToConsole(`[DB] query count=${query.count} records=${JSON.stringify(query.records)}`);
        const tx = await fetch('/api/db/tx', {
            method: 'POST',
            headers: { 'Content-Type': 'application/json' },
            body: JSON.stringify({ path, table: 'logs', fields: 'message=hello' })
        }).then(response => response.json());
        logToConsole(`[DB] tx committed=${tx.committed} id=${tx.id}`);
    } catch (e) {
        logToConsole(`[DB Error] ${e.message}`);
    }
}

