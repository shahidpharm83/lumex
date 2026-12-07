let currentLang = 'en';
const codeSnippets = {
    main: `module app.demo

store AppStore {
  var title: String = "Lumex Enterprise App"
  var counter: Int = 0

  fn increment() -> Void {
    counter = counter + 1
  }
}

screen DashboardScreen(fps_cap: Int) {
  Scaffold(fps_cap: fps_cap) {
    Container(pad: 16.0) {
      Column(gap: 12.0) {
        Row(gap: 10.0) {
          Text(AppStore.title, size: 20.0)
          Badge("240Hz VSync")
        }
        Divider(thickness: 1.0)
        Card(pad: 14.0) {
          Column(gap: 10.0) {
            Text("Count: " + str(AppStore.counter), size: 16.0)
            Button("Increment Counter", on_tap: () => {
              AppStore.increment()
            })
          }
        }
      }
    }
  }
}`,
    fullui: `// tutorials/05_all_ui_components_catalog.lumex
module app.catalog

screen AllUiComponentsScreen(fps_cap: Int) {
  Scaffold(fps_cap: fps_cap) {
    Container(pad: 16.0) {
      Column(gap: 12.0) {
        Row(gap: 10.0) {
          Text("Lumex Full UI Catalog", size: 22.0)
          Badge("240Hz")
          CircularProgressIndicator(size: 20.0)
        }
        Divider(thickness: 1.0)
        Card(pad: 12.0) {
          Column(gap: 10.0) {
            TextField(value: "Search record...", hint: "Filter...")
            Switch(checked: true)
            Slider(value: 1.0, min: 0.5, max: 2.0)
          }
        }
        ListView(items: ["REC-101 | Ready", "REC-102 | Verified"], recycle: true)
      }
    }
  }
}`,
    backend: `// tutorials/02_fullstack_backend_functions.lumex
module app.backend

class OrderRecord {
  id: Int
  customer_code: String
  amount_cents: Int
  status: String
}

fn create_order_tx(db: Int, cust_code: String, amount_cents: Int) -> Bool {
  if !is_alnum(cust_code) || amount_cents <= 0 {
    return false
  }
  db_tx(db, (tx) => {
    const rec = OrderRecord { id: 0, customer_code: cust_code, amount_cents: amount_cents, status: "CREATED" }
    orm_insert(tx, rec)
    tx_commit(tx)
  })
  return true
}`,
    ai: `// tutorials/03_ai_ml_rag_functions.lumex
module app.ai

fn retrieve_rag_context(
  chunks: List<String>,
  chunk_vecs: List<List<Float>>,
  query_vec: List<Float>,
  top_k: Int
) -> List<String> {
  const v_idx = vec_index_add(0, "rag_store", chunk_vecs)
  const hits = vec_index_search(v_idx, query_vec, top_k)
  var context_list: List<String> = []
  var i: Int = 0
  while i < list_len(hits) {
    const hit_id: Int = list_get(hits, i)
    if hit_id < list_len(chunks) {
      list_push(context_list, list_get(chunks, hit_id))
    }
    i = i + 1
  }
  return context_list
}`,
    crypto: `// tutorials/04_multiplatform_and_security_functions.lumex
module app.security

fn encrypt_and_sign_record(
  secret_key: String,
  signing_key: String,
  rel_file: String,
  plain_text: String
) -> String {
  if !path_is_safe(rel_file) {
    audit_emit("BLOCKED_UNSAFE_PATH", rel_file)
    return ""
  }
  const cipher_bytes = aes_encrypt(secret_key, plain_text)
  const cipher_hex: String = bytes_to_hex(cipher_bytes)
  const mac_hex: String = hmac_sha256(signing_key, cipher_hex)
  return cipher_hex + "." + mac_hex
}`
};
window.addEventListener('DOMContentLoaded', () => {
    loadSnippet('main');
    fetchDevices();
});

function loadSnippet(key) {
    document.getElementById('codeEditor').value = codeSnippets[key] || '';
    window.lumexResetEditorHistory?.();
    document.getElementById('activeFileName').innerText = `src/${key}.lumex`;
    document.querySelectorAll('[data-default-file]').forEach(row => {
        const active = row.dataset.defaultFile === key;
        row.classList.toggle('active', active);
        row.setAttribute('aria-current', active ? 'page' : 'false');
    });
    logToConsole(`[IDE] Opened src/${key}.lumex successfully.`);
}

