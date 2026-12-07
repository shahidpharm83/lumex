use axum::{response::IntoResponse, Json};
use serde::{Deserialize, Serialize};
use std::{
    fs,
    path::{Path, PathBuf},
    process::Command,
};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LumexSdkSetupConfig {
    pub sdk_version: String,
    pub install_dir: PathBuf,
    pub install_script_url: Option<String>,
}

impl Default for LumexSdkSetupConfig {
    fn default() -> Self {
        Self {
            sdk_version: String::new(),
            install_dir: PathBuf::from(".lumex"),
            install_script_url: None,
        }
    }
}

#[derive(Debug, Clone, Serialize)]
pub struct LumexSdkSetupResult {
    pub bin_dir: PathBuf,
    pub version_output: String,
    pub ci_vnc_script: Option<PathBuf>,
}

pub fn validate_setup_config(cfg: &LumexSdkSetupConfig) -> Result<(), String> {
    if cfg.sdk_version.trim().is_empty() {
        return Err("sdk_version is required.".to_string());
    }
    if let Some(url) = cfg
        .install_script_url
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
    {
        if !url.starts_with("https://") {
            return Err("install_script_url must be an HTTPS URL.".to_string());
        }
    }
    Ok(())
}

fn run_install_script(cfg: &LumexSdkSetupConfig, url: &str) -> Result<(), String> {
    let script_path = cfg
        .install_dir
        .join(format!("lumex-install-{}.sh", std::process::id()));
    let script_arg = script_path.to_string_lossy().to_string();
    let download = Command::new("curl")
        .args(["-fsSL", url, "-o", script_arg.as_str()])
        .output()
        .map_err(|error| format!("Could not download Lumex SDK installer: {error}"))?;
    if !download.status.success() {
        let stderr = String::from_utf8_lossy(&download.stderr).trim().to_string();
        let _ = fs::remove_file(&script_path);
        return Err(format!("Lumex SDK installer download failed: {stderr}"));
    }
    let install = Command::new("sh")
        .arg(&script_path)
        .env("LUMEX_VERSION", cfg.sdk_version.trim())
        .env("LUMEX_INSTALL_DIR", &cfg.install_dir)
        .output()
        .map_err(|error| {
            let _ = fs::remove_file(&script_path);
            format!("Could not run Lumex SDK installer: {error}")
        })?;
    let _ = fs::remove_file(&script_path);
    if !install.status.success() {
        let stderr = String::from_utf8_lossy(&install.stderr).trim().to_string();
        let stdout = String::from_utf8_lossy(&install.stdout).trim().to_string();
        let detail = if stderr.is_empty() { stdout } else { stderr };
        return Err(format!("Lumex SDK installation failed: {detail}"));
    }
    Ok(())
}

fn install_ci_vnc_script(bin_dir: &Path) -> Result<Option<PathBuf>, String> {
    let repo_script = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .map(|parent| parent.join("scripts").join("lumex-ci-vnc.sh"));
    let local_script = PathBuf::from("scripts").join("lumex-ci-vnc.sh");
    let source = [repo_script, Some(local_script)]
        .into_iter()
        .flatten()
        .find(|candidate| candidate.is_file());
    let Some(source) = source else {
        return Ok(None);
    };
    let target = bin_dir.join("lumex-ci-vnc");
    fs::copy(&source, &target)
        .map_err(|error| format!("Could not install lumex-ci-vnc helper: {error}"))?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        fs::set_permissions(&target, fs::Permissions::from_mode(0o755))
            .map_err(|error| format!("Could not mark lumex-ci-vnc executable: {error}"))?;
    }
    Ok(Some(target))
}

pub fn install_and_verify_lumex_sdk(
    cfg: &LumexSdkSetupConfig,
) -> Result<LumexSdkSetupResult, String> {
    validate_setup_config(cfg)?;
    let bin_dir = cfg.install_dir.join("bin");
    fs::create_dir_all(&bin_dir)
        .map_err(|error| format!("Could not create SDK directory: {error}"))?;
    if let Some(url) = cfg
        .install_script_url
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
    {
        run_install_script(cfg, url)?;
    }
    let ci_vnc_script = install_ci_vnc_script(&bin_dir)?;

    let local_binary = bin_dir.join(if cfg!(target_os = "windows") {
        "lumex.exe"
    } else {
        "lumex"
    });
    let candidate = if local_binary.is_file() {
        local_binary.to_string_lossy().to_string()
    } else {
        "lumex".to_string()
    };
    let output = Command::new(&candidate)
        .arg("--version")
        .output()
        .map_err(|error| format!("Could not run lumex --version ({candidate}): {error}"))?;
    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr).trim().to_string();
        let stdout = String::from_utf8_lossy(&output.stdout).trim().to_string();
        let detail = if stderr.is_empty() { stdout } else { stderr };
        return Err(format!("Lumex SDK verification failed: {detail}"));
    }
    Ok(LumexSdkSetupResult {
        bin_dir,
        version_output: String::from_utf8_lossy(&output.stdout).trim().to_string(),
        ci_vnc_script,
    })
}

pub async fn setup_handler(Json(cfg): Json<LumexSdkSetupConfig>) -> impl IntoResponse {
    let result = tokio::task::spawn_blocking(move || install_and_verify_lumex_sdk(&cfg)).await;
    match result {
        Ok(Ok(result)) => Json(serde_json::json!({ "success": true, "result": result })),
        Ok(Err(error)) => Json(serde_json::json!({ "success": false, "error": error })),
        Err(error) => Json(serde_json::json!({ "success": false, "error": error.to_string() })),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn requires_sdk_version() {
        let config = LumexSdkSetupConfig::default();
        assert!(validate_setup_config(&config).is_err());
    }

    #[test]
    fn requires_https_install_script_url() {
        let config = LumexSdkSetupConfig {
            sdk_version: "1.0.0".to_string(),
            install_dir: PathBuf::from(".lumex"),
            install_script_url: Some("http://example.com/install.sh".to_string()),
        };
        let error = validate_setup_config(&config).unwrap_err();
        assert!(error.contains("HTTPS"));
    }

    #[test]
    fn accepts_https_install_script_url() {
        let config = LumexSdkSetupConfig {
            sdk_version: "1.0.0".to_string(),
            install_dir: PathBuf::from(".lumex"),
            install_script_url: Some("https://example.com/install.sh".to_string()),
        };
        assert!(validate_setup_config(&config).is_ok());
    }
}
