/// lumex_serve.rs — Built-in serve + watch + hot-reload engine.
///
/// Powers `lumex run web` (and `lumex run <platform>`) with zero Node.js
/// or external tooling dependency.
///
/// Web pipeline:
///   1. `generate_web_js(project_root, dist_dir)` — compile all .lumex → app.js, runtime, index.html
///   2. Start Axum HTTP server on port (default 8080) serving dist_dir
///   3. Inject a WebSocket hot-reload snippet into the served index.html
///   4. Poll project_root/**/*.lumex every second for changes
///   5. On change: recompile → broadcast `reload` over WebSocket → browser refreshes
///
/// Other platform hot-reload (non-web):
///   android  → recompile + `adb install -r <apk>` push
///   ios      → recompile + `xcrun simctl install` push
///   windows  → recompile + run native .exe
///   linux/macos → recompile + run binary
///   harmonyos/embedded → recompile + print instructions

use axum::{
    extract::ws::{Message, WebSocket, WebSocketUpgrade},
    extract::Extension,
    response::{Html, IntoResponse, Response},
    routing::get,
    Router,
};
use serde_json::json;
use std::{
    collections::HashMap,
    net::SocketAddr,
    path::{Path, PathBuf},
    sync::Arc,
    time::Duration,
};
use tokio::sync::broadcast;
use tower_http::services::ServeDir;

// ── Shared hot-reload state ───────────────────────────────────────────────────

#[derive(Clone)]
pub struct ServeState {
    pub reload_tx: broadcast::Sender<String>,
    pub token: Arc<std::sync::Mutex<u64>>,
}

impl ServeState {
    fn new() -> Self {
        let (tx, _) = broadcast::channel(16);
        let ts = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_millis() as u64)
            .unwrap_or(1);
        Self { reload_tx: tx, token: Arc::new(std::sync::Mutex::new(ts)) }
    }

    fn bump(&self) {
        let ts = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_millis() as u64)
            .unwrap_or(0);
        *self.token.lock().unwrap() = ts;
        let _ = self.reload_tx.send(json!({ "type": "reload", "token": ts }).to_string());
    }

    fn current_token(&self) -> u64 {
        *self.token.lock().unwrap()
    }
}

// ── File snapshot ─────────────────────────────────────────────────────────────

fn snapshot(project_root: &Path) -> HashMap<PathBuf, u64> {
    use std::hash::{Hash, Hasher};
    let mut map = HashMap::new();
    fn walk(dir: &Path, out: &mut HashMap<PathBuf, u64>) {
        let Ok(rd) = std::fs::read_dir(dir) else { return };
        for entry in rd.flatten() {
            let p = entry.path();
            let n = entry.file_name();
            let ns = n.to_string_lossy();
            if ns.starts_with('.') || ns == "target" || ns == "dist" || ns == "node_modules" { continue; }
            if p.is_dir() { walk(&p, out); }
            else if p.extension().and_then(|e| e.to_str()) == Some("lumex") {
                if let Ok(bytes) = std::fs::read(&p) {
                    let mut h = std::collections::hash_map::DefaultHasher::new();
                    bytes.hash(&mut h);
                    out.insert(p, h.finish());
                }
            }
        }
    }
    walk(project_root, &mut map);
    map
}

// ── WebSocket hot-reload handler ──────────────────────────────────────────────

async fn ws_handler(
    ws: WebSocketUpgrade,
    Extension(state): Extension<Arc<ServeState>>,
) -> Response {
    ws.on_upgrade(move |socket| handle_socket(socket, state))
}

async fn handle_socket(mut socket: WebSocket, state: Arc<ServeState>) {
    let mut rx = state.reload_tx.subscribe();
    let hello = json!({ "type": "connected", "token": state.current_token() }).to_string();
    if socket.send(Message::Text(hello)).await.is_err() { return; }
    loop {
        match rx.recv().await {
            Ok(msg) => { if socket.send(Message::Text(msg)).await.is_err() { break; } }
            Err(broadcast::error::RecvError::Lagged(_)) => continue,
            Err(_) => break,
        }
    }
}

