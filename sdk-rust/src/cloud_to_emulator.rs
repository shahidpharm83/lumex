use axum::{response::IntoResponse, Json};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::{
    fs, io,
    path::{Path, PathBuf},
    process::Command,
    time::Instant,
};
use zip::ZipArchive;

use crate::lumex_device_manager::WirelessEndpoint;
use crate::lumex_fast_pipeline::{run_lumex_deploy_step, LumexPipelineConfig, LumexPipelineReport};

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct CloudEmulatorSyncConfig {
    pub owner: String,
    pub repo: String,
    pub token: String,
    pub workflow_id: Option<String>,
    pub artifact_name: Option<String>,
    pub adb_path: String,
    pub emulator_serial: String,
    pub package_name: String,
    pub reload_action: String,
    pub device_bundle_path: String,
    pub download_dir: PathBuf,
    pub bundle_relative_path: Option<String>,
    pub apk_relative_path: Option<String>,
    pub local_bundle_file: Option<PathBuf>,
}

impl Default for CloudEmulatorSyncConfig {
    fn default() -> Self {
        Self {
            owner: String::new(),
            repo: String::new(),
            token: String::new(),
            workflow_id: None,
            artifact_name: None,
            adb_path: "adb".to_string(),
            emulator_serial: String::new(),
            package_name: String::new(),
            reload_action: "com.lumex.action.RELOAD_BUNDLE".to_string(),
            device_bundle_path: "/data/local/tmp/lumex_ui.lxb".to_string(),
            download_dir: PathBuf::from("target/lumex-cloud"),
            bundle_relative_path: None,
            apk_relative_path: None,
            local_bundle_file: None,
        }
    }
}

impl CloudEmulatorSyncConfig {
    pub fn with_token_from_env(mut self) -> Self {
        if self.token.trim().is_empty() {
            if let Ok(token) = std::env::var("GITHUB_TOKEN") {
                self.token = token;
            }
        }
        self
    }

    fn validate(&self) -> Result<(), String> {
        if self.owner.trim().is_empty()
            || self.repo.trim().is_empty()
            || self.token.trim().is_empty()
            || self.emulator_serial.trim().is_empty()
        {
            return Err("owner, repo, token and emulator_serial are required.".to_string());
        }
        Ok(())
    }
}

#[derive(Debug, Clone, Serialize)]
pub struct CloudEmulatorSyncReport {
    pub run_id: String,
    pub zip_path: PathBuf,
    pub artifact_path: Option<PathBuf>,
    pub artifact_kind: Option<String>,
    pub push_ms: u128,
    pub broadcast_ms: u128,
    pub summary: String,
}

impl CloudEmulatorSyncReport {
    pub fn as_value(&self) -> Value {
        json!({
            "success": true,
            "run_id": self.run_id,
            "zip_path": self.zip_path,
            "artifact_path": self.artifact_path,
            "artifact_kind": self.artifact_kind,
            "push_ms": self.push_ms as u64,
            "broadcast_ms": self.broadcast_ms as u64,
            "summary": self.summary
        })
    }
}

#[derive(Debug, Clone, Serialize)]
pub struct CloudEmulatorDeployReport {
    pub sync: CloudEmulatorSyncReport,
    pub pipeline: LumexPipelineReport,
}

impl CloudEmulatorDeployReport {
    pub fn as_value(&self) -> Value {
        json!({
            "success": true,
            "sync": self.sync.as_value(),
            "pipeline": self.pipeline.as_value()
        })
    }
}

#[allow(dead_code)]
pub fn extract_json_str(json: &str, key: &str) -> Option<String> {
    let value: Value = serde_json::from_str(json).ok()?;
    value.get(key).and_then(|field| match field {
        Value::String(text) => Some(text.clone()),
        Value::Number(number) => Some(number.to_string()),
        Value::Bool(flag) => Some(flag.to_string()),
        _ => None,
    })
}

#[allow(dead_code)]
pub fn extract_json_num(json: &str, key: &str) -> Option<String> {
    let value: Value = serde_json::from_str(json).ok()?;
    value
        .get(key)
        .and_then(Value::as_u64)
        .map(|number| number.to_string())
        .or_else(|| {
            value
                .get(key)
                .and_then(Value::as_str)
                .map(str::trim)
                .filter(|text| !text.is_empty() && text.chars().all(|ch| ch.is_ascii_digit()))
                .map(str::to_string)
        })
}

