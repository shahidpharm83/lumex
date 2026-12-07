use axum::{extract::Json, Extension};
use futures_util::StreamExt;
use quick_xml::events::{BytesStart, Event};
use quick_xml::Reader;
use reqwest::Url;
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use std::collections::HashMap;
use std::fs::File;
use std::io;
use std::path::{Component, Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};
use tokio::io::AsyncWriteExt;
use tokio::sync::Mutex;
use tokio::task::JoinHandle;

pub type SharedState = Arc<Mutex<VirtualDeviceState>>;

const ANDROID_CATALOG_URLS: [&str; 8] = [
    "https://dl.google.com/android/repository/sys-img/android/sys-img2-1.xml",
    "https://dl.google.com/android/repository/sys-img/google_apis/sys-img2-1.xml",
    "https://dl.google.com/android/repository/sys-img/google_apis_playstore/sys-img2-1.xml",
    "https://dl.google.com/android/repository/sys-img/google_apis_playstore/sys-img2-3.xml",
    "https://dl.google.com/android/repository/sys-img/aosp_tablet/sys-img2-3.xml",
    "https://dl.google.com/android/repository/sys-img/google_apis_tablet/sys-img2-3.xml",
    "https://dl.google.com/android/repository/sys-img/android-tv/sys-img2-1.xml",
    "https://dl.google.com/android/repository/sys-img/android-wear/sys-img2-1.xml",
];
const CATALOG_TTL_SECS: u64 = 900;

const CURATED_PLATFORM_VERSIONS: [(&str, &[&str]); 6] = [
    ("ios", &["27", "26", "18", "17", "16"]),
    ("macos", &["27", "26"]),
    ("windows", &["11"]),
    ("harmonyos", &["7", "6", "5", "4", "3"]),
    ("linux", &["7.3", "6.18", "6.12", "6.6", "6.1"]),
    ("embedded", &["4.5", "4.4", "4.3", "3.7", "3.6"]),
];

const PLATFORMS: [(&str, &str, &str); 7] = [
    (
        "android",
        "Android",
        "Google system images, Android 12 (API 31)+; host CPU ABI is detected automatically.",
    ),
    (
        "ios",
        "iOS",
        "Latest 5 major iOS versions (27, 26, 18, 17, 16); import a licensed Apple image URL or bundle.",
    ),
    (
        "macos",
        "macOS",
        "Latest 2 macOS versions (27, 26); import a licensed Apple image URL or bundle.",
    ),
    (
        "windows",
        "Windows",
        "Windows 11 only; import a licensed Windows image URL or bundle.",
    ),
    (
        "linux",
        "Linux",
        "Latest 5 supported kernel lines (7.3, 6.18, 6.12, 6.6, 6.1); import a licensed image URL or bundle.",
    ),
    (
        "harmonyos",
        "HarmonyOS",
        "Latest 5 HarmonyOS majors (7, 6, 5, 4, 3); import a licensed Huawei image URL or bundle.",
    ),
    (
        "embedded",
        "Embedded / IoT",
        "Latest 5 Zephyr releases (4.5, 4.4, 4.3, 3.7, 3.6); import a licensed firmware URL or bundle.",
    ),
];

#[derive(Clone, Serialize, Deserialize)]
pub struct DeviceImage {
    #[serde(default)]
    pub id: String,
    #[serde(default)]
    pub platform: String,
    #[serde(default)]
    pub name: String,
    #[serde(default)]
    pub version: String,
    #[serde(default)]
    pub arch: String,
    #[serde(default = "default_source")]
    pub source: String,
    #[serde(default)]
    pub path: Option<String>,
    #[serde(default)]
    pub url: Option<String>,
    #[serde(default)]
    pub sha256: Option<String>,
    #[serde(default)]
    pub size_bytes: Option<u64>,
    #[serde(default)]
    pub api_version: String,
    #[serde(default)]
    pub os_version: String,
    #[serde(default)]
    pub note: Option<String>,
}

fn default_source() -> String {
    "remote".to_string()
}

#[derive(Clone, Serialize, Deserialize)]
pub struct VirtualDevice {
    #[serde(default)]
    pub id: String,
    #[serde(default)]
    pub platform: String,
    #[serde(default)]
    pub name: String,
    #[serde(default)]
    pub image_id: String,
    #[serde(default)]
    pub profile: String,
    #[serde(default = "default_category")]
    pub category: String,
    #[serde(default = "default_os")]
    pub os: String,
    #[serde(default)]
    pub width: u32,
    #[serde(default)]
    pub height: u32,
    #[serde(default)]
    pub dpr: f64,
    #[serde(default)]
    pub refresh_hz: u32,
    #[serde(default)]
    pub image_name: String,
    #[serde(default)]
    pub image_path: String,
    #[serde(default)]
    pub api_version: String,
    #[serde(default)]
    pub os_version: String,
    #[serde(default = "default_active")]
    pub active: bool,
    #[serde(default)]
    pub created_at: u64,
}

fn default_category() -> String {
    "phone".to_string()
}

fn default_os() -> String {
    "android".to_string()
}

fn default_active() -> bool {
    true
}

#[derive(Clone, Serialize)]
pub struct DownloadJob {
    pub id: String,
    pub image_id: String,
    pub platform: String,
    pub name: String,
    pub status: String,
    pub received_bytes: u64,
    pub total_bytes: Option<u64>,
    pub progress: f64,
    pub error: Option<String>,
    pub log: Vec<String>,
    pub started_at: u64,
    pub finished_at: Option<u64>,
}

#[derive(Clone, Serialize, Deserialize)]
struct PersistedState {
    #[serde(default)]
    images: Vec<DeviceImage>,
    #[serde(default)]
    devices: Vec<VirtualDevice>,
}

#[derive(Deserialize)]
pub struct PlatformRequest {
    #[serde(default)]
    pub platform: String,
}

#[derive(Deserialize)]
pub struct RegisterRequest {
    #[serde(default)]
    pub platform: String,
    #[serde(default)]
    pub name: String,
    #[serde(default)]
    pub version: String,
    #[serde(default)]
    pub arch: String,
    #[serde(default)]
    pub path: String,
    #[serde(default)]
    pub url: String,
    #[serde(default)]
    pub sha256: String,
    #[serde(default)]
    pub note: String,
}

#[derive(Deserialize)]
pub struct InstallRequest {
    #[serde(default)]
    pub id: String,
    #[serde(default)]
    pub platform: String,
    #[serde(default)]
    pub name: String,
    #[serde(default)]
    pub version: String,
    #[serde(default)]
    pub arch: String,
    #[serde(default)]
    pub url: String,
    #[serde(default)]
    pub sha256: String,
    #[serde(default)]
    pub note: String,
}

#[derive(Deserialize)]
pub struct JobRequest {
    #[serde(default)]
    pub id: String,
}

#[derive(Deserialize)]
pub struct CreateDeviceRequest {
    #[serde(default)]
    pub platform: String,
    #[serde(default)]
    pub image_id: String,
    #[serde(default)]
    pub name: String,
    #[serde(default)]
    pub profile: String,
    #[serde(default)]
    pub width: u32,
    #[serde(default)]
    pub height: u32,
    #[serde(default)]
    pub dpr: f64,
    #[serde(default)]
    pub refresh_hz: u32,
}

#[derive(Deserialize)]
pub struct SetActiveRequest {
    #[serde(default)]
    pub platform: String,
    #[serde(default)]
    pub name: String,
    #[serde(default)]
    pub active: bool,
}

#[derive(Deserialize)]
pub struct DeleteDeviceRequest {
    #[serde(default)]
    pub platform: String,
    #[serde(default)]
    pub name: String,
}

#[derive(Deserialize)]
pub struct RemoveImageRequest {
    #[serde(default)]
    pub id: String,
}

pub struct VirtualDeviceState {
    storage: PathBuf,
    catalog_url: Option<String>,
    max_download_bytes: u64,
    download_timeout_secs: u64,
    allowed_hosts: Vec<String>,
    images: Vec<DeviceImage>,
    devices: Vec<VirtualDevice>,
    jobs: HashMap<String, DownloadJob>,
    job_order: Vec<String>,
    cancel_flags: HashMap<String, Arc<AtomicBool>>,
    handles: HashMap<String, JoinHandle<()>>,
    catalog_fetched_at: Option<Instant>,
}