// ── Polling fallback ──────────────────────────────────────────────────────────

async fn token_handler(Extension(state): Extension<Arc<ServeState>>) -> impl IntoResponse {
    axum::Json(json!({ "token": state.current_token() }))
}

// ── index.html with injected hot-reload client ────────────────────────────────

fn inject_hot_reload(html: &str, port: u16) -> String {
    let snippet = format!(
        r#"<script>
(function(){{
  var tok=null;
  function connect(){{
    var ws=new WebSocket('ws://'+location.hostname+':{}'+'/lx-ws');
    ws.onmessage=function(e){{
      try{{var d=JSON.parse(e.data);
        if(d.type==='reload'&&tok!==null&&d.token!==tok){{location.reload();return;}}
        if(tok===null)tok=d.token;
      }}catch(_){{}}
    }};
    ws.onclose=function(){{setTimeout(connect,1500);}};
  }}
  connect();
  setInterval(function(){{
    fetch('/lx-reload-token',{{cache:'no-store'}}).then(function(r){{return r.json();}})
    .then(function(d){{if(tok===null){{tok=d.token;return;}}if(d.token!==tok)location.reload();}})
    .catch(function(){{}});
  }},2000);
}})();
</script>
</body>"#,
        port
    );
    if html.contains("</body>") { html.replacen("</body>", &snippet, 1) }
    else { format!("{html}{snippet}") }
}

async fn index_handler(
    Extension(dist_dir): Extension<PathBuf>,
    Extension(port): Extension<u16>,
) -> impl IntoResponse {
    let path = dist_dir.join("index.html");
    let raw = std::fs::read_to_string(&path)
        .unwrap_or_else(|_| "<html><body><p>Compiling…</p></body></html>".to_string());
    Html(inject_hot_reload(&raw, port))
}

// ── Platform-specific post-compile actions ────────────────────────────────────

pub fn platform_post_compile(target: &str, dist_dir: &Path, stem: &str) {
    match target.to_lowercase().as_str() {
        "android" => launch_android(dist_dir, stem),
        "ios"     => launch_ios(dist_dir, stem),
        "windows" => launch_windows(dist_dir, stem),
        "linux"   => launch_linux(dist_dir, stem),
        "macos"   => launch_macos(dist_dir, stem),
        "harmonyos" => println!("[harmonyos] Use DevEco Studio or: hdc file send <file> <device-path>"),
        "embedded" | "embedded/iot" => println!("[embedded] Flash: pio run -t upload"),
        _ => {}
    }
}

fn launch_android(dist_dir: &Path, _stem: &str) {
    // 1. Check adb devices
    let adb_check = std::process::Command::new("adb").arg("devices").output();
    let has_device = adb_check.map(|o| {
        let s = String::from_utf8_lossy(&o.stdout);
        s.lines().skip(1).any(|l| l.contains("device") && !l.contains("offline"))
    }).unwrap_or(false);

    // 2. If Flutter project exists, run it
    let pubspec = dist_dir.join("pubspec.yaml");
    if pubspec.exists() {
        println!("[android] Running Flutter project at {}", dist_dir.display());
        let _ = std::process::Command::new("flutter")
            .args(["run", "--release"])
            .current_dir(dist_dir)
            .spawn();
        return;
    }

    // 3. If APK exists, push it
    let apk = dist_dir.parent().map(|p| p.join("release").join("app-release.apk"))
        .unwrap_or_else(|| dist_dir.join("app.apk"));
    if apk.exists() && has_device {
        let _ = std::process::Command::new("adb")
            .args(["install", "-r", &apk.to_string_lossy()]).status();
        println!("[android] APK installed via adb");
        return;
    }

    // 4. Fallback: open in Chrome on the connected device using the web build
    if has_device {
        println!("[android] No APK — opening web preview on device via Chrome…");
        let _ = std::process::Command::new("adb")
            .args(["shell", "am", "start", "-a", "android.intent.action.VIEW",
                   "-d", "http://10.0.2.2:8080",
                   "com.android.chrome"])
            .status();
        println!("[android] Tip: run `lumex run --web` first so Chrome can connect to http://10.0.2.2:8080");
    } else {
        println!("[android] No device/emulator found.");
        println!("[android] Project generated at: {}", dist_dir.display());
        println!("[android] To run:  cd {} && flutter run", dist_dir.display());
        println!("[android] Or start Android emulator: lumex-sdk run web + Android Studio AVD");
    }
}