pub fn run_curl_bytes(url: &str, token: &str, accept: &str) -> Result<Vec<u8>, String> {
    let auth = format!("Authorization: Bearer {}", token.trim());
    let output = Command::new("curl")
        .args([
            "-sS",
            "-L",
            "-f",
            "--max-time",
            "120",
            "-H",
            &format!("Accept: {accept}"),
            "-H",
            auth.as_str(),
            "-H",
            "X-GitHub-Api-Version: 2022-11-28",
            url,
        ])
        .output()
        .map_err(|error| format!("Could not run curl: {error}"))?;
    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr).trim().to_string();
        return Err(format!("GitHub API request failed: {stderr}"));
    }
    Ok(output.stdout)
}

fn field_as_string(value: Option<&Value>) -> Option<String> {
    value.and_then(|field| match field {
        Value::String(text) => Some(text.clone()),
        Value::Number(number) => Some(number.to_string()),
        _ => None,
    })
}

fn fetch_latest_successful_run(cfg: &CloudEmulatorSyncConfig) -> Result<(String, String), String> {
    let runs_url = match cfg.workflow_id.as_deref().map(str::trim) {
        Some(workflow_id) if !workflow_id.is_empty() => format!(
            "https://api.github.com/repos/{}/{}/actions/workflows/{}/runs?status=completed&per_page=10",
            cfg.owner.trim(),
            cfg.repo.trim(),
            workflow_id
        ),
        _ => format!(
            "https://api.github.com/repos/{}/{}/actions/runs?status=completed&per_page=10",
            cfg.owner.trim(),
            cfg.repo.trim()
        ),
    };
    let body = run_curl_bytes(&runs_url, &cfg.token, "application/vnd.github+json")?;
    let body = String::from_utf8_lossy(&body);
    let value: Value = serde_json::from_str(&body)
        .map_err(|error| format!("Invalid GitHub runs response: {error}"))?;
    let runs = value
        .get("workflow_runs")
        .and_then(Value::as_array)
        .ok_or_else(|| "GitHub runs response has no workflow_runs array.".to_string())?;
    let run = runs
        .iter()
        .find(|run| {
            run.get("status")
                .and_then(Value::as_str)
                .map(|status| status == "completed")
                .unwrap_or(false)
                && run
                    .get("conclusion")
                    .and_then(Value::as_str)
                    .map(|conclusion| conclusion == "success")
                    .unwrap_or(false)
        })
        .ok_or_else(|| "No successful completed workflow run was found.".to_string())?;
    let run_id = field_as_string(run.get("id"))
        .ok_or_else(|| "Successful workflow run has no id.".to_string())?;
    let conclusion = run
        .get("conclusion")
        .and_then(Value::as_str)
        .unwrap_or("success")
        .to_string();
    Ok((run_id, conclusion))
}

fn fetch_artifact_download_url(
    cfg: &CloudEmulatorSyncConfig,
    run_id: &str,
) -> Result<String, String> {
    let artifacts_url = format!(
        "https://api.github.com/repos/{}/{}/actions/runs/{}/artifacts?per_page=100",
        cfg.owner.trim(),
        cfg.repo.trim(),
        run_id
    );
    let body = run_curl_bytes(&artifacts_url, &cfg.token, "application/vnd.github+json")?;
    let value: Value = serde_json::from_str(&String::from_utf8_lossy(&body))
        .map_err(|error| format!("Invalid GitHub artifacts response: {error}"))?;
    let artifacts = value
        .get("artifacts")
        .and_then(Value::as_array)
        .ok_or_else(|| "GitHub artifacts response has no artifacts array.".to_string())?;
    let wanted = cfg
        .artifact_name
        .as_deref()
        .map(str::trim)
        .unwrap_or_default();
    let artifact = artifacts.iter().find(|artifact| {
        let expired = artifact
            .get("expired")
            .and_then(Value::as_bool)
            .unwrap_or(false);
        let name = artifact
            .get("name")
            .and_then(Value::as_str)
            .unwrap_or_default();
        !expired && (wanted.is_empty() || name == wanted)
    });
    let artifact = artifact.ok_or_else(|| {
        if wanted.is_empty() {
            format!("Run #{run_id} has no available artifact.")
        } else {
            format!("Run #{run_id} has no available artifact named '{wanted}'.")
        }
    })?;
    let download_url = artifact
        .get("archive_download_url")
        .and_then(Value::as_str)
        .ok_or_else(|| "Artifact has no archive_download_url.".to_string())?;
    Ok(download_url.to_string())
}