impl VirtualDeviceState {
    pub fn new() -> Self {
        let default_storage = std::env::current_exe()
            .ok()
            .and_then(|path| {
                path.parent()
                    .and_then(|debug| debug.parent())
                    .map(|target| target.parent().map(|root| root.join("virtual-devices")))
                    .flatten()
            })
            .unwrap_or_else(|| PathBuf::from("sdk-rust/virtual-devices"));
        let storage = std::env::var("LUMEX_VDEVICE_STORAGE_DIR")
            .map(PathBuf::from)
            .unwrap_or(default_storage);
        let _ = std::fs::create_dir_all(storage.join("images"));
        let _ = std::fs::create_dir_all(storage.join("devices"));

        let catalog_path = storage.join("catalog.json");
        let legacy_catalog_path = legacy_storage(&storage).join("catalog.json");
        let primary = load_persisted(&catalog_path);
        let legacy = load_persisted(&legacy_catalog_path);
        let mut persisted = primary.clone().unwrap_or(PersistedState {
            images: Vec::new(),
            devices: Vec::new(),
        });
        let mut changed = primary.is_none();
        if primary.is_none() {
            if let Some(state) = legacy.clone() {
                persisted = state;
            }
        }
        if let Some(state) = legacy {
            changed |= merge_legacy_state(&storage, &mut persisted, state);
        }
        for image in persisted.images.iter_mut() {
            if image.api_version.trim().is_empty() {
                image.api_version = image.version.clone();
                changed = true;
            }
            if image.os_version.trim().is_empty() {
                image.os_version = if image.platform == "android" {
                    android_os_version(&image.version)
                } else {
                    image.version.clone()
                };
                changed = true;
            }
            if let Some(path) = image.path.clone() {
                if let Some(resolved) = resolve_stored_image(&storage, &image.platform, &path) {
                    let resolved = resolved.to_string_lossy().to_string();
                    if resolved != path {
                        image.path = Some(resolved);
                        image.source = "downloaded".to_string();
                        changed = true;
                    }
                }
            }
        }
        for device in persisted.devices.iter_mut() {
            if let Some(image) = persisted
                .images
                .iter()
                .find(|image| image.id == device.image_id)
            {
                if device.api_version.trim().is_empty() {
                    device.api_version = image.api_version.clone();
                    changed = true;
                }
                if device.os_version.trim().is_empty() {
                    device.os_version = image.os_version.clone();
                    changed = true;
                }
                if device.image_path.trim().is_empty() || !Path::new(&device.image_path).is_file() {
                    if let Some(path) = image.path.as_deref() {
                        if Path::new(path).is_file() {
                            device.image_path = path.to_string();
                            changed = true;
                        }
                    }
                }
            }
        }

        let catalog_url = std::env::var("LUMEX_VDEVICE_CATALOG_URL")
            .ok()
            .map(|value| value.trim().to_string())
            .filter(|value| !value.is_empty());
        let max_download_bytes = std::env::var("LUMEX_VDEVICE_MAX_DOWNLOAD_BYTES")
            .ok()
            .and_then(|value| value.parse::<u64>().ok())
            .unwrap_or(8 * 1024 * 1024 * 1024);
        let download_timeout_secs = std::env::var("LUMEX_VDEVICE_DOWNLOAD_TIMEOUT_SECS")
            .ok()
            .and_then(|value| value.parse::<u64>().ok())
            .unwrap_or(1800)
            .clamp(30, 21600);
        let allowed_hosts = std::env::var("LUMEX_VDEVICE_DOWNLOAD_HOSTS")
            .ok()
            .map(|value| {
                value
                    .split(',')
                    .map(|host| host.trim().to_ascii_lowercase())
                    .filter(|host| !host.is_empty())
                    .collect()
            })
            .unwrap_or_default();

        let state = Self {
            storage,
            catalog_url,
            max_download_bytes,
            download_timeout_secs,
            allowed_hosts,
            images: persisted.images,
            devices: persisted.devices,
            jobs: HashMap::new(),
            job_order: Vec::new(),
            cancel_flags: HashMap::new(),
            handles: HashMap::new(),
            catalog_fetched_at: None,
        };
        if changed {
            let _ = state.persist();
        }
        state
    }

    pub async fn prepare_android_avd(&self, name: &str, platform: &str) -> Result<Value, String> {
        let device = self
            .devices
            .iter()
            .find(|device| {
                device.name == name
                    && (platform.is_empty() || platform == "all" || device.platform == platform)
            })
            .ok_or_else(|| format!("Virtual device '{}' not found.", name))?;
        if device.platform != "android" {
            return Err("Only Android virtual devices can boot through emulator.exe.".to_string());
        }
        let image = self
            .images
            .iter()
            .find(|image| image.id == device.image_id)
            .ok_or_else(|| format!("Image '{}' for '{}' not found.", device.image_id, name))?;
        let (target, tag, abi) = android_image_parts(&image.name)
            .ok_or_else(|| format!("Image '{}' has no Android system-image layout.", image.name))?;
        let image_path = if device.image_path.trim().is_empty() {
            image.path.clone().unwrap_or_default()
        } else {
            device.image_path.clone()
        };
        let image_path = normalize_stored_path(&image_path);
        if !image_path.is_file() {
            return Err(format!(
                "System image not found at {}.",
                image_path.display()
            ));
        }
        let sdk_root = std::env::var("ANDROID_HOME")
            .or_else(|_| std::env::var("ANDROID_SDK_ROOT"))
            .map(PathBuf::from)
            .map_err(|_| {
                "ANDROID_HOME or ANDROID_SDK_ROOT is not set to a valid SDK.".to_string()
            })?;
        if !sdk_root.is_dir() {
            return Err("ANDROID_HOME or ANDROID_SDK_ROOT is not a directory.".to_string());
        }
        let system_dir = sdk_root
            .join("system-images")
            .join(&target)
            .join(&tag)
            .join(&abi);
        let extract_source = image_path.clone();
        let extract_target = system_dir.clone();
        let extract_abi = abi.clone();
        tokio::task::spawn_blocking(move || {
            extract_android_system_image(&extract_source, &extract_target, &extract_abi)
        })
        .await
        .map_err(|error| error.to_string())??;
        let avd_name = format!("lumex_{}", safe_token(&device.name));
        let avd_root = android_avd_home()?;
        write_android_avd_files(
            &avd_root,
            &avd_name,
            &device.name,
            device.width,
            device.height,
            &target,
            &tag,
            &abi,
        )?;
        Ok(json!({
            "success": true,
            "device": device.name,
            "image": image.name,
            "avd": avd_name,
            "target": target,
            "tag": tag,
            "abi": abi,
            "system_image_dir": system_dir.to_string_lossy(),
            "avd_home": avd_root.to_string_lossy()
        }))
    }

    fn persist(&self) -> Result<(), String> {
        let data = PersistedState {
            images: self.images.clone(),
            devices: self.devices.clone(),
        };
        let content = serde_json::to_string_pretty(&data).map_err(|error| error.to_string())?;
        let final_path = self.storage.join("catalog.json");
        let temp_path = self.storage.join("catalog.json.tmp");
        std::fs::write(&temp_path, content).map_err(|error| error.to_string())?;
        if final_path.exists() {
            std::fs::remove_file(&final_path).map_err(|error| error.to_string())?;
        }
        std::fs::rename(&temp_path, &final_path).map_err(|error| error.to_string())?;
        Ok(())
    }

    fn image_dir(&self, platform: &str) -> PathBuf {
        self.storage.join("images").join(safe_token(platform))
    }

    fn device_file(&self, platform: &str, id: &str) -> PathBuf {
        self.storage
            .join("devices")
            .join(safe_token(platform))
            .join(format!("{}.json", safe_token(id)))
    }

