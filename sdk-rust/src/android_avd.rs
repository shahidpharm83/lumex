use axum::{
    response::{IntoResponse, Response},
    Extension, Json,
};
use base64::{engine::general_purpose::STANDARD, Engine as _};
use serde::Deserialize;
use serde_json::{json, Value};
use std::{
    collections::HashSet,
    env,
    fs::File,
    path::{Path, PathBuf},
    process::Stdio,
    sync::Arc,
    time::{Duration, SystemTime, UNIX_EPOCH},
};
use tokio::{
    process::{Child, Command},
    sync::Mutex,
    time::{sleep, timeout, Instant},
};

pub struct AndroidAvdState {
    pub adb: Option<PathBuf>,
    pub emulator: Option<PathBuf>,
    pub avds: Vec<String>,
    pub active_avd: Option<String>,
    pub serial: Option<String>,
    pub child: Option<Child>,
    pub last_error: Option<String>,
    pub stdout_log: Option<PathBuf>,
    pub stderr_log: Option<PathBuf>,
}

impl AndroidAvdState {
    pub fn new() -> Self {
        Self {
            adb: find_tool("adb"),
            emulator: find_tool("emulator"),
            avds: Vec::new(),
            active_avd: None,
            serial: None,
            child: None,
            last_error: None,
            stdout_log: None,
            stderr_log: None,
        }
    }
}

pub fn bundled_sdk_root() -> Option<PathBuf> {
    std::env::current_exe()
        .ok()?
        .parent()
        .and_then(|debug| debug.parent())
        .and_then(|target| target.parent())
        .map(|sdk| sdk.join("virtual-devices").join("android-sdk"))
}

pub fn bundled_avd_home() -> Option<PathBuf> {
    std::env::current_exe()
        .ok()?
        .parent()
        .and_then(|debug| debug.parent())
        .and_then(|target| target.parent())
        .map(|sdk| sdk.join("virtual-devices").join("android-avd"))
}

pub fn configure_local_runtime() {
    if let Some(root) = bundled_sdk_root().filter(|root| root.is_dir()) {
        env::set_var("ANDROID_HOME", &root);
        env::set_var("ANDROID_SDK_ROOT", &root);
    }
    if let Some(avd_home) = bundled_avd_home() {
        let _ = std::fs::create_dir_all(&avd_home);
        env::set_var("ANDROID_AVD_HOME", &avd_home);
    }
}

#[derive(Deserialize)]
pub struct StartRequest {
    #[serde(default)]
    pub avd: Option<String>,
    #[serde(default)]
    pub avd_home: Option<String>,
}

#[derive(Deserialize)]
pub struct AndroidInputRequest {
    pub kind: String,
    #[serde(default)]
    pub x: i32,
    #[serde(default)]
    pub y: i32,
    #[serde(default)]
    pub x2: i32,
    #[serde(default)]
    pub y2: i32,
    #[serde(default)]
    pub key: String,
    #[serde(default)]
    pub text: String,
    #[serde(default)]
    pub value: i32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum AvdScreenMode {
    #[serde(alias = "phone", alias = "single-screen")]
    Single,
    #[serde(alias = "dual", alias = "fold2-wide")]
    Fold2,
    #[serde(alias = "triple", alias = "fold3-wide")]
    Fold3,
    #[serde(alias = "default", alias = "physical")]
    Reset,
}

impl AvdScreenMode {
    pub fn wm_values(self) -> (&'static str, &'static str) {
        match self {
            Self::Single => ("1080x2400", "420"),
            Self::Fold2 => ("2208x1840", "420"),
            Self::Fold3 => ("3240x1080", "360"),
            Self::Reset => ("reset", "reset"),
        }
    }

    fn label(self) -> &'static str {
        match self {
            Self::Single => "single",
            Self::Fold2 => "fold2",
            Self::Fold3 => "fold3",
            Self::Reset => "reset",
        }
    }
}

#[derive(Deserialize)]
pub struct ScreenModeRequest {
    pub mode: AvdScreenMode,
    #[serde(default)]
    pub serial: Option<String>,
}

#[derive(Deserialize)]
pub struct WaitBootRequest {
    #[serde(default = "default_boot_timeout_secs")]
    pub timeout_secs: u64,
    #[serde(default = "default_boot_poll_ms")]
    pub poll_interval_ms: u64,
}