fn launch_ios(dist_dir: &Path, stem: &str) {
    let app = dist_dir.join(format!("{stem}.app"));
    if app.exists() {
        let _ = std::process::Command::new("xcrun")
            .args(["simctl", "install", "booted", &app.to_string_lossy()]).status();
        let _ = std::process::Command::new("xcrun")
            .args(["simctl", "launch", "booted", &format!("com.lumex.{stem}")]).status();
        println!("[ios] Pushed to iOS Simulator");
    } else {
        println!("[ios] Project at: {}", dist_dir.display());
        println!("[ios] Run: cd {} && flutter run --release", dist_dir.display());
    }
}

fn launch_windows(dist_dir: &Path, stem: &str) {
    // Try the native .exe first
    let exe = dist_dir.join(format!("{stem}.exe"));
    if exe.exists() {
        println!("[windows] Launching {}", exe.display());
        let _ = std::process::Command::new(&exe).spawn();
        return;
    }

    // Open the generated run_preview.ps1 (Edge app mode preview)
    let ps1 = dist_dir.join("run_preview.ps1");
    if ps1.exists() {
        println!("[windows] Launching Edge app-mode preview (Fluent tokens)…");
        let _ = std::process::Command::new("powershell")
            .args(["-NoProfile", "-ExecutionPolicy", "Bypass", "-File",
                   &ps1.to_string_lossy()])
            .spawn();
        return;
    }

    // Last resort: open project folder
    println!("[windows] Project at: {}", dist_dir.display());
    println!("[windows] Open MainWindow.xaml in Visual Studio 2022 for WinUI3 build.");
    let _ = std::process::Command::new("explorer").arg(dist_dir).spawn();
}

fn launch_linux(dist_dir: &Path, stem: &str) {
    let bin = dist_dir.join(stem);
    if bin.exists() {
        println!("[linux] Launching {}", bin.display());
        let _ = std::process::Command::new(&bin).spawn();
    } else {
        println!("[linux] Project at: {}", dist_dir.display());
    }
}

fn launch_macos(dist_dir: &Path, stem: &str) {
    let app = dist_dir.join(format!("{stem}.app"));
    if app.exists() {
        println!("[macos] Opening {}", app.display());
        let _ = std::process::Command::new("open").arg(&app).spawn();
    } else {
        println!("[macos] Project at: {}", dist_dir.display());
        println!("[macos] Run: cd {} && flutter run --release", dist_dir.display());
    }
}

// ── Web dev server ────────────────────────────────────────────────────────────