    fn validate_url(&self, value: &str) -> Result<Url, String> {
        let url =
            Url::parse(value).map_err(|_| "URL must be an absolute http(s) URL".to_string())?;
        if !matches!(url.scheme(), "http" | "https") {
            return Err("Only http(s) download URLs are supported".to_string());
        }
        let host = url
            .host_str()
            .ok_or_else(|| "Download URL must include a host".to_string())?
            .to_ascii_lowercase();
        if !self.allowed_hosts.is_empty()
            && !self
                .allowed_hosts
                .iter()
                .any(|allowed| host == *allowed || host.ends_with(&format!(".{}", allowed)))
        {
            return Err(format!(
                "Download host '{}' is not allowed by LUMEX_VDEVICE_DOWNLOAD_HOSTS",
                host
            ));
        }
        Ok(url)
    }

    fn summary(&self, platform: &str) -> Value {
        let matches_platform =
            |value: &str| platform.is_empty() || platform == "all" || value == platform;
        let mut allowed_versions: HashMap<String, Vec<String>> = HashMap::new();
        for (curated_platform, _) in CURATED_PLATFORM_VERSIONS {
            if curated_platform == "windows" {
                continue;
            }
            let mut versions: Vec<String> = self
                .images
                .iter()
                .filter(|image| image.platform == curated_platform && image.path.is_none())
                .map(|image| image.version.clone())
                .collect();
            versions.sort_by(|left, right| {
                version_major(right)
                    .cmp(&version_major(left))
                    .then_with(|| right.cmp(left))
            });
            versions.dedup();
            let limit = if curated_platform == "macos" { 2 } else { 5 };
            allowed_versions.insert(
                curated_platform.to_string(),
                versions.into_iter().take(limit).collect(),
            );
        }
        let is_visible = |image: &&DeviceImage| -> bool {
            if image.path.is_some() || !image_matches_host(image) {
                return image.path.is_some();
            }
            match image.platform.as_str() {
                "android" => android_api_number(&image.api_version) >= 31,
                "windows" => version_major(&image.version) == 11,
                other => allowed_versions
                    .get(other)
                    .map(|versions| versions.contains(&image.version))
                    .unwrap_or(true),
            }
        };
        let images: Vec<&DeviceImage> = self
            .images
            .iter()
            .filter(|image| matches_platform(&image.platform) && is_visible(image))
            .collect();
        let devices: Vec<&VirtualDevice> = self
            .devices
            .iter()
            .filter(|device| matches_platform(&device.platform))
            .collect();
        let jobs: Vec<&DownloadJob> = self
            .job_order
            .iter()
            .rev()
            .filter_map(|id| self.jobs.get(id))
            .filter(|job| matches_platform(&job.platform))
            .collect();
        let platforms: Vec<Value> = PLATFORMS
            .iter()
            .map(|(id, label, note)| json!({ "id": id, "label": label, "note": note }))
            .collect();

        json!({
            "success": true,
            "engine": "VirtualDeviceManager/rust-v1",
            "platform": if platform.is_empty() { "all" } else { platform },
            "platforms": platforms,
            "host_arch": std::env::consts::ARCH,
            "host_abi": host_abi(),
            "storage": self.storage.to_string_lossy(),
            "catalog_url": self.catalog_url,
            "max_download_bytes": self.max_download_bytes,
            "download_timeout_secs": self.download_timeout_secs,
            "allowed_hosts": self.allowed_hosts,
            "catalog_sources": {
                "android": ANDROID_CATALOG_URLS,
                "android_feed_count": ANDROID_CATALOG_URLS.len(),
                "curated_versions": CURATED_PLATFORM_VERSIONS,
                "registry": self.catalog_url,
                "fetched": self.catalog_fetched_at.is_some()
            },
            "needs_cmdline_tools": false,
            "images": images,
            "devices": devices,
            "jobs": jobs
        })
    }
}

fn now_secs() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs()
}

fn safe_token(value: &str) -> String {
    let cleaned: String = value
        .chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() || c == '_' || c == '-' || c == '.' {
                c
            } else {
                '_'
            }
        })
        .collect();
    let cleaned = cleaned.trim_matches(|c| c == '.' || c == '_' || c == '-');
    if cleaned.is_empty() {
        "unnamed".to_string()
    } else {
        cleaned.to_string()
    }
}

fn android_os_version(api: &str) -> String {
    let api = api.trim().trim_start_matches("android-");
    match api {
        "36" => "Android 16".to_string(),
        "35" => "Android 15".to_string(),
        "34" => "Android 14".to_string(),
        "33" => "Android 13".to_string(),
        "32" => "Android 12L".to_string(),
        "31" => "Android 12".to_string(),
        "30" => "Android 11".to_string(),
        "29" => "Android 10".to_string(),
        "28" => "Android 9".to_string(),
        "27" => "Android 8.1".to_string(),
        "26" => "Android 8".to_string(),
        "25" => "Android 7.1".to_string(),
        "24" => "Android 7".to_string(),
        "23" => "Android 6".to_string(),
        "22" => "Android 5.1".to_string(),
        "21" => "Android 5".to_string(),
        "" => "Unknown".to_string(),
        value => format!("API {}", value),
    }
}

fn android_image_parts(name: &str) -> Option<(String, String, String)> {
    let mut parts = name.split(';');
    if parts.next()? != "system-images" {
        return None;
    }
    let target = parts.next()?.trim().to_string();
    let tag = parts.next()?.trim().to_string();
    let abi = parts.next()?.trim().to_string();
    if parts.next().is_some() || target.is_empty() || tag.is_empty() || abi.is_empty() {
        return None;
    }
    Some((target, tag, abi))
}

fn android_avd_home() -> Result<PathBuf, String> {
    if let Ok(value) = std::env::var("ANDROID_AVD_HOME") {
        let root = PathBuf::from(value);
        std::fs::create_dir_all(&root)
            .map_err(|error| format!("Cannot create ANDROID_AVD_HOME: {}", error))?;
        return Ok(root);
    }
    if let Ok(exe) = std::env::current_exe() {
        if let Some(root) = exe
            .parent()
            .and_then(|debug| debug.parent())
            .and_then(|target| target.parent())
            .map(|sdk| sdk.join("virtual-devices").join("android-avd"))
        {
            std::fs::create_dir_all(&root).map_err(|error| error.to_string())?;
            return Ok(root);
        }
    }
    let home = std::env::var_os("USERPROFILE")
        .or_else(|| std::env::var_os("HOME"))
        .ok_or_else(|| "Could not determine the Android AVD home directory.".to_string())?;
    let root = PathBuf::from(home).join(".android").join("avd");
    std::fs::create_dir_all(&root).map_err(|error| error.to_string())?;
    Ok(root)
}

fn flatten_android_system_image_dir(target_dir: &Path, abi: &str) -> Result<(), String> {
    let nested = target_dir.join(abi);
    if !nested.is_dir() || !nested.join("system.img").is_file() {
        return Ok(());
    }
    for entry in std::fs::read_dir(&nested).map_err(|error| error.to_string())? {
        let entry = entry.map_err(|error| error.to_string())?;
        let target = target_dir.join(entry.file_name());
        if target.is_dir() {
            std::fs::remove_dir_all(&target).map_err(|error| error.to_string())?;
        } else if target.exists() {
            std::fs::remove_file(&target).map_err(|error| error.to_string())?;
        }
        std::fs::rename(entry.path(), &target).map_err(|error| error.to_string())?;
    }
    let _ = std::fs::remove_dir(&nested);
    Ok(())
}