pub fn download_latest_artifact(
    cfg: &CloudEmulatorSyncConfig,
) -> Result<(String, PathBuf), String> {
    cfg.validate()?;
    let (run_id, conclusion) = fetch_latest_successful_run(cfg)?;
    if conclusion != "success" {
        return Err(format!(
            "Latest run #{run_id} is not successful (conclusion='{conclusion}')."
        ));
    }
    let download_url = fetch_artifact_download_url(cfg, &run_id)?;
    fs::create_dir_all(&cfg.download_dir)
        .map_err(|error| format!("Could not create download directory: {error}"))?;
    let zip_bytes = run_curl_bytes(&download_url, &cfg.token, "application/vnd.github+json")?;
    let safe_run_id: String = run_id.chars().filter(|ch| ch.is_ascii_digit()).collect();
    let zip_path = cfg.download_dir.join(format!(
        "lumex-run-{}.zip",
        if safe_run_id.is_empty() {
            "latest"
        } else {
            &safe_run_id
        }
    ));
    fs::write(&zip_path, zip_bytes)
        .map_err(|error| format!("Could not save artifact zip: {error}"))?;
    Ok((run_id, zip_path))
}

fn safe_file_name(name: &str) -> Option<&str> {
    let file_name = Path::new(name).file_name()?.to_str()?;
    if file_name.is_empty() || file_name == "." || file_name == ".." {
        None
    } else {
        Some(file_name)
    }
}

pub fn extract_artifact_file(
    zip_path: &Path,
    download_dir: &Path,
    run_id: &str,
    preferred_relative_path: Option<&str>,
) -> Result<PathBuf, String> {
    let file = fs::File::open(zip_path)
        .map_err(|error| format!("Could not open artifact zip: {error}"))?;
    let mut archive =
        ZipArchive::new(file).map_err(|error| format!("Could not read artifact zip: {error}"))?;
    let preferred = preferred_relative_path.map(str::trim).unwrap_or_default();
    let mut selected: Option<(usize, String)> = None;
    for index in 0..archive.len() {
        let entry = archive
            .by_index(index)
            .map_err(|error| format!("Could not inspect artifact zip entry: {error}"))?;
        if entry.is_dir() {
            continue;
        }
        let name = entry.name().to_string();
        let normalized = name.replace('\\', "/");
        if !preferred.is_empty() {
            if normalized == preferred
                || normalized.ends_with(&format!("/{preferred}"))
                || normalized.ends_with(preferred)
            {
                selected = Some((index, name));
                break;
            }
        } else if normalized.ends_with(".lxb") {
            selected = Some((index, name));
            break;
        }
    }
    if selected.is_none() {
        for index in 0..archive.len() {
            let entry = archive
                .by_index(index)
                .map_err(|error| format!("Could not inspect artifact zip entry: {error}"))?;
            if entry.is_dir() {
                continue;
            }
            let name = entry.name().to_string();
            if name.replace('\\', "/").ends_with(".apk") {
                selected = Some((index, name));
                break;
            }
        }
    }
    let (index, name) =
        selected.ok_or_else(|| "Artifact zip has no .lxb or .apk file.".to_string())?;
    let mut entry = archive
        .by_index(index)
        .map_err(|error| format!("Could not open artifact file: {error}"))?;
    let file_name = safe_file_name(&name)
        .ok_or_else(|| format!("Artifact zip has an unsafe entry name: '{name}'"))?;
    let safe_run_id: String = run_id.chars().filter(|ch| ch.is_ascii_digit()).collect();
    let out_path = download_dir.join(format!(
        "lumex-run-{}-{}",
        if safe_run_id.is_empty() {
            "latest"
        } else {
            &safe_run_id
        },
        file_name
    ));
    let mut output = fs::File::create(&out_path)
        .map_err(|error| format!("Could not create artifact file: {error}"))?;
    io::copy(&mut entry, &mut output)
        .map_err(|error| format!("Could not extract artifact file: {error}"))?;
    Ok(out_path)
}

fn adb_program(cfg: &CloudEmulatorSyncConfig) -> &str {
    let path = cfg.adb_path.trim();
    if path.is_empty() {
        "adb"
    } else {
        path
    }
}