#[derive(Deserialize)]
pub struct ApkLaunchRequest {
    #[serde(default)]
    pub apk_path: String,
    #[serde(default)]
    pub package_name: String,
    #[serde(default)]
    pub main_activity: Option<String>,
    #[serde(default = "default_replace_existing")]
    pub replace_existing: bool,
    #[serde(default)]
    pub serial: Option<String>,
}

fn default_boot_timeout_secs() -> u64 {
    120
}

fn default_boot_poll_ms() -> u64 {
    1000
}

fn default_replace_existing() -> bool {
    true
}

fn find_tool(name: &str) -> Option<PathBuf> {
    let file_name = if cfg!(windows) {
        format!("{name}.exe")
    } else {
        name.to_string()
    };
    let override_key = format!("LUMEX_{}", name.to_ascii_uppercase());
    if let Ok(value) = env::var(&override_key) {
        let path = PathBuf::from(value);
        if path.is_file() {
            return Some(path);
        }
    }
    if let Ok(root) = env::var("ANDROID_HOME").or_else(|_| env::var("ANDROID_SDK_ROOT")) {
        let root = PathBuf::from(root);
        let candidates = match name {
            "adb" => vec![root.join("platform-tools").join(&file_name)],
            "emulator" => vec![root.join("emulator").join(&file_name)],
            _ => Vec::new(),
        };
        if let Some(path) = candidates.into_iter().find(|path| path.is_file()) {
            return Some(path);
        }
    }
    env::split_paths(&env::var_os("PATH").unwrap_or_default())
        .map(|directory| directory.join(&file_name))
        .find(|path| path.is_file())
}

async fn run_tool(program: &Path, args: &[String], seconds: u64) -> Result<Vec<u8>, String> {
    let command = Command::new(program).args(args).output();
    match timeout(Duration::from_secs(seconds), command).await {
        Err(_) => Err(format!(
            "timed out: {} {}",
            program.display(),
            args.join(" ")
        )),
        Ok(Err(error)) => Err(error.to_string()),
        Ok(Ok(output)) if output.status.success() => Ok(output.stdout),
        Ok(Ok(output)) => {
            let stderr = String::from_utf8_lossy(&output.stderr).trim().to_string();
            if stderr.is_empty() {
                Err(format!("command exited with {}", output.status))
            } else {
                Err(stderr)
            }
        }
    }
}

fn png_dimensions(bytes: &[u8]) -> Option<(u32, u32)> {
    let magic = [0x89, b'P', b'N', b'G', 0x0d, 0x0a, 0x1a, 0x0a];
    if bytes.len() < 24 || !bytes.starts_with(&magic) {
        return None;
    }
    let width = u32::from_be_bytes([bytes[16], bytes[17], bytes[18], bytes[19]]);
    let height = u32::from_be_bytes([bytes[20], bytes[21], bytes[22], bytes[23]]);
    if width == 0 || height == 0 {
        None
    } else {
        Some((width, height))
    }
}

fn escape_input_text(text: &str) -> String {
    text.replace('\\', "\\\\").replace(' ', "%s")
}

pub(crate) async fn adb_args_for(
    state: &Arc<Mutex<AndroidAvdState>>,
    serial: Option<&str>,
    args: &[&str],
    seconds: u64,
) -> Result<Vec<u8>, String> {
    let (adb, tracked_serial) = {
        let guard = state.lock().await;
        (
            guard
                .adb
                .clone()
                .ok_or_else(|| "ADB not found. Set ANDROID_HOME or LUMEX_ADB.".to_string())?,
            guard.serial.clone(),
        )
    };
    let target = serial
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .map(str::to_string)
        .or_else(|| tracked_serial.filter(|value| !value.trim().is_empty()));
    let mut full_args = Vec::with_capacity(args.len() + 2);
    if let Some(target) = target {
        full_args.push("-s".to_string());
        full_args.push(target);
    }
    full_args.extend(args.iter().map(|value| value.to_string()));
    run_tool(&adb, &full_args, seconds).await
}

async fn adb_args(
    state: &Arc<Mutex<AndroidAvdState>>,
    args: &[&str],
    seconds: u64,
) -> Result<Vec<u8>, String> {
    adb_args_for(state, None, args, seconds).await
}

pub async fn list_emulator_serials(adb_path: &Path) -> Result<HashSet<String>, String> {
    let args = vec!["devices".to_string()];
    let output = run_tool(adb_path, &args, 10).await?;
    Ok(parse_emulator_serials(&String::from_utf8_lossy(&output)))
}