fn extract_android_system_image(source: &Path, target_dir: &Path, abi: &str) -> Result<(), String> {
    flatten_android_system_image_dir(target_dir, abi)?;
    if target_dir.join("source.properties").is_file() && target_dir.join("system.img").is_file() {
        return Ok(());
    }
    std::fs::create_dir_all(target_dir).map_err(|error| error.to_string())?;
    let file = File::open(source).map_err(|error| error.to_string())?;
    let mut archive = zip::ZipArchive::new(file).map_err(|error| error.to_string())?;
    for index in 0..archive.len() {
        let mut entry = archive.by_index(index).map_err(|error| error.to_string())?;
        let name = entry.name().replace('\\', "/");
        let mut relative = Path::new(&name)
            .components()
            .filter_map(|component| match component {
                Component::Normal(value) => Some(value),
                _ => None,
            })
            .collect::<PathBuf>();
        let first = relative
            .components()
            .next()
            .and_then(|component| component.as_os_str().to_str());
        if first == Some(abi) {
            relative = relative.components().skip(1).collect::<PathBuf>();
        }
        if relative.as_os_str().is_empty() {
            continue;
        }
        let target = target_dir.join(relative);
        if entry.is_dir() {
            std::fs::create_dir_all(&target).map_err(|error| error.to_string())?;
            continue;
        }
        if let Some(parent) = target.parent() {
            std::fs::create_dir_all(parent).map_err(|error| error.to_string())?;
        }
        let mut writer = File::create(&target).map_err(|error| error.to_string())?;
        io::copy(&mut entry, &mut writer).map_err(|error| error.to_string())?;
    }
    flatten_android_system_image_dir(target_dir, abi)?;
    Ok(())
}

fn write_android_avd_files(
    avd_root: &Path,
    avd_name: &str,
    display_name: &str,
    width: u32,
    height: u32,
    target: &str,
    tag: &str,
    abi: &str,
) -> Result<(), String> {
    let avd_dir = avd_root.join(format!("{}.avd", avd_name));
    std::fs::create_dir_all(&avd_dir).map_err(|error| error.to_string())?;
    let display_name = display_name
        .lines()
        .next()
        .unwrap_or("Lumex Android Device")
        .trim();
    let display_name = if display_name.is_empty() {
        "Lumex Android Device"
    } else {
        display_name
    };
    let width = if width == 0 { 393 } else { width };
    let height = if height == 0 { 851 } else { height };
    let image_sysdir = Path::new("system-images")
        .join(target)
        .join(tag)
        .join(abi)
        .to_string_lossy()
        .to_string();
    let separator = std::path::MAIN_SEPARATOR;
    let config = format!(
        "AvdId={avd_name}\nPlayStore.enabled=false\nabi.type={abi}\navd.ini.displayname={display_name}\navd.ini.encoding=UTF-8\ndisk.dataPartition.size=2G\nfastboot.forceColdBoot=no\nfastboot.forceFastBoot=yes\nhw.accelerometer=yes\nhw.audioInput=yes\nhw.battery=yes\nhw.camera.back=emulated\nhw.camera.front=emulated\nhw.cpu.arch={abi}\nhw.cpu.ncore=4\nhw.dPad=no\nhw.gps=yes\nhw.gpu.enabled=yes\nhw.gpu.mode=swiftshader\nhw.initialOrientation=portrait\nhw.keyboard=yes\nhw.lcd.density=420\nhw.lcd.height={height}\nhw.lcd.width={width}\nhw.mainKeys=no\nhw.ramSize=2048\nhw.sdCard=yes\nhw.trackBall=no\nimage.sysdir.1={image_sysdir}\nruntime.network.latency=none\nruntime.network.speed=full\nsdcard.size=512M\nshowDeviceFrame=no\nskin.dynamic=yes\ntag.display={tag}\ntag.id={tag}\ntarget={target}\nvm.heapSize=256\n"
    );
    std::fs::write(avd_dir.join("config.ini"), config).map_err(|error| error.to_string())?;
    let ini = format!(
        "avd.ini.encoding=UTF-8\npath={}\npath.rel=avd{separator}{avd_name}.avd\ntarget={target}\n",
        avd_dir.display()
    );
    std::fs::write(avd_root.join(format!("{}.ini", avd_name)), ini)
        .map_err(|error| error.to_string())?;
    Ok(())
}

fn host_abi() -> &'static str {
    match std::env::consts::ARCH {
        "x86_64" | "amd64" => "x86_64",
        "aarch64" | "arm64" => "arm64-v8a",
        "x86" | "i686" => "x86",
        "arm" => "armeabi-v7a",
        other => other,
    }
}

fn version_major(value: &str) -> i64 {
    value
        .trim()
        .split(|character: char| !character.is_ascii_digit())
        .find(|part| !part.is_empty())
        .and_then(|part| part.parse::<i64>().ok())
        .unwrap_or(0)
}

fn android_api_number(value: &str) -> i64 {
    version_major(value.trim().trim_start_matches("android-"))
}

fn image_matches_host(image: &DeviceImage) -> bool {
    let arch = image.arch.trim().to_ascii_lowercase();
    if image.path.is_some()
        || arch.is_empty()
        || matches!(arch.as_str(), "all" | "any" | "universal")
    {
        return true;
    }
    let host = host_abi();
    if image.platform == "android" {
        match host {
            "x86_64" => arch == "x86_64",
            "arm64-v8a" => arch == "arm64-v8a",
            "x86" => arch == "x86",
            "armeabi-v7a" => arch == "armeabi-v7a",
            _ => true,
        }
    } else {
        arch == host
    }
}

fn curated_catalog() -> Vec<DeviceImage> {
    let abi = host_abi();
    let mut images = Vec::new();
    for (platform, versions) in CURATED_PLATFORM_VERSIONS {
        for version in versions.iter() {
            let label = match platform {
                "ios" => format!("iOS {}", version),
                "macos" => format!("macOS {}", version),
                "windows" => "Windows 11".to_string(),
                "harmonyos" => format!("HarmonyOS {}", version),
                "linux" => format!("Linux {}", version),
                "embedded" => format!("Zephyr {}", version),
                _ => format!("{} {}", platform, version),
            };
            images.push(DeviceImage {
                id: format!("curated-{}-{}-{}", platform, safe_token(version), abi),
                platform: platform.to_string(),
                name: label.clone(),
                version: version.to_string(),
                arch: abi.to_string(),
                api_version: version.to_string(),
                os_version: label.clone(),
                source: "catalog".to_string(),
                path: None,
                url: None,
                sha256: None,
                size_bytes: None,
                note: Some(
                    "Version catalog entry. No legal public feed; import a licensed URL or local bundle to download."
                        .to_string(),
                ),
            });
        }
    }
    images
}

fn legacy_storage(storage: &Path) -> PathBuf {
    storage
        .parent()
        .unwrap_or(storage)
        .join("sdk-rust")
        .join("virtual-devices")
}

fn load_persisted(path: &Path) -> Option<PersistedState> {
    std::fs::read_to_string(path)
        .ok()
        .and_then(|content| serde_json::from_str(&content).ok())
}

fn merge_legacy_state(
    storage: &Path,
    persisted: &mut PersistedState,
    legacy: PersistedState,
) -> bool {
    let mut changed = false;
    for mut image in legacy.images {
        let Some(path) = image.path.clone() else {
            continue;
        };
        let Some(resolved) = resolve_stored_image(storage, &image.platform, &path) else {
            continue;
        };
        let Some(file_name) = resolved.file_name().map(|value| value.to_os_string()) else {
            continue;
        };
        let target_dir = storage.join("images").join(safe_token(&image.platform));
        if std::fs::create_dir_all(&target_dir).is_err() {
            continue;
        }
        let target = target_dir.join(file_name);
        if !target.exists()
            && std::fs::hard_link(&resolved, &target).is_err()
            && std::fs::copy(&resolved, &target).is_err()
        {
            continue;
        }
        let target_path = target.to_string_lossy().to_string();
        let size_bytes = std::fs::metadata(&target).ok().map(|meta| meta.len());
        if let Some(existing) = persisted.images.iter_mut().find(|item| item.id == image.id) {
            if existing.path.as_deref() != Some(target_path.as_str()) {
                existing.path = Some(target_path.clone());
                changed = true;
            }
            if existing.source != "downloaded" {
                existing.source = "downloaded".to_string();
                changed = true;
            }
            if existing.size_bytes != size_bytes {
                existing.size_bytes = size_bytes;
                changed = true;
            }
        } else {
            image.path = Some(target_path);
            image.source = "downloaded".to_string();
            image.size_bytes = size_bytes;
            persisted.images.push(image);
            changed = true;
        }
    }
    for mut device in legacy.devices {
        let image = persisted
            .images
            .iter()
            .find(|image| image.id == device.image_id);
        let image_path = image
            .and_then(|image| image.path.as_deref())
            .map(|path| path.to_string())
            .unwrap_or_else(|| device.image_path.clone());
        let api_version = image
            .map(|image| image.api_version.clone())
            .unwrap_or_else(|| device.api_version.clone());
        let os_version = image
            .map(|image| image.os_version.clone())
            .unwrap_or_else(|| device.os_version.clone());
        device.image_path = image_path;
        if device.api_version.trim().is_empty() {
            device.api_version = api_version;
        }
        if device.os_version.trim().is_empty() {
            device.os_version = os_version;
        }
        if let Some(existing) = persisted
            .devices
            .iter_mut()
            .find(|item| item.id == device.id)
        {
            if existing.image_path != device.image_path {
                existing.image_path = device.image_path;
                changed = true;
            }
            if existing.api_version.trim().is_empty() {
                existing.api_version = device.api_version;
                changed = true;
            }
            if existing.os_version.trim().is_empty() {
                existing.os_version = device.os_version;
                changed = true;
            }
            if !existing.active && device.active {
                existing.active = true;
                changed = true;
            }
        } else {
            persisted.devices.push(device);
            changed = true;
        }
    }
    changed
}