fn push_bundle_and_broadcast(
    cfg: &CloudEmulatorSyncConfig,
    bundle_file: &Path,
) -> Result<(u128, u128), String> {
    let adb_bin = adb_program(cfg);
    let serial = cfg.emulator_serial.trim();
    let push_start = Instant::now();
    let push_output = Command::new(adb_bin)
        .args([
            "-s",
            serial,
            "push",
            &bundle_file.to_string_lossy(),
            cfg.device_bundle_path.trim(),
        ])
        .output()
        .map_err(|error| format!("Could not run adb push: {error}"))?;
    let push_ms = push_start.elapsed().as_millis();
    if !push_output.status.success() {
        let stderr = String::from_utf8_lossy(&push_output.stderr)
            .trim()
            .to_string();
        let stdout = String::from_utf8_lossy(&push_output.stdout)
            .trim()
            .to_string();
        return Err(format!(
            "Bundle push failed ({push_ms} ms): {}",
            if stderr.is_empty() { stdout } else { stderr }
        ));
    }
    let broadcast_start = Instant::now();
    let broadcast_output = Command::new(adb_bin)
        .args([
            "-s",
            serial,
            "shell",
            "am",
            "broadcast",
            "-a",
            cfg.reload_action.trim(),
            "-p",
            cfg.package_name.trim(),
            "--receiver-registered-only",
            "--es",
            "bundle_path",
            cfg.device_bundle_path.trim(),
        ])
        .output()
        .map_err(|error| format!("Could not run am broadcast: {error}"))?;
    let broadcast_ms = broadcast_start.elapsed().as_millis();
    if !broadcast_output.status.success() {
        let stderr = String::from_utf8_lossy(&broadcast_output.stderr)
            .trim()
            .to_string();
        let stdout = String::from_utf8_lossy(&broadcast_output.stdout)
            .trim()
            .to_string();
        return Err(format!(
            "Hot reload broadcast failed ({broadcast_ms} ms): {}",
            if stderr.is_empty() { stdout } else { stderr }
        ));
    }
    Ok((push_ms, broadcast_ms))
}

pub fn sync_latest_artifact_to_emulator_hot_reload(
    cfg: &CloudEmulatorSyncConfig,
    local_bundle_file: &Path,
) -> Result<CloudEmulatorSyncReport, String> {
    cfg.validate()?;
    let (run_id, zip_path) = download_latest_artifact(cfg)?;
    let bundle_file = if local_bundle_file.is_file() {
        local_bundle_file.to_path_buf()
    } else {
        extract_artifact_file(
            &zip_path,
            &cfg.download_dir,
            &run_id,
            cfg.bundle_relative_path.as_deref(),
        )?
    };
    let (push_ms, broadcast_ms) = push_bundle_and_broadcast(cfg, &bundle_file)?;
    Ok(CloudEmulatorSyncReport {
        run_id: run_id.clone(),
        zip_path,
        artifact_path: Some(bundle_file),
        artifact_kind: Some("bundle".to_string()),
        push_ms,
        broadcast_ms,
        summary: format!(
            "Cloud artifact {} pushed to {} and reloaded | push={} ms | broadcast={} ms",
            run_id, cfg.emulator_serial, push_ms, broadcast_ms
        ),
    })
}

fn preferred_endpoint(serial: &str) -> Option<WirelessEndpoint> {
    let (ip, port) = serial.rsplit_once(':')?;
    let port = port.parse::<u16>().ok()?;
    Some(WirelessEndpoint {
        ip: ip.to_string(),
        port,
    })
}

pub fn build_pipeline_config(
    cfg: &CloudEmulatorSyncConfig,
    artifact_path: &Path,
) -> LumexPipelineConfig {
    let mut pipeline = LumexPipelineConfig {
        adb_path: cfg.adb_path.clone(),
        package_name: cfg.package_name.clone(),
        device_bundle_path: cfg.device_bundle_path.clone(),
        reload_action: cfg.reload_action.clone(),
        preferred_serial: Some(cfg.emulator_serial.clone()),
        prefer_wireless: preferred_endpoint(cfg.emulator_serial.trim()).is_some(),
        wireless_endpoint: preferred_endpoint(cfg.emulator_serial.trim()),
        ..LumexPipelineConfig::default()
    };
    let artifact = artifact_path.to_string_lossy().to_string();
    if artifact.to_ascii_lowercase().ends_with(".apk") {
        pipeline.backend_changed = true;
        pipeline.fallback_apk_path = Some(artifact);
    } else {
        pipeline.backend_changed = false;
        pipeline.bundle_path = artifact;
    }
    pipeline
}