fn parse_emulator_serials(stdout: &str) -> HashSet<String> {
    let mut serials = HashSet::new();
    for line in stdout.lines().skip(1) {
        let mut parts = line.split_whitespace();
        let Some(serial) = parts.next() else { continue };
        let Some(device_state) = parts.next() else {
            continue;
        };
        if serial.starts_with("emulator-") && device_state == "device" {
            serials.insert(serial.to_string());
        }
    }
    serials
}

async fn boot_properties(state: &Arc<Mutex<AndroidAvdState>>, serial: &str) -> (bool, bool) {
    let boot_completed = adb_args_for(
        state,
        Some(serial),
        &["shell", "getprop", "sys.boot_completed"],
        6,
    )
    .await
    .map(|output| String::from_utf8_lossy(&output).trim() == "1")
    .unwrap_or(false);
    if !boot_completed {
        return (false, false);
    }
    let bootanim = adb_args_for(
        state,
        Some(serial),
        &["shell", "getprop", "init.svc.bootanim"],
        6,
    )
    .await
    .map(|output| String::from_utf8_lossy(&output).trim().to_string())
    .unwrap_or_default();
    (true, bootanim == "stopped" || bootanim.is_empty())
}

pub async fn wait_for_boot(
    state: &Arc<Mutex<AndroidAvdState>>,
    timeout_secs: u64,
    poll_interval_ms: u64,
) -> Result<String, String> {
    let adb = {
        let guard = state.lock().await;
        guard
            .adb
            .clone()
            .ok_or_else(|| "ADB not found. Set ANDROID_HOME or LUMEX_ADB.".to_string())?
    };
    let deadline = Instant::now() + Duration::from_secs(timeout_secs.max(1));
    let poll = Duration::from_millis(poll_interval_ms.max(100));
    let mut serial = {
        let guard = state.lock().await;
        guard.serial.clone().unwrap_or_default()
    };
    while Instant::now() < deadline {
        let serials = list_emulator_serials(&adb).await.unwrap_or_default();
        if serial.trim().is_empty() || (!serials.is_empty() && !serials.contains(&serial)) {
            serial = serials.iter().min().cloned().unwrap_or_default();
        }
        if !serial.trim().is_empty() {
            let (boot_completed, bootanim_stopped) = boot_properties(state, &serial).await;
            if boot_completed && bootanim_stopped {
                let mut guard = state.lock().await;
                guard.serial = Some(serial.clone());
                guard.last_error = None;
                return Ok(serial);
            }
        }
        sleep(poll).await;
    }
    Err(format!(
        "AVD did not finish booting within {} seconds.",
        timeout_secs.max(1)
    ))
}

fn parse_wm_size(output: &str) -> Option<String> {
    let mut physical = None;
    for line in output.lines() {
        let Some((label, value)) = line.split_once(':') else {
            continue;
        };
        if matches!(label.trim(), "Override size" | "Physical size") {
            let value = value.trim();
            if !value.contains('x') {
                continue;
            }
            if label.trim() == "Override size" {
                return Some(value.to_string());
            }
            physical = Some(value.to_string());
        }
    }
    physical
}

fn parse_wm_density(output: &str) -> Option<String> {
    let mut physical = None;
    for line in output.lines() {
        let Some((label, value)) = line.split_once(':') else {
            continue;
        };
        if matches!(label.trim(), "Override density" | "Physical density") {
            let value = value.trim();
            if !value.chars().any(|character| character.is_ascii_digit()) {
                continue;
            }
            if label.trim() == "Override density" {
                return Some(value.to_string());
            }
            physical = Some(value.to_string());
        }
    }
    physical
}

fn activity_component(package_name: &str, main_activity: &str) -> String {
    let activity = main_activity.trim();
    if activity.is_empty() {
        return String::new();
    }
    if activity.contains('/') {
        activity.to_string()
    } else if activity.starts_with('.') {
        format!("{package_name}/{package_name}{activity}")
    } else {
        format!("{package_name}/{activity}")
    }
}

fn parse_resolved_activity(output: &[u8]) -> Option<String> {
    let text = String::from_utf8_lossy(output);
    for line in text.lines().rev() {
        let line = line.trim();
        if line.contains('/') && !line.starts_with("priority=") {
            return Some(line.to_string());
        }
    }
    None
}