fn normalize_stored_path(path: &str) -> PathBuf {
    let trimmed = path.trim();
    PathBuf::from(trimmed.strip_prefix("\\\\?\\").unwrap_or(trimmed))
}

fn resolve_stored_image(storage: &Path, platform: &str, path: &str) -> Option<PathBuf> {
    let direct = normalize_stored_path(path);
    if direct.exists() {
        return Some(direct.to_path_buf());
    }
    let file_name = direct.file_name()?;
    let root = storage.parent().unwrap_or(storage);
    let candidates = [
        storage
            .join("images")
            .join(safe_token(platform))
            .join(file_name),
        storage
            .join("sdk-rust")
            .join("virtual-devices")
            .join("images")
            .join(safe_token(platform))
            .join(file_name),
        root.join("sdk-rust")
            .join("virtual-devices")
            .join("images")
            .join(safe_token(platform))
            .join(file_name),
        root.join("virtual-devices")
            .join("images")
            .join(safe_token(platform))
            .join(file_name),
    ];
    candidates.into_iter().find(|candidate| candidate.is_file())
}

fn valid_token(value: &str) -> bool {
    let value = value.trim();
    !value.is_empty()
        && value.len() <= 80
        && value.chars().all(|c| {
            c.is_ascii_alphanumeric()
                || c == '_'
                || c == '-'
                || c == '.'
                || c == ' '
                || c == '+'
                || c == ';'
        })
        && !value.contains("..")
}

fn valid_platform(value: &str) -> bool {
    PLATFORMS.iter().any(|(id, _, _)| *id == value)
}

fn device_os(platform: &str) -> String {
    match platform {
        "ios" => "ios",
        "harmonyos" => "harmony",
        "embedded" => "embedded",
        value => value,
    }
    .to_string()
}

fn device_category(platform: &str, profile: &str) -> String {
    let profile = profile.to_ascii_lowercase();
    if ["phone", "tablet", "desktop", "web", "embedded"]
        .iter()
        .any(|value| profile.contains(value))
    {
        for value in ["phone", "tablet", "desktop", "web", "embedded"] {
            if profile.contains(value) {
                return value.to_string();
            }
        }
    }
    match platform {
        "windows" | "macos" | "linux" => "desktop",
        "embedded" => "embedded",
        _ => "phone",
    }
    .to_string()
}

fn default_viewport(platform: &str, category: &str) -> (u32, u32) {
    match (category, platform) {
        ("tablet", "ios") => (1366, 1024),
        ("tablet", _) => (1280, 800),
        ("desktop", _) => (1440, 900),
        ("web", _) => (1440, 900),
        ("embedded", _) => (480, 320),
        ("phone", _) => (393, 851),
        _ => (393, 851),
    }
}

fn valid_sha256(value: &str) -> bool {
    value.is_empty() || (value.len() == 64 && value.chars().all(|c| c.is_ascii_hexdigit()))
}

async fn update_job(state: &SharedState, id: &str, update: impl FnOnce(&mut DownloadJob)) {
    let mut state = state.lock().await;
    if let Some(job) = state.jobs.get_mut(id) {
        update(job);
    }
}

fn job_log(job: &mut DownloadJob, line: impl Into<String>) {
    job.log.push(line.into());
    if job.log.len() > 24 {
        job.log.remove(0);
    }
}

pub async fn status_handler(
    Extension(state): Extension<SharedState>,
    Json(req): Json<PlatformRequest>,
) -> Json<Value> {
    let state = state.lock().await;
    Json(state.summary(&req.platform))
}

fn xml_attr(element: &BytesStart<'_>, key: &str) -> String {
    element
        .attributes()
        .filter_map(|attribute| attribute.ok())
        .find(|attribute| attribute.key.as_ref() == key.as_bytes())
        .map(|attribute| attribute.unescape_value().unwrap_or_default().into_owned())
        .unwrap_or_default()
}

async fn fetch_android_feed(
    client: &reqwest::Client,
    feed_url: &str,
) -> Result<Vec<DeviceImage>, String> {
    let response = client
        .get(feed_url)
        .send()
        .await
        .map_err(|error| error.to_string())?;
    if !response.status().is_success() {
        return Err(format!("HTTP {}", response.status()));
    }
    let xml = response.text().await.map_err(|error| error.to_string())?;
    let base = Url::parse(feed_url).map_err(|error| error.to_string())?;
    let mut reader = Reader::from_str(&xml);
    reader.trim_text(true);
    let mut images = Vec::new();
    let mut path = String::new();
    let mut url = String::new();
    let mut size_bytes = None;
    let mut in_package = false;
    let mut in_archive = false;

    loop {
        match reader.read_event() {
            Ok(Event::Start(element)) => match element.name().as_ref() {
                b"remotePackage" => {
                    path = xml_attr(&element, "path");
                    in_package = path.starts_with("system-images;");
                    url.clear();
                    size_bytes = None;
                }
                b"complete" if in_package => in_archive = true,
                b"url" if in_package && in_archive => {
                    if let Ok(text) = reader.read_text(element.name()) {
                        url = text.into_owned();
                    }
                }
                b"size" if in_package && in_archive => {
                    if let Ok(text) = reader.read_text(element.name()) {
                        size_bytes = text.trim().parse::<u64>().ok();
                    }
                }
                _ => {}
            },
            Ok(Event::End(element)) => match element.name().as_ref() {
                b"complete" => in_archive = false,
                b"remotePackage" => {
                    if in_package && !url.is_empty() {
                        let parts: Vec<&str> = path.split(';').collect();
                        let api = parts
                            .get(1)
                            .map(|value| value.trim_start_matches("android-"))
                            .unwrap_or("");
                        if parts.len() >= 4 && valid_token(&path) && android_api_number(api) >= 31 {
                            if let Ok(absolute) = base.join(&url) {
                                images.push(DeviceImage {
                                    id: format!("android-repo-{}", safe_token(&path)),
                                    platform: "android".to_string(),
                                    name: path.clone(),
                                    version: api.to_string(),
                                    arch: parts[3].to_string(),
                                    api_version: api.to_string(),
                                    os_version: android_os_version(api),
                                    source: "remote".to_string(),
                                    path: None,
                                    url: Some(absolute.to_string()),
                                    sha256: None,
                                    size_bytes,
                                    note: Some(format!(
                                        "Google system image · {} · {}. Host ABI: {}. License terms apply.",
                                        parts[2], parts[3], host_abi()
                                    )),
                                });
                            }
                        }
                    }
                    in_package = false;
                    path.clear();
                    url.clear();
                    size_bytes = None;
                }
                _ => {}
            },
            Ok(Event::Eof) => break,
            Err(error) => return Err(format!("Parse error: {}", error)),
            _ => {}
        }
    }
    Ok(images)
}

