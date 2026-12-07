async function initCloudModal() {
    clearGithubDeviceCode();
    const set = (id, value) => {
        const element = document.getElementById(id);
        if (element) element.value = value || '';
    };
    set('cloudModalOwner', document.getElementById('runCloudOwner')?.value || LUMEX_RUN_TARGET_STATE.cloud.owner || '');
    set('cloudModalRepo', document.getElementById('runCloudRepo')?.value || LUMEX_RUN_TARGET_STATE.cloud.repo || '');
    set('cloudModalWorkflow', document.getElementById('runCloudWorkflow')?.value || LUMEX_RUN_TARGET_STATE.cloud.workflow_id || 'lumex-multi-target-ci.yml');
    set('cloudModalRef', document.getElementById('runCloudRef')?.value || LUMEX_RUN_TARGET_STATE.cloud.git_ref || 'main');
    modalText('cloudProjectName', workspaceRootProjectName() || getCurrentProjectName());
    toggleCloudCreateRepoPanel(false);
    const savedRepo = savedGithubRepoFullName();
    const configuredRepo = [document.getElementById('cloudModalOwner')?.value.trim(), document.getElementById('cloudModalRepo')?.value.trim()].filter(Boolean).join('/');
    modalText('cloudCurrentRepo', configuredRepo || savedRepo || '--');
    const savedRepoName = savedRepo.split('/').pop() || '';
    set('cloudNewRepoName', savedGithubRepoUserSelected() && savedRepoName ? savedRepoName : githubRepoNameForProject());
    try {
        const state = await fetchCloudAuthState();
        renderCloudAuthState(state);
        if (state.error) modalText('cloudDeviceStatus', state.error);
        if (state.authenticated) await cloudCheckRepository(true);
        else if (state.device_client_configured === false) {
            cloudRepoBadge('Sign in first', false);
            modalText('cloudDeviceStatus', 'One-time setup: set GITHUB_OAUTH_CLIENT_ID in the Lumex host environment. Individual users then sign in with only their GitHub email.');
        } else cloudRepoBadge('Sign in first', false);
    } catch (error) {
        renderCloudAuthState({ authenticated: false });
        cloudRepoBadge('Error', false);
        modalText('cloudDeviceStatus', error.message);
    }
}

async function saveCloudRunConfigFromModal(shouldRun, ciOnly = false) {
    const set = (id, value) => {
        const element = document.getElementById(id);
        if (element) element.value = value;
    };
    const owner = document.getElementById('cloudModalOwner')?.value.trim() || '';
    const repo = document.getElementById('cloudModalRepo')?.value.trim() || '';
    const workflow = document.getElementById('cloudModalWorkflow')?.value.trim() || '';
    const ref = document.getElementById('cloudModalRef')?.value.trim() || 'main';
    if (!owner || !repo || !workflow) {
        modalText('cloudModalStatus', 'Sign in and select a repository before using the cloud target.');
        return;
    }
    if (!LUMEX_RUN_TARGET_STATE.githubAuthState?.authenticated) {
        modalText('cloudModalStatus', 'Sign in with GitHub before using the cloud target.');
        return;
    }
    set('runCloudOwner', owner);
    set('runCloudRepo', repo);
    set('runCloudWorkflow', workflow);
    set('runCloudRef', ref);
    set('runCloudToken', '');
    saveRunCloudConfig();
    setRunTargetMode('cloud');
    closeRunTargetModal();
    if (shouldRun && ciOnly) await runCloudCiWorkflow();
    else if (shouldRun) await runCompilation({ mode: 'run', hotReload: true });
}