pub(crate) async fn resolve_launcher_activity(
    state: &Arc<Mutex<AndroidAvdState>>,
    serial: Option<&str>,
    package_name: &str,
) -> Option<String> {
    let output = adb_args_for(
        state,
        serial,
        &[
            "shell",
            "cmd",
            "package",
            "resolve-activity",
            "--brief",
            package_name,
        ],
        12,
    )
    .await
    .ok()?;
    parse_resolved_activity(&output)
}

pub(crate) async fn launch_launcher_intent(
    state: &Arc<Mutex<AndroidAvdState>>,
    serial: Option<&str>,
    package_name: &str,
) -> Result<Vec<u8>, String> {
    let output = adb_args_for(
        state,
        serial,
        &[
            "shell",
            "monkey",
            "-p",
            package_name,
            "-c",
            "android.intent.category.LAUNCHER",
            "1",
        ],
        20,
    )
    .await?;
    let text = String::from_utf8_lossy(&output);
    if text.contains("No activities found") {
        return Err(format!("No LAUNCHER activity found for {package_name}."));
    }
    Ok(output)
}

pub async fn list_avds(state: &Arc<Mutex<AndroidAvdState>>) -> Value {
    let emulator = {
        let guard = state.lock().await;
        guard.emulator.clone()
    };
    let emulator = match emulator {
        Some(path) => path,
        None => {
            return json!({
                "success": false,
                "avds": [],
                "error": "Android emulator not found. Set ANDROID_HOME or LUMEX_EMULATOR."
            })
        }
    };
    let args = vec!["-list-avds".to_string()];
    match run_tool(&emulator, &args, 12).await {
        Ok(output) => {
            let avds = String::from_utf8_lossy(&output)
                .lines()
                .map(|line| line.trim().to_string())
                .filter(|line| !line.is_empty())
                .collect::<Vec<String>>();
            let mut guard = state.lock().await;
            guard.avds = avds.clone();
            guard.last_error = None;
            json!({ "success": true, "avds": avds })
        }
        Err(error) => {
            let mut guard = state.lock().await;
            guard.last_error = Some(error.clone());
            json!({ "success": false, "avds": guard.avds.clone(), "error": error })
        }
    }
}

pub async fn status(state: &Arc<Mutex<AndroidAvdState>>) -> Value {
    let (adb_available, emulator_available, avds, active_avd, child_running) = {
        let mut guard = state.lock().await;
        let child_running = guard
            .child
            .as_mut()
            .and_then(|child| child.try_wait().ok().flatten())
            .is_none()
            && guard.child.is_some();
        (
            guard.adb.is_some(),
            guard.emulator.is_some(),
            guard.avds.clone(),
            guard.active_avd.clone(),
            child_running,
        )
    };
    let device_state = if adb_available {
        match adb_args(state, &["get-state"], 4).await {
            Ok(output) => String::from_utf8_lossy(&output).trim().to_string(),
            Err(_) => "disconnected".to_string(),
        }
    } else {
        "unavailable".to_string()
    };
    let boot_completed = if device_state == "device" {
        match adb_args(state, &["shell", "getprop", "sys.boot_completed"], 4).await {
            Ok(output) => String::from_utf8_lossy(&output).trim() == "1",
            Err(_) => false,
        }
    } else {
        false
    };
    let tracked_serial = {
        let guard = state.lock().await;
        guard.serial.clone().unwrap_or_default()
    };
    let serial = if device_state == "device" {
        if tracked_serial.trim().is_empty() {
            adb_args(state, &["get-serialno"], 4)
                .await
                .map(|output| String::from_utf8_lossy(&output).trim().to_string())
                .unwrap_or_default()
        } else {
            tracked_serial
        }
    } else {
        String::new()
    };
    let error = if device_state == "device" || boot_completed {
        None
    } else {
        let guard = state.lock().await;
        guard.last_error.clone().or_else(|| {
            if child_running {
                return None;
            }
            let logs = [guard.stdout_log.as_ref(), guard.stderr_log.as_ref()];
            for path in logs.into_iter().flatten() {
                let text = std::fs::read_to_string(path).ok()?;
                let line = text
                    .lines()
                    .map(str::trim)
                    .filter(|line| !line.is_empty())
                    .rev()
                    .find(|line| {
                        let lower = line.to_ascii_lowercase();
                        lower.contains("fatal") || lower.contains("error")
                    });
                if let Some(line) = line {
                    return Some(line.to_string());
                }
            }
            None
        })
    };
    json!({
        "success": true,
        "engine": "AndroidAVD/RustADBBridge-v1",
        "tools": { "adb": adb_available, "emulator": emulator_available },
        "avds": avds,
        "active_avd": active_avd,
        "running": child_running || device_state == "device",
        "boot_completed": boot_completed,
        "device_state": device_state,
        "serial": serial,
        "error": error
    })
}