async fn fetch_android_catalog(
    client: &reqwest::Client,
) -> (Vec<DeviceImage>, Vec<String>, Vec<String>) {
    let mut images = Vec::new();
    let mut errors = Vec::new();
    let mut sources = Vec::new();
    for feed_url in ANDROID_CATALOG_URLS {
        match fetch_android_feed(client, feed_url).await {
            Ok(mut feed_images) => {
                sources.push(format!("android: {}", feed_url));
                images.append(&mut feed_images);
            }
            Err(error) => errors.push(format!("Android feed {}: {}", feed_url, error)),
        }
    }
    (images, errors, sources)
}

async fn fetch_registry_catalog(
    client: &reqwest::Client,
    url: &str,
) -> Result<Vec<DeviceImage>, String> {
    let response = client
        .get(url)
        .send()
        .await
        .map_err(|error| error.to_string())?;
    if !response.status().is_success() {
        return Err(format!("Registry HTTP {}", response.status()));
    }
    let payload: Value = response.json().await.map_err(|error| error.to_string())?;
    let entries = payload
        .get("images")
        .and_then(Value::as_array)
        .cloned()
        .or_else(|| payload.as_array().cloned())
        .unwrap_or_default();
    let mut images = Vec::new();
    for entry in entries {
        if let Ok(image) = serde_json::from_value::<DeviceImage>(entry) {
            images.push(image);
        }
    }
    Ok(images)
}

pub async fn refresh_catalog_handler(
    Extension(state): Extension<SharedState>,
    Json(req): Json<Value>,
) -> Json<Value> {
    let force = req.get("force").and_then(Value::as_bool).unwrap_or(false);
    let snapshot = {
        let state = state.lock().await;
        (
            state.catalog_url.clone(),
            state.download_timeout_secs,
            state.catalog_fetched_at,
        )
    };
    if !force {
        if let Some(fetched) = snapshot.2 {
            if fetched.elapsed() < Duration::from_secs(CATALOG_TTL_SECS) {
                let state = state.lock().await;
                return Json(json!({
                    "success": true,
                    "cached": true,
                    "added": 0,
                    "skipped": 0,
                    "summary": state.summary("all")
                }));
            }
        }
    }

    let client = match reqwest::Client::builder()
        .timeout(Duration::from_secs(snapshot.1))
        .build()
    {
        Ok(client) => client,
        Err(error) => return Json(json!({ "success": false, "error": error.to_string() })),
    };

    let mut entries = Vec::new();
    let mut sources = Vec::new();
    let mut errors = Vec::new();
    let (android_images, android_errors, android_sources) = fetch_android_catalog(&client).await;
    sources.extend(android_sources);
    errors.extend(android_errors);
    entries.extend(android_images);
    entries.extend(curated_catalog());
    if let Some(url) = snapshot.0.as_deref() {
        match fetch_registry_catalog(&client, url).await {
            Ok(images) => {
                sources.push(format!("registry: {}", url));
                entries.extend(images);
            }
            Err(error) => errors.push(format!("Registry: {}", error)),
        }
    }

    let had_entries = !entries.is_empty();
    let mut added = 0usize;
    let mut skipped = 0usize;
    {
        let mut state = state.lock().await;
        for mut image in entries {
            if image.api_version.trim().is_empty() {
                image.api_version = image.version.clone();
            }
            if image.os_version.trim().is_empty() {
                image.os_version = if image.platform == "android" {
                    android_os_version(&image.version)
                } else if image.version.trim().is_empty() {
                    "Unknown".to_string()
                } else {
                    image.version.clone()
                };
            }
            let has_download_url = image
                .url
                .as_deref()
                .map(|url| !url.is_empty())
                .unwrap_or(false);
            if !valid_platform(&image.platform)
                || !valid_token(&image.name)
                || !(image.source == "catalog" || has_download_url)
                || state.images.iter().any(|existing| existing.id == image.id)
            {
                skipped += 1;
                continue;
            }
            state.images.push(image);
            added += 1;
        }
        if had_entries {
            state.catalog_fetched_at = Some(Instant::now());
        }
        if added > 0 {
            if let Err(error) = state.persist() {
                return Json(json!({ "success": false, "error": error }));
            }
        }
        Json(json!({
            "success": true,
            "cached": false,
            "added": added,
            "skipped": skipped,
            "sources": sources,
            "errors": errors,
            "summary": state.summary("all")
        }))
    }
}

pub async fn register_image_handler(
    Extension(state): Extension<SharedState>,
    Json(req): Json<RegisterRequest>,
) -> Json<Value> {
    if !valid_platform(&req.platform) {
        return Json(json!({ "success": false, "error": "Unsupported platform" }));
    }
    if !valid_token(&req.name) {
        return Json(
            json!({ "success": false, "error": "Image name must be 1-80 safe characters" }),
        );
    }
    if !valid_sha256(&req.sha256) {
        return Json(json!({ "success": false, "error": "sha256 must be 64 hex characters" }));
    }
    let path = req.path.trim();
    let url = req.url.trim();
    if path.is_empty() && url.is_empty() {
        return Json(
            json!({ "success": false, "error": "Provide a local bundle path or a download URL" }),
        );
    }
    if !path.is_empty() && !Path::new(path).exists() {
        return Json(json!({ "success": false, "error": "Local bundle path does not exist" }));
    }
    let mut state = state.lock().await;
    if !url.is_empty() {
        if let Err(error) = state.validate_url(url) {
            return Json(json!({ "success": false, "error": error }));
        }
    }
    let version = if req.version.trim().is_empty() {
        "custom".to_string()
    } else {
        safe_token(&req.version)
    };
    let image = DeviceImage {
        id: uuid::Uuid::new_v4().to_string(),
        platform: req.platform.clone(),
        name: req.name.trim().to_string(),
        version: version.clone(),
        arch: if req.arch.trim().is_empty() {
            "universal".to_string()
        } else {
            safe_token(&req.arch)
        },
        source: if path.is_empty() {
            "remote".to_string()
        } else {
            "bundled".to_string()
        },
        path: if path.is_empty() {
            None
        } else {
            Some(Path::new(path).to_string_lossy().to_string())
        },
        url: if url.is_empty() {
            None
        } else {
            Some(url.to_string())
        },
        sha256: if req.sha256.trim().is_empty() {
            None
        } else {
            Some(req.sha256.trim().to_ascii_lowercase())
        },
        size_bytes: None,
        api_version: version.clone(),
        os_version: if req.platform == "android" {
            android_os_version(&version)
        } else if version == "custom" {
            "Unknown".to_string()
        } else {
            version.clone()
        },
        note: if req.note.trim().is_empty() {
            None
        } else {
            Some(req.note.trim().to_string())
        },
    };
    state.images.push(image.clone());
    if let Err(error) = state.persist() {
        state.images.pop();
        return Json(json!({ "success": false, "error": error }));
    }
    Json(json!({ "success": true, "image": image, "summary": state.summary(&req.platform) }))
}