/// Built-in Axum dev server for `lumex run web`. Blocks until Ctrl+C.
pub fn run_web(project_root: &Path, port: u16) {
    let dist_dir = project_root.join("dist").join("web").join("debug");
    println!("[lumex serve] Compiling web target…");
    crate::lumex_web_renderer::generate_web_js(project_root, &dist_dir);
    println!("[lumex serve] http://localhost:{port}/  — hot reload active");
    println!("[lumex serve] Press Ctrl+C to stop.\n");

    let rt = tokio::runtime::Runtime::new().expect("tokio runtime");
    rt.block_on(async move {
        let state = Arc::new(ServeState::new());

        let static_svc = ServeDir::new(&dist_dir);

        let app = Router::new()
            .route("/",           get(index_handler))
            .route("/index.html", get(index_handler))
            .route("/lx-ws",          get(ws_handler))
            .route("/lx-reload-token", get(token_handler))
            .fallback_service(static_svc)
            .layer(Extension(state.clone()))
            .layer(Extension(dist_dir.clone()))
            .layer(Extension(port));

        let addr = SocketAddr::from(([0, 0, 0, 0], port));
        let listener = tokio::net::TcpListener::bind(addr).await
            .unwrap_or_else(|e| {
                eprintln!("[lumex serve] Cannot bind port {port}: {e}");
                std::process::exit(1);
            });

        // File-change watcher (1-second polling)
        let watch_root = project_root.to_path_buf();
        let watch_dist = dist_dir.clone();
        let watch_state = state.clone();
        tokio::spawn(async move {
            let mut prev = snapshot(&watch_root);
            loop {
                tokio::time::sleep(Duration::from_secs(1)).await;
                let curr = snapshot(&watch_root);
                if curr != prev {
                    prev = curr;
                    println!("[lumex serve] Change detected — recompiling…");
                    let root2 = watch_root.clone();
                    let dist2 = watch_dist.clone();
                    let st2 = watch_state.clone();
                    tokio::task::spawn_blocking(move || {
                        crate::lumex_web_renderer::generate_web_js(&root2, &dist2);
                        st2.bump();
                        println!("[lumex serve] Hot reload pushed.");
                    });
                }
            }
        });

        axum::serve(listener, app).await.expect("serve");
    });
}

// ── Generic platform hot-reload ───────────────────────────────────────────────

/// Hot-reload loop for non-web platforms (compile on save + platform deploy).
/// Blocks until Ctrl+C. If only "web" is in targets, delegates to run_web instead.
pub fn run_platform(project_root: &Path, targets: &[String], entry_file: &Path) {
    // If only web target, hand off to the Axum server
    if targets.len() == 1 && targets[0].to_lowercase() == "web" {
        let port: u16 = std::env::var("LUMEX_PORT").ok()
            .and_then(|v| v.parse().ok()).unwrap_or(8080);
        run_web(project_root, port);
        return;
    }

    let stem = entry_file.file_stem().and_then(|s| s.to_str()).unwrap_or("main");

    // Initial compile for each target (web in a mix gets compiled but no server started here)
    for t in targets {
        println!("=== [lumex run] platform: {t} ===");
        compile_and_emit(project_root, entry_file, t, stem);
    }
    println!("\nHot reload active — edit a .lumex file to rebuild. Ctrl+C to stop.\n");

    let mut prev = snapshot(project_root);
    loop {
        std::thread::sleep(Duration::from_millis(500));
        let curr = snapshot(project_root);
        if curr != prev {
            prev = curr;
            println!("\n=== [lumex hot reload] ===");
            for t in targets {
                compile_and_emit(project_root, entry_file, t, stem);
            }
        }
    }
}

fn collect_modules(root: &Path) -> HashMap<String, String> {
    let mut modules = HashMap::new();
    fn walk(base: &Path, dir: &Path, out: &mut HashMap<String, String>) {
        let Ok(rd) = std::fs::read_dir(dir) else { return };
        for entry in rd.flatten() {
            let p = entry.path();
            let n = entry.file_name();
            let ns = n.to_string_lossy();
            if ns.starts_with('.') || ns == "target" || ns == "dist" { continue; }
            if p.is_dir() { walk(base, &p, out); }
            else if p.extension().and_then(|e| e.to_str()) == Some("lumex") {
                if let Ok(rel) = p.strip_prefix(base) {
                    let key = rel.to_string_lossy().replace('\\', "/");
                    if let Ok(src) = std::fs::read_to_string(&p) { out.insert(key, src); }
                }
            }
        }
    }
    if let Some(root_dir) = root.parent().filter(|p| !p.as_os_str().is_empty()) {
        walk(root_dir, root_dir, &mut modules);
    }
    modules
}