pub async fn start(state: &Arc<Mutex<AndroidAvdState>>, request: StartRequest) -> Value {
    let (emulator, mut avds, current_avd) = {
        let guard = state.lock().await;
        (
            guard.emulator.clone(),
            guard.avds.clone(),
            guard.active_avd.clone(),
        )
    };
    let emulator = match emulator {
        Some(path) => path,
        None => return json!({ "success": false, "error": "Android emulator not found." }),
    };
    if avds.is_empty() {
        if let Ok(value) = list_avds(state).await.get("avds").cloned().ok_or(()) {
            avds = serde_json::from_value(value).unwrap_or_default();
        }
    }
    let avd = request
        .avd
        .filter(|value| !value.trim().is_empty())
        .or(current_avd)
        .or_else(|| avds.first().cloned());
    let avd = match avd {
        Some(value) => value,
        None => return json!({ "success": false, "error": "No Android AVD is available." }),
    };
    let extra = env::var("LUMEX_AVD_EXTRA_ARGS").unwrap_or_default();
    let stamp = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_millis();
    let safe_avd: String = avd
        .chars()
        .map(|value| {
            if value.is_ascii_alphanumeric() || value == '-' || value == '_' {
                value
            } else {
                '_'
            }
        })
        .take(48)
        .collect();
    let log_dir = env::temp_dir().join("lumex-emulator-logs");
    let _ = std::fs::create_dir_all(&log_dir);
    let stdout_path = log_dir.join(format!("{safe_avd}-{stamp}.out.log"));
    let stderr_path = log_dir.join(format!("{safe_avd}-{stamp}.err.log"));
    let stdout_file = File::create(&stdout_path).ok();
    let stderr_file = File::create(&stderr_path).ok();
    let has_stdout = stdout_file.is_some();
    let has_stderr = stderr_file.is_some();
    let mut command = Command::new(emulator);
    command.arg("-avd").arg(&avd).arg("-no-snapshot-save");
    if let Some(home) = request
        .avd_home
        .as_ref()
        .filter(|value| !value.trim().is_empty())
    {
        command.env("ANDROID_AVD_HOME", home);
    }
    if !extra.contains("-no-window") {
        command.arg("-no-window");
    }
    if !extra.contains("pm.dexopt.first-boot") {
        command.arg("-prop").arg("pm.dexopt.first-boot=none");
    }
    if !extra.contains("pm.dexopt.boot") {
        command.arg("-prop").arg("pm.dexopt.boot=none");
    }
    if !extra.contains("pm.dexopt.bg-dexopt") {
        command.arg("-prop").arg("pm.dexopt.bg-dexopt=none");
    }
    if !extra.contains("-gpu") {
        command.arg("-gpu").arg("swiftshader");
    }
    if !extra.contains("-no-boot-anim") {
        command.arg("-no-boot-anim");
    }
    command.args(extra.split_whitespace());
    if let Some(file) = stdout_file {
        command.stdout(Stdio::from(file));
    } else {
        command.stdout(Stdio::null());
    }
    if let Some(file) = stderr_file {
        command.stderr(Stdio::from(file));
    } else {
        command.stderr(Stdio::null());
    }
    match command.spawn() {
        Ok(child) => {
            let mut guard = state.lock().await;
            guard.child = Some(child);
            guard.active_avd = Some(avd.clone());
            guard.serial = None;
            guard.last_error = None;
            guard.stdout_log = has_stdout.then_some(stdout_path.clone());
            guard.stderr_log = has_stderr.then_some(stderr_path.clone());
            json!({
                "success": true,
                "avd": avd,
                "message": "Android AVD is booting.",
                "avd_home": request.avd_home,
                "stdout_log": stdout_path.to_string_lossy(),
                "stderr_log": stderr_path.to_string_lossy()
            })
        }
        Err(error) => {
            let message = error.to_string();
            let mut guard = state.lock().await;
            guard.last_error = Some(message.clone());
            json!({ "success": false, "error": message })
        }
    }
}