pub async fn install_image_handler(
    Extension(state): Extension<SharedState>,
    Json(req): Json<InstallRequest>,
) -> Json<Value> {
    if !valid_sha256(&req.sha256) {
        return Json(json!({ "success": false, "error": "sha256 must be 64 hex characters" }));
    }
    let shared = Arc::clone(&state);

    let (job, summary) = {
        let mut state = state.lock().await;
        let mut image = if req.id.is_empty() {
            if !valid_platform(&req.platform) || !valid_token(&req.name) {
                return Json(
                    json!({ "success": false, "error": "Provide a valid platform and image name" }),
                );
            }
            let url = req.url.trim();
            if url.is_empty() {
                return Json(json!({ "success": false, "error": "Provide a download URL" }));
            }
            let install_version = if req.version.trim().is_empty() {
                "custom".to_string()
            } else {
                safe_token(&req.version)
            };
            DeviceImage {
                id: uuid::Uuid::new_v4().to_string(),
                platform: req.platform.clone(),
                name: req.name.trim().to_string(),
                version: install_version.clone(),
                arch: if req.arch.trim().is_empty() {
                    "universal".to_string()
                } else {
                    safe_token(&req.arch)
                },
                source: "remote".to_string(),
                path: None,
                url: Some(url.to_string()),
                sha256: if req.sha256.trim().is_empty() {
                    None
                } else {
                    Some(req.sha256.trim().to_ascii_lowercase())
                },
                size_bytes: None,
                api_version: install_version.clone(),
                os_version: if req.platform == "android" {
                    android_os_version(&install_version)
                } else if install_version == "custom" {
                    "Unknown".to_string()
                } else {
                    install_version.clone()
                },
                note: if req.note.trim().is_empty() {
                    None
                } else {
                    Some(req.note.trim().to_string())
                },
            }
        } else {
            match state.images.iter().find(|item| item.id == req.id).cloned() {
                Some(image) => image,
                None => return Json(json!({ "success": false, "error": "Image not found" })),
            }
        };

        if image.path.is_some() && Path::new(image.path.as_deref().unwrap_or("")).exists() {
            return Json(
                json!({ "success": false, "error": "Image is already installed locally" }),
            );
        }
        let url = if req.url.trim().is_empty() {
            image.url.clone().unwrap_or_default()
        } else {
            req.url.trim().to_string()
        };
        if url.trim().is_empty() && image.source == "catalog" {
            return Json(json!({
                "success": false,
                "error": "This version entry needs a licensed Apple/Microsoft/Huawei/distro URL or a local bundle."
            }));
        }
        let url = match state.validate_url(&url) {
            Ok(url) => url,
            Err(error) => return Json(json!({ "success": false, "error": error })),
        };
        let sha256 = if req.sha256.trim().is_empty() {
            image.sha256.clone()
        } else {
            Some(req.sha256.trim().to_ascii_lowercase())
        };
        image.url = Some(url.to_string());
        image.sha256 = sha256.clone();
        if !state.images.iter().any(|item| item.id == image.id) {
            state.images.push(image.clone());
        }
        if let Err(error) = state.persist() {
            return Json(json!({ "success": false, "error": error }));
        }

        let job_id = uuid::Uuid::new_v4().to_string();
        let job = DownloadJob {
            id: job_id.clone(),
            image_id: image.id.clone(),
            platform: image.platform.clone(),
            name: image.name.clone(),
            status: "queued".to_string(),
            received_bytes: 0,
            total_bytes: None,
            progress: 0.0,
            error: None,
            log: vec![format!("Queued download for {}", image.name)],
            started_at: now_secs(),
            finished_at: None,
        };
        state.jobs.insert(job_id.clone(), job);
        state.job_order.push(job_id.clone());
        let flag = Arc::new(AtomicBool::new(false));
        state.cancel_flags.insert(job_id.clone(), flag.clone());

        let target = state.image_dir(&image.platform).join(format!(
            "{}-{}.img",
            safe_token(&image.name),
            safe_token(&image.version)
        ));
        let max_bytes = state.max_download_bytes;
        let timeout_secs = state.download_timeout_secs;
        let storage = state.storage.clone();

        let task_state = shared.clone();
        let task_job = job_id.clone();
        let task_image = image.id.clone();
        let handle = tokio::spawn(async move {
            let temp = target.with_extension("download");
            let mut result: Result<(), String> = Ok(());

            if let Some(parent) = target.parent() {
                if let Err(error) = tokio::fs::create_dir_all(parent).await {
                    result = Err(format!("Cannot create image directory: {}", error));
                }
            }
            if result.is_ok() {
                let client = match reqwest::Client::builder()
                    .timeout(Duration::from_secs(timeout_secs))
                    .build()
                {
                    Ok(client) => Some(client),
                    Err(error) => {
                        result = Err(format!("Cannot create HTTP client: {}", error));
                        None
                    }
                };
                if result.is_ok() {
                    if let Some(client) = client {
                        match client.get(url.clone()).send().await {
                            Ok(response) => {
                                if !response.status().is_success() {
                                    result = Err(format!("Download HTTP {}", response.status()));
                                } else {
                                    let total = response.content_length();
                                    if let Some(length) = total {
                                        if length > max_bytes {
                                            result = Err(format!(
                                                "Artifact is {} bytes, exceeding the {} byte limit",
                                                length, max_bytes
                                            ));
                                        }
                                    }
                                    if result.is_ok() {
                                        match tokio::fs::File::create(&temp).await {
                                            Ok(mut file) => {
                                                let mut stream = response.bytes_stream();
                                                let mut received = 0u64;
                                                while let Some(chunk) = stream.next().await {
                                                    if flag.load(Ordering::Relaxed) {
                                                        result =
                                                            Err("Download cancelled".to_string());
                                                        break;
                                                    }
                                                    match chunk {
                                                        Ok(bytes) => {
                                                            received += bytes.len() as u64;
                                                            if received > max_bytes {
                                                                result = Err(format!(
                                                                "Artifact exceeded the {} byte limit",
                                                                max_bytes
                                                            ));
                                                                break;
                                                            }
                                                            if let Err(error) =
                                                                file.write_all(&bytes).await
                                                            {
                                                                result = Err(format!(
                                                                    "Write failed: {}",
                                                                    error
                                                                ));
                                                                break;
                                                            }
                                                            let percent = match total {
                                                                Some(length) if length > 0 => {
                                                                    (received as f64
                                                                        / length as f64)
                                                                        * 100.0
                                                                }
                                                                _ => 0.0,
                                                            };
                                                            update_job(
                                                                &task_state,
                                                                &task_job,
                                                                |job| {
                                                                    job.status =
                                                                        "downloading".to_string();
                                                                    job.received_bytes = received;
                                                                    job.total_bytes = total;
                                                                    job.progress =
                                                                        percent.min(100.0);
                                                                },
                                                            )
                                                            .await;
                                                        }
                                                        Err(error) => {
                                                            result = Err(format!(
                                                                "Stream error: {}",
                                                                error
                                                            ));
                                                            break;
                                                        }
                                                    }
                                                }
                                                if result.is_ok() {
                                                    if let Err(error) = file.flush().await {
                                                        result =
                                                            Err(format!("Flush failed: {}", error));
                                                    }
                                                }
                                            }
                                            Err(error) => {
                                                result = Err(format!(
                                                    "Cannot create output file: {}",
                                                    error
                                                ));
                                            }
                                        }
                                    }
                                }
                            }
                            Err(error) => {
                                result = Err(format!("Download request failed: {}", error))
                            }
                        }
                    }
                }
            }

            if result.is_ok() {
                if let Some(expected) = sha256.as_deref() {
                    match tokio::fs::read(&temp).await {
                        Ok(bytes) => {
                            let mut hasher = Sha256::new();
                            hasher.update(&bytes);
                            let actual = format!("{:x}", hasher.finalize());
                            if actual != expected {
                                result = Err(format!(
                                    "Checksum mismatch: expected {}, got {}",
                                    expected, actual
                                ));
                            }
                        }
                        Err(error) => result = Err(format!("Cannot verify artifact: {}", error)),
                    }
                }
            }

            if result.is_ok() {
                if let Err(error) = tokio::fs::rename(&temp, &target).await {
                    result = Err(format!("Cannot finalize artifact: {}", error));
                }
            }
            if result.is_err() {
                let _ = tokio::fs::remove_file(&temp).await;
            }

            let final_path = if result.is_ok() {
                Some(target.to_string_lossy().to_string())
            } else {
                None
            };
            let mut state = task_state.lock().await;
            state.cancel_flags.remove(&task_job);
            state.handles.remove(&task_job);
            if let (Some(path), Some(image)) = (
                final_path,
                state.images.iter_mut().find(|item| item.id == task_image),
            ) {
                image.path = Some(path);
                image.source = "downloaded".to_string();
                image.size_bytes = tokio::fs::metadata(&target)
                    .await
                    .ok()
                    .map(|meta| meta.len());
                let _ = state.persist();
            }
            let storage_note = format!("Artifacts stored under {}", storage.to_string_lossy());
            if let Some(job) = state.jobs.get_mut(&task_job) {
                match &result {
                    Ok(()) => {
                        job.status = "complete".to_string();
                        job.progress = 100.0;
                        job.total_bytes = Some(job.received_bytes.max(1));
                        job_log(job, "Download complete");
                    }
                    Err(error) => {
                        job.status = "failed".to_string();
                        job.error = Some(error.clone());
                        job_log(job, format!("Failed: {}", error));
                    }
                }
                job_log(job, storage_note);
                job.finished_at = Some(now_secs());
            }
        });
        state.handles.insert(job_id.clone(), handle);
        let job = state.jobs.get(&job_id).cloned().unwrap();
        let summary = state.summary(&image.platform);
        (job, summary)
    };
    Json(json!({
        "success": true,
        "job": job,
        "message": "Download started. Poll /api/vdevices/job for progress.",
        "summary": summary
    }))
}