function setDefaultSrcExpanded(expanded) {
    const files = document.getElementById('defaultSrcFiles');
    const folder = document.querySelector('#paneFiles .tree-folder-row');
    const chevron = document.getElementById('defaultSrcChevron');
    const icon = document.getElementById('defaultSrcFolderIcon');
    if (!files || !folder) return;
    folder.setAttribute('aria-expanded', String(expanded));
    files.classList.toggle('hidden', !expanded);
    if (chevron) chevron.className = `fa-solid fa-chevron-${expanded ? 'down' : 'right'} tree-chevron text-[8px] text-slate-500`;
    if (icon) icon.className = `fa-solid fa-folder${expanded ? '-open' : ''} text-indigo-400`;
}

function toggleDefaultSrcFolder() {
    const folder = document.querySelector('#paneFiles .tree-folder-row');
    setDefaultSrcExpanded(folder ? folder.getAttribute('aria-expanded') !== 'true' : true);
}

function setAllTreeNodesExpanded(expanded) {
    if (currentProject && typeof ensureProjectNodes === 'function') {
        const folders = ensureProjectNodes(currentProject).filter(node => node.type === 'folder');
        currentProject.expandedFolders = expanded ? folders.map(node => node.path) : [];
        renderProjectFiles(currentProject);
        persistWorkspace();
        logToConsole(`[Explorer] ${expanded ? 'Expanded' : 'Collapsed'} all folders in ${currentProject.name}.`);
        return;
    }
    setDefaultSrcExpanded(expanded);
    logToConsole(`[Explorer] ${expanded ? 'Expanded' : 'Collapsed'} all folders.`);
}

function switchSidebarTab(tab) {
    const key = String(tab || 'files').toLowerCase();
    const name = key.charAt(0).toUpperCase() + key.slice(1);
    ['Files', 'Search', 'Tutorials'].forEach(t => {
        const active = t === name;
        const button = document.getElementById(`tab${t}Btn`);
        button?.classList.toggle('active', active);
        button?.setAttribute('aria-selected', String(active));
        document.getElementById(`pane${t}`)?.classList.add('hidden');
    });
    document.getElementById(`pane${name}`)?.classList.remove('hidden');
    const title = document.getElementById('sidebarTitle');
    const labels = { Files: 'Explorer', Search: 'Search / Replace', Tutorials: 'Tutorials' };
    if (title) title.textContent = labels[name] || name;
}

function openSdkReference() {
    const dock = document.getElementById('dockLeft');
    if (dock && dock.classList.contains('collapsed') && typeof toggleDock === 'function') toggleDock('dockLeft');
    switchSidebarTab('tutorials');
    const lesson = fullTutorials.find(t => t.id === '13_functions_mastery') || fullTutorials.find(t => t.id === '01_core_functions');
    if (lesson && typeof loadTutorial === 'function') {
        loadTutorial(lesson.id);
        switchWorkbenchTab('functions');
    }
}

function setRightToolActive(key) {
    ['Agent', 'Emulator'].forEach(t => {
        const button = document.getElementById(`right${t}Btn`);
        const active = t === key;
        button?.classList.toggle('active', active);
        button?.setAttribute('aria-selected', String(active));
    });
}

function openRightTool(tab) {
    switchRightTab(tab);
}

function switchRightTab(tab) {
    const lower = String(tab || 'agent').toLowerCase();
    const key = lower === 'emulator' ? 'Emulator' : 'Agent';
    const dock = document.getElementById('dockRight');
    if (dock && dock.classList.contains('collapsed') && typeof toggleDock === 'function') toggleDock('dockRight');

    const agentPanel = document.getElementById('panelAgent');
    const rightBody = dock?.querySelector('.dock-body');
    const rail = document.getElementById('rightActivityBar');
    if (agentPanel && agentPanel.classList.contains('floating-agent') && typeof dockAgent === 'function') dockAgent('dockRight');
    if (agentPanel && rightBody && rail) rightBody.insertBefore(agentPanel, rail);
    else if (agentPanel && rightBody && agentPanel.parentElement !== rightBody) rightBody.appendChild(agentPanel);
    agentPanel?.classList.remove('hidden');

    ['Agent', 'Emulator'].forEach(t => document.getElementById(`pane${t}`)?.classList.add('hidden'));
    document.getElementById(`pane${key}`)?.classList.remove('hidden');

    if (key === 'Emulator' && typeof dockEmulator === 'function') {
        const pane = document.getElementById('paneEmulator');
        if (pane && !pane.classList.contains('floating-emulator')) dockEmulator();
    }

    setRightToolActive(key);
    const title = document.getElementById('rightPanelTitle');
    if (title) title.textContent = key === 'Emulator' ? '240Hz Emulator' : 'AI Coding Agent';
}