pub async fn stop(state: &Arc<Mutex<AndroidAvdState>>) -> Value {
    let adb = {
        let guard = state.lock().await;
        guard.adb.clone()
    };
    if let Some(adb) = adb {
        let args = vec!["emu".to_string(), "kill".to_string()];
        let _ = run_tool(&adb, &args, 8).await;
    }
    let mut guard = state.lock().await;
    if let Some(mut child) = guard.child.take() {
        let _ = child.kill().await;
        let _ = child.wait().await;
    }
    guard.last_error = None;
    guard.serial = None;
    guard.stdout_log = None;
    guard.stderr_log = None;
    json!({ "success": true, "message": "Android AVD stopped." })
}

pub async fn frame(state: &Arc<Mutex<AndroidAvdState>>) -> Value {
    let current = status(state).await;
    if current.get("boot_completed").and_then(Value::as_bool) != Some(true) {
        return json!({
            "success": false,
            "error": "Android AVD is still booting.",
            "boot_completed": false
        });
    }
    match adb_args(state, &["exec-out", "screencap", "-p"], 25).await {
        Ok(bytes) => match png_dimensions(&bytes) {
            Some((width, height)) => json!({
                "success": true,
                "engine": "AndroidAVD/RustADBBridge-v1",
                "mime": "image/png",
                "width_px": width,
                "height_px": height,
                "png_base64": STANDARD.encode(&bytes),
                "serial": current.get("serial").cloned().unwrap_or_default()
            }),
            None => {
                json!({ "success": false, "error": "ADB screencap did not return a PNG frame." })
            }
        },
        Err(error) => {
            let mut guard = state.lock().await;
            guard.last_error = Some(error.clone());
            json!({ "success": false, "error": error })
        }
    }
}

pub async fn input(state: &Arc<Mutex<AndroidAvdState>>, request: AndroidInputRequest) -> Value {
    if request.kind == "rotate" {
        let _ = adb_args(
            state,
            &[
                "shell",
                "settings",
                "put",
                "system",
                "accelerometer_rotation",
                "0",
            ],
            12,
        )
        .await;
        let value = request.value.clamp(0, 3).to_string();
        return match adb_args(
            state,
            &[
                "shell",
                "settings",
                "put",
                "system",
                "user_rotation",
                &value,
            ],
            12,
        )
        .await
        {
            Ok(_) => json!({ "success": true, "kind": "rotate", "value": value }),
            Err(error) => json!({ "success": false, "error": error }),
        };
    }
    let mut args = vec!["shell".to_string(), "input".to_string()];
    match request.kind.as_str() {
        "tap" => args.extend([
            "tap".to_string(),
            request.x.to_string(),
            request.y.to_string(),
        ]),
        "swipe" => args.extend([
            "swipe".to_string(),
            request.x.to_string(),
            request.y.to_string(),
            request.x2.to_string(),
            request.y2.to_string(),
            "240".to_string(),
        ]),
        "key" => {
            if request.key.trim().is_empty() {
                return json!({ "success": false, "error": "key is required" });
            }
            args.extend(["keyevent".to_string(), request.key.trim().to_string()]);
        }
        "text" => args.extend(["text".to_string(), escape_input_text(&request.text)]),
        _ => {
            return json!({ "success": false, "error": format!("unsupported input kind: {}", request.kind) })
        }
    }
    let borrowed = args.iter().map(String::as_str).collect::<Vec<&str>>();
    match adb_args(state, &borrowed, 18).await {
        Ok(output) => json!({
            "success": true,
            "kind": request.kind,
            "output": String::from_utf8_lossy(&output).trim().to_string()
        }),
        Err(error) => {
            let mut guard = state.lock().await;
            guard.last_error = Some(error.clone());
            json!({ "success": false, "error": error })
        }
    }
}

pub async fn apply_avd_screen_mode(
    state: &Arc<Mutex<AndroidAvdState>>,
    serial: Option<&str>,
    mode: AvdScreenMode,
) -> Result<Value, String> {
    let (size, density) = mode.wm_values();
    adb_args_for(state, serial, &["shell", "wm", "size", size], 12)
        .await
        .map_err(|error| format!("wm size failed: {error}"))?;
    adb_args_for(state, serial, &["shell", "wm", "density", density], 12)
        .await
        .map_err(|error| format!("wm density failed: {error}"))?;
    let size_output = adb_args_for(state, serial, &["shell", "wm", "size"], 8)
        .await
        .ok();
    let density_output = adb_args_for(state, serial, &["shell", "wm", "density"], 8)
        .await
        .ok();
    let selected = match serial
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .map(str::to_string)
    {
        Some(value) => Some(value),
        None => {
            let guard = state.lock().await;
            guard
                .serial
                .clone()
                .filter(|value| !value.trim().is_empty())
        }
    };
    Ok(json!({
        "success": true,
        "mode": mode.label(),
        "size": size,
        "density": density,
        "serial": selected,
        "actual_size": size_output
            .as_deref()
            .and_then(|bytes| parse_wm_size(&String::from_utf8_lossy(bytes))),
        "actual_density": density_output
            .as_deref()
            .and_then(|bytes| parse_wm_density(&String::from_utf8_lossy(bytes))),
        "note": "Viewport override only; no physical hinge sensors are created."
    }))
}