pub async fn job_handler(
    Extension(state): Extension<SharedState>,
    Json(req): Json<JobRequest>,
) -> Json<Value> {
    let state = state.lock().await;
    if req.id.is_empty() {
        let jobs: Vec<&DownloadJob> = state
            .job_order
            .iter()
            .rev()
            .filter_map(|id| state.jobs.get(id))
            .collect();
        return Json(json!({ "success": true, "jobs": jobs }));
    }
    match state.jobs.get(&req.id) {
        Some(job) => Json(json!({ "success": true, "job": job })),
        None => Json(json!({ "success": false, "error": "Job not found" })),
    }
}

pub async fn cancel_job_handler(
    Extension(state): Extension<SharedState>,
    Json(req): Json<JobRequest>,
) -> Json<Value> {
    let mut state = state.lock().await;
    let flag = match state.cancel_flags.get(&req.id).cloned() {
        Some(flag) => flag,
        None => return Json(json!({ "success": false, "error": "Active job not found" })),
    };
    flag.store(true, Ordering::Relaxed);
    if let Some(job) = state.jobs.get_mut(&req.id) {
        job.status = "cancelling".to_string();
        job_log(job, "Cancellation requested");
    }
    Json(json!({ "success": true }))
}

pub async fn create_device_handler(
    Extension(state): Extension<SharedState>,
    Json(req): Json<CreateDeviceRequest>,
) -> Json<Value> {
    if !valid_platform(&req.platform) || !valid_token(&req.name) {
        return Json(
            json!({ "success": false, "error": "Provide a valid platform and device name" }),
        );
    }
    let profile = if req.profile.trim().is_empty() {
        "phone".to_string()
    } else {
        safe_token(&req.profile)
    };
    let category = device_category(&req.platform, &profile);
    let os = device_os(&req.platform);
    let (default_width, default_height) = default_viewport(&req.platform, &category);
    let width = if req.width >= 80 && req.width <= 7680 {
        req.width
    } else {
        default_width
    };
    let height = if req.height >= 80 && req.height <= 4320 {
        req.height
    } else {
        default_height
    };
    let dpr = if req.dpr >= 0.5 && req.dpr <= 5.0 {
        req.dpr
    } else {
        1.0
    };
    let refresh_hz = if req.refresh_hz >= 30 && req.refresh_hz <= 360 {
        req.refresh_hz
    } else {
        60
    };

    let mut state = state.lock().await;
    if state
        .devices
        .iter()
        .any(|device| device.platform == req.platform && device.name == req.name)
    {
        return Json(
            json!({ "success": false, "error": "A device with this name already exists" }),
        );
    }
    let image = match state
        .images
        .iter()
        .find(|image| image.id == req.image_id)
        .cloned()
    {
        Some(image) if image.platform == req.platform => image,
        Some(_) => {
            return Json(json!({ "success": false, "error": "Image belongs to another platform" }))
        }
        None => return Json(json!({ "success": false, "error": "Image not found" })),
    };
    let image_path = match image.path.as_deref() {
        Some(path) if Path::new(path).exists() => path.to_string(),
        _ => {
            return Json(
                json!({ "success": false, "error": "Install or register the image before creating a device" }),
            )
        }
    };

    let device = VirtualDevice {
        id: uuid::Uuid::new_v4().to_string(),
        platform: req.platform.clone(),
        name: req.name.trim().to_string(),
        image_id: image.id.clone(),
        profile: profile.clone(),
        category: category.clone(),
        os: os.clone(),
        width,
        height,
        dpr,
        refresh_hz,
        image_name: image.name.clone(),
        image_path: image_path.clone(),
        api_version: image.api_version.clone(),
        os_version: image.os_version.clone(),
        active: true,
        created_at: now_secs(),
    };
    let descriptor = json!({
        "schema": "lumex-virtual-device/1",
        "id": device.id,
        "platform": device.platform,
        "name": device.name,
        "profile": device.profile,
        "category": device.category,
        "os": device.os,
        "viewport": { "width": width, "height": height, "dpr": dpr, "refreshHz": refresh_hz },
        "image": {
            "id": image.id,
            "name": image.name,
            "version": image.version,
            "arch": image.arch,
            "path": image_path
        },
        "note": "Licensed artifact reference; no operating system is generated by the SDK."
    });
    let file = state.device_file(&req.platform, &device.id);
    if let Some(parent) = file.parent() {
        if let Err(error) = std::fs::create_dir_all(parent) {
            return Json(json!({ "success": false, "error": error.to_string() }));
        }
    }
    if let Err(error) = std::fs::write(&file, serde_json::to_string_pretty(&descriptor).unwrap()) {
        return Json(json!({ "success": false, "error": error.to_string() }));
    }
    state.devices.push(device.clone());
    if let Err(error) = state.persist() {
        state.devices.pop();
        let _ = std::fs::remove_file(&file);
        return Json(json!({ "success": false, "error": error }));
    }
    Json(json!({ "success": true, "device": device, "summary": state.summary(&req.platform) }))
}

pub async fn delete_device_handler(
    Extension(state): Extension<SharedState>,
    Json(req): Json<DeleteDeviceRequest>,
) -> Json<Value> {
    let mut state = state.lock().await;
    let index = state
        .devices
        .iter()
        .position(|device| device.platform == req.platform && device.name == req.name);
    let index = match index {
        Some(index) => index,
        None => return Json(json!({ "success": false, "error": "Device not found" })),
    };
    let device = state.devices.remove(index);
    let _ = std::fs::remove_file(state.device_file(&req.platform, &device.id));
    if let Err(error) = state.persist() {
        state.devices.insert(index, device);
        return Json(json!({ "success": false, "error": error }));
    }
    Json(json!({ "success": true, "summary": state.summary(&req.platform) }))
}

pub async fn set_active_handler(
    Extension(state): Extension<SharedState>,
    Json(req): Json<SetActiveRequest>,
) -> Json<Value> {
    let mut state = state.lock().await;
    let index = match state
        .devices
        .iter()
        .position(|device| device.platform == req.platform && device.name == req.name)
    {
        Some(index) => index,
        None => return Json(json!({ "success": false, "error": "Device not found" })),
    };
    state.devices[index].active = req.active;
    if let Err(error) = state.persist() {
        state.devices[index].active = !req.active;
        return Json(json!({ "success": false, "error": error }));
    }
    Json(json!({
        "success": true,
        "name": state.devices[index].name.clone(),
        "active": state.devices[index].active,
        "summary": state.summary(&req.platform)
    }))
}

pub async fn remove_image_handler(
    Extension(state): Extension<SharedState>,
    Json(req): Json<RemoveImageRequest>,
) -> Json<Value> {
    let mut state = state.lock().await;
    let index = match state.images.iter().position(|image| image.id == req.id) {
        Some(index) => index,
        None => return Json(json!({ "success": false, "error": "Image not found" })),
    };
    if let Some(flag) = state.cancel_flags.get(&req.id).cloned() {
        flag.store(true, Ordering::Relaxed);
    }
    let image = state.images.remove(index);
    let devices: Vec<VirtualDevice> = state
        .devices
        .iter()
        .filter(|device| device.image_id == image.id)
        .cloned()
        .collect();
    state.devices.retain(|device| device.image_id != image.id);
    for device in &devices {
        let _ = std::fs::remove_file(state.device_file(&device.platform, &device.id));
    }
    if let Err(error) = state.persist() {
        state.images.insert(index, image);
        state.devices.extend(devices);
        return Json(json!({ "success": false, "error": error }));
    }
    Json(json!({ "success": true, "summary": state.summary(&image.platform) }))
}