fn compile_and_emit(project_root: &Path, entry_file: &Path, target: &str, stem: &str) {
    let target_lc = target.to_lowercase();

    match target_lc.as_str() {
        "web" | "pwa" => {
            let dist = project_root.join("dist").join("web").join("debug");
            crate::lumex_web_renderer::generate_web_js(project_root, &dist);
            println!("[web] Compiled → {}", dist.display());
            return;
        }
        // Native platforms → build/<platform>/debug/
        "android" => {
            let out = project_root.join("build").join("android").join("debug");
            println!("[android] Generating Flutter/Dart project → {}", out.display());
            crate::lumex_web_renderer::generate_android_project(project_root, &out);
            platform_post_compile("android", &out, stem);
            return;
        }
        "windows" => {
            let out = project_root.join("build").join("windows").join("debug");
            println!("[windows] Generating WinUI3 project → {}", out.display());
            crate::lumex_web_renderer::generate_windows_project(project_root, &out);
            platform_post_compile("windows", &out, stem);
            return;
        }
        "ios" | "macos" | "linux" => {
            let out = project_root.join("build").join(&target_lc).join("debug");
            println!("[{target_lc}] Generating Flutter/Dart project → {}", out.display());
            crate::lumex_web_renderer::generate_android_project(project_root, &out);
            platform_post_compile(&target_lc, &out, stem);
            return;
        }
        _ => {}
    }

    // Fallback: compile via compiler and emit native stubs → build/<platform>/debug/
    let source = match std::fs::read_to_string(entry_file) {
        Ok(s) => s,
        Err(e) => { eprintln!("[{target}] Cannot read entry: {e}"); return; }
    };
    let modules = collect_modules(entry_file);
    let result = crate::compiler::compile_project(&source, &modules, target);
    for d in &result.diagnostics { eprintln!("[{target}] {d}"); }
    if !result.success { return; }

    let out_dir = project_root.join("build")
        .join(target_lc.replace(['/', ' '], "-"))
        .join("debug");
    let _ = std::fs::create_dir_all(&out_dir);

    emit_platform_source(&out_dir, target, stem, &result.execution_output, project_root);
    platform_post_compile(target, &out_dir, stem);
    println!("[{target}] Build OK — ast_nodes={}", result.ast_nodes);
}

fn emit_platform_source(out_dir: &Path, target: &str, stem: &str, output: &str, project_root: &Path) {
    if target.to_lowercase() == "web" {
        crate::lumex_web_renderer::generate_web_js(project_root, out_dir);
        return;
    }
    let (name, content) = match target.to_lowercase().as_str() {
        "android" => (format!("{stem}_android.lx.c"),
            format!("// Lumex Native AOT — Android\nvoid lumex_main(void) {{ lumex_text_render(\"{output}\"); }}\n")),
        "ios" => (format!("{stem}_ios.lx.c"),
            format!("// Lumex Native AOT — iOS\nvoid lumex_main(void) {{ lumex_text_render(\"{output}\"); }}\n")),
        "linux" => (format!("{stem}_linux.lx.c"),
            format!("// Lumex Native AOT — Linux\nvoid lumex_main(void) {{ lumex_text_render(\"{output}\"); }}\n")),
        "macos" => (format!("{stem}_macos.lx.c"),
            format!("// Lumex Native AOT — macOS\nvoid lumex_main(void) {{ lumex_text_render(\"{output}\"); }}\n")),
        "windows" => (format!("{stem}_windows.lx.c"),
            format!("// Lumex Native AOT — Windows\nvoid lumex_main(void) {{ lumex_text_render(\"{output}\"); }}\n")),
        "harmonyos" => (format!("{stem}_harmony.ets"),
            format!("@Entry @Component struct LumexPage {{\n  build() {{\n    Column() {{\n      Text('{output}')\n    }}\n  }}\n}}\n")),
        "embedded" | "embedded/iot" => (format!("{stem}_embedded.c"),
            format!("#include \"lvgl/lvgl.h\"\nvoid lumex_main(void) {{\n  lv_obj_t *l=lv_label_create(lv_scr_act());\n  lv_label_set_text(l,\"{output}\");\n  lv_obj_center(l);\n}}\n")),
        _ => (format!("{stem}_{target}.lx.txt"), format!("{output}\n")),
    };
    let path = out_dir.join(&name);
    if let Err(e) = std::fs::write(&path, &content) {
        eprintln!("[{target}] Cannot write {}: {e}", path.display());
    } else {
        println!("[{target}] → {}", path.display());
    }
}