pub async fn install_and_launch_apk(
    state: &Arc<Mutex<AndroidAvdState>>,
    req: ApkLaunchRequest,
) -> Result<Value, String> {
    if req.package_name.trim().is_empty() {
        return Err("Package name is required.".to_string());
    }
    if !Path::new(&req.apk_path).is_file() {
        return Err(format!("APK file not found: {}", req.apk_path));
    }
    let serial = req.serial.as_deref();
    let mut install_args = vec!["install"];
    if req.replace_existing {
        install_args.push("-r");
    }
    install_args.push("-t");
    install_args.push(req.apk_path.as_str());
    let install_output = adb_args_for(state, serial, &install_args, 180)
        .await
        .map_err(|error| format!("APK install failed: {error}"))?;
    let installed = String::from_utf8_lossy(&install_output).trim().to_string();
    let lowered = installed.to_ascii_lowercase();
    if lowered.contains("failure") || lowered.contains("failed") {
        return Err(format!("APK install failed: {installed}"));
    }

    let explicit_component = activity_component(
        &req.package_name,
        req.main_activity.as_deref().unwrap_or_default(),
    );
    let resolved_activity = if explicit_component.is_empty() {
        resolve_launcher_activity(state, serial, &req.package_name).await
    } else {
        None
    };
    let component = if explicit_component.is_empty() {
        resolved_activity.clone().unwrap_or_default()
    } else {
        explicit_component
    };
    let mut activity_error = None;
    let launched = if component.is_empty() {
        None
    } else {
        match adb_args_for(
            state,
            serial,
            &["shell", "am", "start", "-n", &component],
            20,
        )
        .await
        {
            Ok(output) => Some(output),
            Err(error) => {
                activity_error = Some(error);
                None
            }
        }
    };
    let (launcher, launch_output) = if let Some(output) = launched {
        ("activity", output)
    } else {
        let monkey_output = launch_launcher_intent(state, serial, &req.package_name)
            .await
            .map_err(|error| match activity_error {
                Some(activity_error) => format!(
                    "Activity launch failed ({activity_error}); launcher fallback failed ({error})"
                ),
                None => format!("App launch failed: {error}"),
            })?;
        ("monkey", monkey_output)
    };

    Ok(json!({
        "success": true,
        "package_name": req.package_name,
        "apk_path": req.apk_path,
        "component": component,
        "resolved_activity": resolved_activity,
        "launcher": launcher,
        "installed_output": installed,
        "launched_output": String::from_utf8_lossy(&launch_output).trim().to_string()
    }))
}

pub async fn status_handler(Extension(state): Extension<Arc<Mutex<AndroidAvdState>>>) -> Response {
    Json(status(&state).await).into_response()
}

pub async fn avds_handler(Extension(state): Extension<Arc<Mutex<AndroidAvdState>>>) -> Response {
    Json(list_avds(&state).await).into_response()
}

pub async fn start_handler(
    Extension(state): Extension<Arc<Mutex<AndroidAvdState>>>,
    Json(request): Json<StartRequest>,
) -> Response {
    Json(start(&state, request).await).into_response()
}

pub async fn stop_handler(Extension(state): Extension<Arc<Mutex<AndroidAvdState>>>) -> Response {
    Json(stop(&state).await).into_response()
}

pub async fn frame_handler(Extension(state): Extension<Arc<Mutex<AndroidAvdState>>>) -> Response {
    Json(frame(&state).await).into_response()
}

pub async fn input_handler(
    Extension(state): Extension<Arc<Mutex<AndroidAvdState>>>,
    Json(request): Json<AndroidInputRequest>,
) -> Response {
    Json(input(&state, request).await).into_response()
}

pub async fn screen_mode_handler(
    Extension(state): Extension<Arc<Mutex<AndroidAvdState>>>,
    Json(request): Json<ScreenModeRequest>,
) -> Response {
    match apply_avd_screen_mode(&state, request.serial.as_deref(), request.mode).await {
        Ok(result) => Json(result).into_response(),
        Err(error) => Json(json!({ "success": false, "error": error })).into_response(),
    }
}

