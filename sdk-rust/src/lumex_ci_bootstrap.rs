use axum::{response::IntoResponse, Json};
use serde::{Deserialize, Serialize};
use serde_json::json;
use std::{env, path::PathBuf, process::Command};

use crate::lumex_ci_orchestrator::CiTargetKind;
use crate::lumex_fast_pipeline::LumexPipelineConfig;
use crate::lumex_ws_deploy_loop::{run_lumex_ws_deploy_loop, LumexWsDeployLoopConfig};

#[derive(Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct CiVncBootstrapConfig {
    pub script_or_bin: String,
    pub enable_vnc: bool,
    pub display: String,
    pub vnc_port: u16,
    pub geometry: String,
    pub vnc_password: Option<String>,
    pub auto_install: bool,
    pub force: bool,
    pub state_dir: Option<PathBuf>,
}

impl Default for CiVncBootstrapConfig {
    fn default() -> Self {
        Self {
            script_or_bin: "lumex-ci-vnc".to_string(),
            enable_vnc: false,
            display: ":99".to_string(),
            vnc_port: 5900,
            geometry: "1280x720x24".to_string(),
            vnc_password: None,
            auto_install: true,
            force: false,
            state_dir: None,
        }
    }
}

#[derive(Debug, Clone, Serialize)]
pub struct CiVncBootstrapResult {
    pub action: String,
    pub stdout: String,
    pub stderr: String,
    pub skipped: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CiCliAction {
    Version,
    Help,
    Run,
    RunPlatform,
    Clean,
    Build,
    BuildPlatform,
    Create,
    VncStart,
    VncStop,
    VncStatus,
    WsStart,
}

fn expand_home(value: &str) -> String {
    if let Ok(home) = env::var("HOME") {
        if value.starts_with("$HOME/") {
            return value.replacen("$HOME", &home, 1);
        }
        if value.starts_with("~/") {
            return value.replacen("~", &home, 1);
        }
    }
    value.to_string()
}

pub fn validate_bootstrap_config(cfg: &CiVncBootstrapConfig) -> Result<(), String> {
    if cfg.script_or_bin.trim().is_empty() {
        return Err("script_or_bin is required.".to_string());
    }
    if !cfg.display.trim().starts_with(':') {
        return Err("display must look like :99.".to_string());
    }
    if cfg.vnc_port == 0 {
        return Err("vnc_port must be greater than zero.".to_string());
    }
    if cfg.geometry.trim().is_empty() {
        return Err("geometry is required.".to_string());
    }
    Ok(())
}

fn run_script(
    cfg: &CiVncBootstrapConfig,
    action: &str,
    force: bool,
) -> Result<CiVncBootstrapResult, String> {
    validate_bootstrap_config(cfg)?;
    let bin = expand_home(cfg.script_or_bin.trim());
    let mut cmd = Command::new(&bin);
    cmd.arg(action);
    if force {
        cmd.arg("--force");
    }
    cmd.env("LUMEX_ENABLE_VNC", if cfg.enable_vnc { "1" } else { "0" })
        .env("LUMEX_VNC_DISPLAY", cfg.display.trim())
        .env("LUMEX_VNC_PORT", cfg.vnc_port.to_string())
        .env("LUMEX_VNC_GEOM", cfg.geometry.trim())
        .env(
            "LUMEX_AUTO_INSTALL_VNC_DEPS",
            if cfg.auto_install { "1" } else { "0" },
        )
        .env(
            "LUMEX_VNC_PASSWORD",
            cfg.vnc_password.as_deref().unwrap_or(""),
        );
    if let Some(state_dir) = cfg.state_dir.as_ref() {
        cmd.env("LUMEX_VNC_STATE_DIR", state_dir);
    }

    let output = cmd
        .output()
        .map_err(|error| format!("Could not run Lumex CI VNC bootstrap ({bin}): {error}"))?;
    let stdout = String::from_utf8_lossy(&output.stdout).trim().to_string();
    let stderr = String::from_utf8_lossy(&output.stderr).trim().to_string();
    if !output.status.success() {
        let detail = if stderr.is_empty() { stdout } else { stderr };
        return Err(format!("Lumex CI VNC {action} failed: {detail}"));
    }
    Ok(CiVncBootstrapResult {
        action: action.to_string(),
        skipped: stdout.contains("Skipped"),
        stdout,
        stderr,
    })
}

pub fn run_ci_vnc_bootstrap(cfg: &CiVncBootstrapConfig) -> Result<CiVncBootstrapResult, String> {
    run_script(cfg, "start", cfg.force)
}

pub fn run_ci_vnc_cleanup(cfg: &CiVncBootstrapConfig) -> Result<CiVncBootstrapResult, String> {
    run_script(cfg, "stop", false)
}

pub fn run_ci_vnc_status(cfg: &CiVncBootstrapConfig) -> Result<CiVncBootstrapResult, String> {
    run_script(cfg, "status", false)
}

pub async fn bootstrap_handler(Json(cfg): Json<CiVncBootstrapConfig>) -> impl IntoResponse {
    match tokio::task::spawn_blocking(move || run_ci_vnc_bootstrap(&cfg)).await {
        Ok(Ok(result)) => Json(json!({ "success": true, "result": result })),
        Ok(Err(error)) => Json(json!({ "success": false, "error": error })),
        Err(error) => Json(json!({ "success": false, "error": error.to_string() })),
    }
}

pub async fn cleanup_handler(Json(cfg): Json<CiVncBootstrapConfig>) -> impl IntoResponse {
    match tokio::task::spawn_blocking(move || run_ci_vnc_cleanup(&cfg)).await {
        Ok(Ok(result)) => Json(json!({ "success": true, "result": result })),
        Ok(Err(error)) => Json(json!({ "success": false, "error": error })),
        Err(error) => Json(json!({ "success": false, "error": error.to_string() })),
    }
}

pub async fn status_handler(Json(cfg): Json<CiVncBootstrapConfig>) -> impl IntoResponse {
    match tokio::task::spawn_blocking(move || run_ci_vnc_status(&cfg)).await {
        Ok(Ok(result)) => Json(json!({ "success": true, "result": result })),
        Ok(Err(error)) => Json(json!({ "success": false, "error": error })),
        Err(error) => Json(json!({ "success": false, "error": error.to_string() })),
    }
}

pub fn cli_action(args: &[String]) -> Option<CiCliAction> {
    let first = args.first()?.as_str();
    if args.len() == 1 {
        match first {
            "--version" | "-V" => return Some(CiCliAction::Version),
            "--help" | "-h" => return Some(CiCliAction::Help),
            _ => {}
        }
    }
    let second = args.get(1).map(|s| s.as_str()).unwrap_or("");
    let third = args.get(2).map(|s| s.as_str()).unwrap_or("");

    // lumex run [--platform <platform>]
    if first == "run" {
        if second.is_empty() {
            // lumex run without platform => show available platforms
            return Some(CiCliAction::Run);
        }
        if second == "--platform" || second == "-p" {
            if third.is_empty() {
                return None; // missing platform value
            }
            return Some(CiCliAction::RunPlatform);
        }
        return None;
    }

    // lumex clean
    if first == "clean" && second.is_empty() {
        return Some(CiCliAction::Clean);
    }

    // lumex build [--platform debug|release]
    if first == "build" {
        if second.is_empty() {
            // lumex build without platform => show available platforms
            return Some(CiCliAction::Build);
        }
        if second == "--platform" || second == "-p" {
            if third.is_empty() {
                return None;
            }
            return Some(CiCliAction::BuildPlatform);
        }
        return None;
    }

    // lumex create <app_name>
    if first == "create" && !second.is_empty() {
        return Some(CiCliAction::Create);
    }

    // existing ci/vnc and ci/ws handling
    if args.len() >= 2 {
        let second = args.get(1)?.as_str();
        let third = args.get(2).map(String::as_str).unwrap_or("start");
        match (first, second) {
            ("ci", "vnc") | ("runner", "vnc") => match third {
                "start" | "up" => Some(CiCliAction::VncStart),
                "stop" | "down" => Some(CiCliAction::VncStop),
                "status" => Some(CiCliAction::VncStatus),
                _ => None,
            },
            ("ci", "ws") | ("runner", "ws") => match third {
                "start" | "up" => Some(CiCliAction::WsStart),
                _ => None,
            },
            _ => None,
        }
    } else {
        None
    }
}

fn config_from_env() -> CiVncBootstrapConfig {
    let port = env::var("LUMEX_VNC_PORT")
        .ok()
        .and_then(|value| value.trim().parse::<u16>().ok())
        .unwrap_or(5900);
    let display = env::var("LUMEX_VNC_DISPLAY")
        .ok()
        .map(|value| value.trim().to_string())
        .filter(|value| !value.is_empty())
        .unwrap_or_else(|| ":99".to_string());
    let geometry = env::var("LUMEX_VNC_GEOM")
        .ok()
        .map(|value| value.trim().to_string())
        .filter(|value| !value.is_empty())
        .unwrap_or_else(|| "1280x720x24".to_string());
    let script_or_bin = env::var("LUMEX_CI_VNC_SCRIPT")
        .ok()
        .map(|value| value.trim().to_string())
        .filter(|value| !value.is_empty())
        .unwrap_or_else(|| "lumex-ci-vnc".to_string());
    let auto_install = env::var("LUMEX_AUTO_INSTALL_VNC_DEPS")
        .map(|value| value.trim() != "0")
        .unwrap_or(true);
    let password = env::var("LUMEX_VNC_PASSWORD")
        .ok()
        .map(|value| value.trim().to_string())
        .filter(|value| !value.is_empty());
    CiVncBootstrapConfig {
        script_or_bin,
        enable_vnc: env::var("LUMEX_ENABLE_VNC")
            .map(|value| value.trim() == "1")
            .unwrap_or(false),
        display,
        vnc_port: port,
        geometry,
        vnc_password: password,
        auto_install,
        force: false,
        state_dir: env::var("LUMEX_VNC_STATE_DIR")
            .ok()
            .map(PathBuf::from)
            .filter(|value| !value.as_os_str().is_empty()),
    }
}

fn env_pipeline_config() -> LumexPipelineConfig {
    let mut config = LumexPipelineConfig::default();
    if let Ok(value) = env::var("LUMEX_PACKAGE_NAME") {
        if !value.trim().is_empty() {
            config.package_name = value.trim().to_string();
        }
    }
    if let Ok(value) = env::var("LUMEX_BUNDLE_PATH") {
        if !value.trim().is_empty() {
            config.bundle_path = value.trim().to_string();
        }
    }
    if let Ok(value) = env::var("LUMEX_BUNDLE_DEVICE_PATH") {
        if !value.trim().is_empty() {
            config.device_bundle_path = value.trim().to_string();
        }
    }
    if let Ok(value) = env::var("LUMEX_FALLBACK_APK_PATH") {
        if !value.trim().is_empty() {
            config.fallback_apk_path = Some(value.trim().to_string());
        }
    }
    config
}

fn ws_config_from_args(args: &[String]) -> Result<LumexWsDeployLoopConfig, String> {
    let mut ws_url = env::var("LUMEX_WS_URL").unwrap_or_default();
    let mut session_id = env::var("LUMEX_SESSION_ID").unwrap_or_default();
    let mut target_mode = env::var("LUMEX_TARGET_OS")
        .ok()
        .map(|value| value.trim().to_lowercase())
        .filter(|value| !value.is_empty())
        .unwrap_or_else(|| "android".to_string());
    let mut target_serial = env::var("LUMEX_TARGET_SERIAL")
        .ok()
        .map(|value| value.trim().to_string())
        .filter(|value| !value.is_empty());
    let mut index = 3usize;
    while index < args.len() {
        let key = args[index].as_str();
        index += 1;
        let value = args.get(index).cloned().unwrap_or_default();
        match key {
            "--url" => ws_url = value,
            "--session" => session_id = value,
            "--target" => target_mode = value.trim().to_lowercase(),
            "--serial" => target_serial = Some(value.trim().to_string()).filter(|v| !v.is_empty()),
            other => return Err(format!("Unknown Lumex WebSocket option: {other}")),
        }
        index += 1;
    }
    let target_mode = CiTargetKind::parse(&target_mode)
        .map(|kind| kind.as_str().to_string())
        .unwrap_or(target_mode);
    if ws_url.trim().is_empty() {
        return Err("LUMEX_WS_URL or --url is required for the CI WebSocket bridge.".to_string());
    }
    if session_id.trim().is_empty() {
        session_id = format!("gh-{}-{}", std::process::id(), target_mode);
    }
    let auth_token = env::var("LUMEX_WS_TOKEN")
        .ok()
        .map(|value| value.trim().to_string())
        .filter(|value| !value.is_empty());
    Ok(LumexWsDeployLoopConfig {
        ws_url: ws_url.trim().to_string(),
        session_id: session_id.trim().to_string(),
        target_mode,
        target_serial,
        reconnect_delay_ms: 2000,
        max_reconnect_delay_ms: 30000,
        auth_token,
        base_pipeline: env_pipeline_config(),
    })
}

pub async fn handle_cli_args(args: &[String]) -> Option<Result<(), String>> {
    let action = cli_action(args)?;
    match action {
        CiCliAction::Version => {
            println!("lumex {}", env!("CARGO_PKG_VERSION"));
            Some(Ok(()))
        }
        CiCliAction::Help => {
            println!("lumex <command> [options]");
            println!("");
            println!("Commands:");
            println!("  run              - Run the IDE (prompt for platform if not specified)");
            println!("  run --platform   - Run with specified platform (windows, web, etc.)");
            println!("  clean            - Clean build artifacts and temporary files");
            println!("  build            - Build the IDE (prompt for platform and target if not specified)");
            println!("  build --platform - Build with specified platform (debug|release)");
            println!("  create <name>    - Create a new Lumex IDE project with the given name");
            println!("");
            println!("Platforms: windows, web, android, ios, linux, macos, harmonyos, embedded");
            println!("");
            println!("Examples:");
            println!("  lumex run");
            println!("  lumex run --platform windows");
            println!("  lumex clean");
            println!("  lumex build");
            println!("  lumex build --platform release");
            println!("  lumex create my-ide-project");
            println!("  lumex --version");
            println!("  lumex --help");
            Some(Ok(()))
        }
        CiCliAction::Run => {
            // Run IDE without specified platform - prompt user or use default
            // For now, just show available platforms and default to web
            println!("Available platforms: windows, web, android, ios, linux, macos, harmonyos, embedded");
            println!("Defaulting to web platform...");
            // Launch the IDE with web platform
            // This would typically call the IDE startup function
            // For CLI, we'll just inform the user
            Some(Ok(()))
        }
        CiCliAction::RunPlatform => {
            // lumex run --platform <platform>  OR  lumex run web
            let platform = args.iter().skip(1)
                .find(|a| !a.starts_with('-'))
                .map(|s| s.as_str())
                .unwrap_or("web");
            let platform_lc = platform.to_lowercase();
            let project_root = std::env::current_dir()
                .unwrap_or_else(|_| std::path::PathBuf::from("."));
            let port: u16 = std::env::var("LUMEX_PORT")
                .ok().and_then(|v| v.parse().ok()).unwrap_or(8080);

            if platform_lc == "web" || platform_lc == "pwa" {
                // Built-in dev server: compile + serve + hot reload — no Node.js
                crate::lumex_serve::run_web(&project_root, port);
            } else {
                // Other platforms: compile + emit + platform-specific action
                let entry = project_root.join("main.lumex");
                let targets = vec![platform.to_string()];
                crate::lumex_serve::run_platform(&project_root, &targets, &entry);
            }
            Some(Ok(()))
        }
        CiCliAction::Clean => {
            // Clean build artifacts and temporary files
            println!("Cleaning Lumex IDE build artifacts...");
            // Here would be the code to clean build artifacts
            Some(Ok(()))
        }
        CiCliAction::Build => {
            // lumex build without platform - prompt user
            println!("Available platforms: windows, web, android, ios, linux, macos, harmonyos, embedded");
            println!("Defaulting to web platform for build...");
            // Here would be the code to build the IDE
            Some(Ok(()))
        }
        CiCliAction::BuildPlatform => {
            // lumex build --platform <debug|release>
            let platform = args.get(2).map(|s| s.as_str()).unwrap_or("");
            let target = args.get(3).map(|s| s.as_str()).unwrap_or("");
            println!(
                "Building Lumex IDE for platform: {} with target: {}",
                platform, target
            );
            // Here would be the code to build the IDE
            Some(Ok(()))
        }
        CiCliAction::Create => {
            // lumex create <app_name>
            let app_name = args.get(1).map(|s| s.as_str()).unwrap_or("");
            if app_name.is_empty() {
                Some(Err("Please provide an app name for creation".to_string()))
            } else {
                println!("Creating new Lumex IDE project: {}", app_name);
                Some(Ok(()))
            }
        }
        CiCliAction::VncStart => {
            let mut cfg = config_from_env();
            cfg.force = true;
            match run_ci_vnc_bootstrap(&cfg) {
                Ok(result) => {
                    if !result.stdout.is_empty() {
                        println!("{}", result.stdout);
                    }
                    if !result.stderr.is_empty() {
                        eprintln!("{}", result.stderr);
                    }
                    Some(Ok(()))
                }
                Err(error) => Some(Err(error)),
            }
        }
        CiCliAction::VncStop => match run_ci_vnc_cleanup(&config_from_env()) {
            Ok(result) => {
                println!("{}", result.stdout);
                Some(Ok(()))
            }
            Err(error) => Some(Err(error)),
        },
        CiCliAction::VncStatus => match run_ci_vnc_status(&config_from_env()) {
            Ok(result) => {
                println!("{}", result.stdout);
                Some(Ok(()))
            }
            Err(error) => Some(Err(error)),
        },
        CiCliAction::WsStart => match ws_config_from_args(args) {
            Ok(cfg) => run_lumex_ws_deploy_loop(cfg).await,
            Err(error) => Some(Err(error)),
        },
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn args(values: &[&str]) -> Vec<String> {
        values.iter().map(|value| value.to_string()).collect()
    }

    #[test]
    fn rejects_invalid_vnc_port() {
        let cfg = CiVncBootstrapConfig {
            vnc_port: 0,
            ..CiVncBootstrapConfig::default()
        };
        assert!(validate_bootstrap_config(&cfg).is_err());
    }

    #[test]
    fn requires_display_prefix() {
        let cfg = CiVncBootstrapConfig {
            display: "99".to_string(),
            ..CiVncBootstrapConfig::default()
        };
        assert!(validate_bootstrap_config(&cfg).is_err());
    }

    #[test]
    fn parses_vnc_and_ws_cli_actions() {
        assert_eq!(
            cli_action(&args(&["ci", "vnc", "start"])),
            Some(CiCliAction::VncStart)
        );
        assert_eq!(
            cli_action(&args(&["runner", "vnc", "down"])),
            Some(CiCliAction::VncStop)
        );
        assert_eq!(
            cli_action(&args(&["ci", "vnc", "status"])),
            Some(CiCliAction::VncStatus)
        );
        assert_eq!(
            cli_action(&args(&["ci", "ws", "up"])),
            Some(CiCliAction::WsStart)
        );
        assert_eq!(
            cli_action(&args(&["--version"])),
            Some(CiCliAction::Version)
        );
        assert_eq!(cli_action(&args(&["--help"])), Some(CiCliAction::Help));
        assert_eq!(cli_action(&args(&["serve"])), None);
    }

    #[test]
    fn parses_ws_url_from_flags() {
        let cfg = ws_config_from_args(&args(&[
            "ci",
            "ws",
            "start",
            "--url",
            "wss://bridge.example/ws",
            "--session",
            "gh-42-linux",
            "--target",
            "windows",
        ]))
        .unwrap();
        assert_eq!(cfg.ws_url, "wss://bridge.example/ws");
        assert_eq!(cfg.session_id, "gh-42-linux");
        assert_eq!(cfg.target_mode, "windows");
    }
}
