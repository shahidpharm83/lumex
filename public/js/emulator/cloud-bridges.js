window.lumexCloudSyncToEmulator = async function (config) {
    const data = await androidAvdApi('/api/cloud/artifact/sync', 'POST', config || {});
    if (!data.success) throw new Error(data.error || 'Cloud artifact sync failed');
    const summary = data.pipeline?.summary || data.sync?.summary || 'Cloud artifact deployed';
    showEmulatorStatus('Cloud → Emulator', summary, 'success');
    return data;
};

window.lumexCloudBridge = {
    start: async function (config) {
        const data = await androidAvdApi('/api/cloud/ws/start', 'POST', config || {});
        if (!data.success) throw new Error(data.error || 'Could not start WebSocket deploy loop');
        showEmulatorStatus('Cloud bridge', data.message, 'success');
        return data;
    },
    stop: async function () {
        const data = await androidAvdApi('/api/cloud/ws/stop', 'POST', {});
        if (!data.success) throw new Error(data.error || 'Could not stop WebSocket deploy loop');
        showEmulatorStatus('Cloud bridge', data.message, 'success');
        return data;
    },
    status: async function () {
        return androidAvdApi('/api/cloud/ws/status', 'GET');
    }
};

window.lumexProbeVnc = async function (config) {
    const data = await androidAvdApi('/api/cloud/vnc/probe', 'POST', config || {});
    if (!data.success) throw new Error(data.error || 'VNC probe failed');
    showEmulatorStatus('VNC bridge', data.report?.summary || 'VNC endpoint ready', 'success');
    return data;
};

window.lumexSendCloudFrame = async function (config) {
    const data = await androidAvdApi('/api/cloud/frame/send', 'POST', config || {});
    if (!data.success) throw new Error(data.error || 'Frame relay failed');
    return data;
};

window.lumexCloudPushArtifact = async function (config) {
    const data = await androidAvdApi('/api/cloud/artifact/push', 'POST', config || {});
    if (!data.success) throw new Error(data.error || 'Cloud bundle push failed');
    showEmulatorStatus('Cloud → Emulator', data.summary || 'Bundle pushed', 'success');
    return data;
};

window.lumexCloudGenericBridge = {
    start: async function (config) {
        const data = await androidAvdApi('/api/cloud/ws/generic/start', 'POST', config || {});
        if (!data.success) throw new Error(data.error || 'Could not start generic bridge');
        showEmulatorStatus('Cloud bridge', data.message, 'success');
        return data;
    },
    stop: async function () {
        const data = await androidAvdApi('/api/cloud/ws/generic/stop', 'POST', {});
        if (!data.success) throw new Error(data.error || 'Could not stop generic bridge');
        return data;
    },
    status: async function () {
        return androidAvdApi('/api/cloud/ws/generic/status', 'GET');
    }
};

window.lumexFrameListener = {
    start: async function (config) {
        const data = await androidAvdApi('/api/cloud/frame/listen/start', 'POST', config || {});
        if (!data.success) throw new Error(data.error || 'Could not start frame listener');
        showEmulatorStatus('Cloud frames', data.message, 'success');
        return data;
    },
    stop: async function () {
        const data = await androidAvdApi('/api/cloud/frame/listen/stop', 'POST', {});
        if (!data.success) throw new Error(data.error || 'Could not stop frame listener');
        return data;
    },
    status: async function () {
        return androidAvdApi('/api/cloud/frame/listen/status', 'GET');
    },
    latest: async function () {
        return androidAvdApi('/api/cloud/frame/listen/latest', 'GET');
    }
};

window.lumexCiVnc = {
    start: async function (config) {
        const data = await androidAvdApi('/api/ci/vnc/start', 'POST', config || {});
        if (!data.success) throw new Error(data.error || 'Could not start CI VNC bootstrap');
        showEmulatorStatus('CI VNC', data.result?.stdout || data.result?.stderr || 'VNC ready', 'success');
        return data;
    },
    stop: async function (config) {
        const data = await androidAvdApi('/api/ci/vnc/stop', 'POST', config || {});
        if (!data.success) throw new Error(data.error || 'Could not stop CI VNC bootstrap');
        return data;
    },
    status: async function (config) {
        return androidAvdApi('/api/ci/vnc/status', 'POST', config || {});
    }
};

window.lumexCiProvision = {
    init: async function (config) {
        const data = await androidAvdApi('/api/ci/provision/init', 'POST', config || {});
        if (!data.success) throw new Error(data.error || 'Could not initialize CI provision state');
        showEmulatorStatus('CI provision', data.status_line, 'success');
        return data;
    },
    ready: async function (config) {
        const data = await androidAvdApi('/api/ci/provision/ready', 'POST', config || {});
        if (!data.success) throw new Error(data.error || 'Could not mark CI provision ready');
        showEmulatorStatus('CI provision', data.status_line, 'success');
        return data;
    },
    status: async function () {
        return androidAvdApi('/api/ci/provision/status', 'GET');
    }
};

window.lumexUiLibrary = {
    catalog: async function () {
        return androidAvdApi('/api/ui/widgets', 'GET');
    },
    validate: async function (usage) {
        return androidAvdApi('/api/ui/widgets/validate', 'POST', usage || {});
    }
};