pub fn sync_and_deploy_latest_artifact(
    cfg: &CloudEmulatorSyncConfig,
) -> Result<CloudEmulatorDeployReport, String> {
    cfg.validate()?;
    let (run_id, zip_path) = download_latest_artifact(cfg)?;
    let preferred = cfg
        .apk_relative_path
        .as_deref()
        .or(cfg.bundle_relative_path.as_deref());
    let artifact_path = extract_artifact_file(&zip_path, &cfg.download_dir, &run_id, preferred)?;
    let artifact_kind = if artifact_path
        .extension()
        .and_then(|extension| extension.to_str())
        .map(|extension| extension.eq_ignore_ascii_case("apk"))
        .unwrap_or(false)
    {
        "apk"
    } else {
        "bundle"
    };
    let pipeline_cfg = build_pipeline_config(cfg, &artifact_path);
    let pipeline = run_lumex_deploy_step(&pipeline_cfg)?;
    let sync = CloudEmulatorSyncReport {
        run_id,
        zip_path,
        artifact_path: Some(artifact_path),
        artifact_kind: Some(artifact_kind.to_string()),
        push_ms: pipeline.push_ms,
        broadcast_ms: pipeline.broadcast_ms,
        summary: pipeline.summary.clone(),
    };
    Ok(CloudEmulatorDeployReport { sync, pipeline })
}

pub async fn push_handler(Json(req): Json<CloudEmulatorSyncConfig>) -> impl IntoResponse {
    let config = req.with_token_from_env();
    let local_bundle_file = config
        .local_bundle_file
        .clone()
        .unwrap_or_else(|| config.download_dir.join("lumex_ui.lxb"));
    let result = tokio::task::spawn_blocking(move || {
        sync_latest_artifact_to_emulator_hot_reload(&config, &local_bundle_file)
    })
    .await;
    match result {
        Ok(Ok(report)) => Json(report.as_value()),
        Ok(Err(error)) => Json(json!({ "success": false, "error": error })),
        Err(error) => Json(json!({ "success": false, "error": error.to_string() })),
    }
}

pub async fn sync_handler(Json(req): Json<CloudEmulatorSyncConfig>) -> impl IntoResponse {
    let config = req.with_token_from_env();
    let result =
        tokio::task::spawn_blocking(move || sync_and_deploy_latest_artifact(&config)).await;
    match result {
        Ok(Ok(report)) => Json(report.as_value()),
        Ok(Err(error)) => Json(json!({ "success": false, "error": error })),
        Err(error) => Json(json!({ "success": false, "error": error.to_string() })),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn extracts_string_and_number_fields() {
        let json = r#"{"id":123,"name":"lumem-artifact","conclusion":"success"}"#;
        assert_eq!(extract_json_num(json, "id").as_deref(), Some("123"));
        assert_eq!(
            extract_json_str(json, "name").as_deref(),
            Some("lumem-artifact")
        );
        assert!(extract_json_str(json, "missing").is_none());
    }

    #[test]
    fn rejects_missing_cloud_config_before_network() {
        let config = CloudEmulatorSyncConfig::default();
        assert!(download_latest_artifact(&config).is_err());
    }

    #[test]
    fn builds_wireless_pipeline_for_ip_serial() {
        let config = CloudEmulatorSyncConfig {
            emulator_serial: "192.168.1.45:5555".to_string(),
            package_name: "com.lumex.sample".to_string(),
            ..CloudEmulatorSyncConfig::default()
        };
        let pipeline = build_pipeline_config(&config, Path::new("build/ui.lxb"));
        assert_eq!(
            pipeline.preferred_serial.as_deref(),
            Some("192.168.1.45:5555")
        );
        assert_eq!(
            pipeline.wireless_endpoint.map(|endpoint| endpoint.port),
            Some(5555)
        );
        assert!(!pipeline.backend_changed);
    }

    #[test]
    fn builds_backend_pipeline_for_apk_artifact() {
        let config = CloudEmulatorSyncConfig {
            emulator_serial: "emulator-5554".to_string(),
            ..CloudEmulatorSyncConfig::default()
        };
        let pipeline = build_pipeline_config(&config, Path::new("build/app-debug.apk"));
        assert!(pipeline.backend_changed);
        assert!(pipeline.wireless_endpoint.is_none());
    }
}