pub async fn wait_boot_handler(
    Extension(state): Extension<Arc<Mutex<AndroidAvdState>>>,
    Json(request): Json<WaitBootRequest>,
) -> Response {
    match wait_for_boot(&state, request.timeout_secs, request.poll_interval_ms).await {
        Ok(serial) => Json(json!({
            "success": true,
            "boot_completed": true,
            "serial": serial
        }))
        .into_response(),
        Err(error) => Json(json!({ "success": false, "error": error })).into_response(),
    }
}

pub async fn apk_launch_handler(
    Extension(state): Extension<Arc<Mutex<AndroidAvdState>>>,
    Json(request): Json<ApkLaunchRequest>,
) -> Response {
    match install_and_launch_apk(&state, request).await {
        Ok(result) => Json(result).into_response(),
        Err(error) => Json(json!({ "success": false, "error": error })).into_response(),
    }
}

#[cfg(test)]
mod android_avd_tests {
    use super::*;

    #[test]
    fn reads_png_dimensions_from_header() {
        let mut bytes = vec![0x89, b'P', b'N', b'G', 0x0d, 0x0a, 0x1a, 0x0a];
        bytes.extend_from_slice(&[0, 0, 0, 13, b'I', b'H', b'D', b'R']);
        bytes.extend_from_slice(&[0, 0, 1, 92, 0, 0, 2, 40]);
        assert_eq!(png_dimensions(&bytes), Some((348, 552)));
    }

    #[test]
    fn rejects_non_png_payload() {
        assert_eq!(png_dimensions(b"not a png"), None);
    }

    #[test]
    fn escapes_adb_input_text() {
        assert_eq!(escape_input_text("hello world"), "hello%sworld");
        assert_eq!(escape_input_text("a\\b"), "a\\\\b");
    }

    #[test]
    fn screen_modes_map_to_wm_values() {
        assert_eq!(AvdScreenMode::Single.wm_values(), ("1080x2400", "420"));
        assert_eq!(AvdScreenMode::Fold2.wm_values(), ("2208x1840", "420"));
        assert_eq!(AvdScreenMode::Fold3.wm_values(), ("3240x1080", "360"));
        assert_eq!(AvdScreenMode::Reset.wm_values(), ("reset", "reset"));
    }

    #[test]
    fn screen_mode_accepts_dual_and_triple_aliases() {
        let dual: AvdScreenMode = serde_json::from_str("\"dual\"").unwrap();
        let triple: AvdScreenMode = serde_json::from_str("\"triple\"").unwrap();
        assert_eq!(dual, AvdScreenMode::Fold2);
        assert_eq!(triple, AvdScreenMode::Fold3);
    }

    #[test]
    fn parses_wm_size_and_density_overrides() {
        let size = "Physical size: 1080x2400\nOverride size: 2208x1840\n";
        let density = "Physical density: 420\nOverride density: 360\n";
        assert_eq!(parse_wm_size(size), Some("2208x1840".to_string()));
        assert_eq!(parse_wm_density(density), Some("360".to_string()));
        assert_eq!(
            parse_wm_size("Physical size: 1080x2400"),
            Some("1080x2400".to_string())
        );
    }

    #[test]
    fn parses_connected_emulator_serials() {
        let output = "List of devices attached\nemulator-5554\tdevice\nemulator-5556\toffline\nphysical123\tdevice\n";
        let serials = parse_emulator_serials(output);
        assert_eq!(serials, HashSet::from(["emulator-5554".to_string()]));
    }

    #[test]
    fn builds_activity_component() {
        assert_eq!(
            activity_component("com.lumex.demo", ".MainActivity"),
            "com.lumex.demo/com.lumex.demo.MainActivity"
        );
        assert_eq!(
            activity_component("com.lumex.demo", "MainActivity"),
            "com.lumex.demo/MainActivity"
        );
        assert_eq!(activity_component("com.lumex.demo", ""), "");
    }

    #[test]
    fn parses_resolved_launcher_activity() {
        let output = b"priority=0\ncom.lumex.demo/.GeneratedLauncherActivity\n";
        assert_eq!(
            parse_resolved_activity(output),
            Some("com.lumex.demo/.GeneratedLauncherActivity".to_string())
        );
        assert_eq!(parse_resolved_activity(b"package not found"), None);
    }
}
