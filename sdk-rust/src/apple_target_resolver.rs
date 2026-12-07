use axum::{response::IntoResponse, Json};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum AppleTargetMode {
    LocalMacOs,
    ConnectedDeviceUsbOrWireless,
    CloudGitHubActions,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AppleExecutionPlan {
    pub mode: AppleTargetMode,
    pub reason: String,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(default)]
pub struct ApplePlanRequest {
    pub prefer_cloud_when_non_macos: bool,
    pub has_connected_device: bool,
}

impl Default for ApplePlanRequest {
    fn default() -> Self {
        Self {
            prefer_cloud_when_non_macos: false,
            has_connected_device: false,
        }
    }
}

pub fn host_is_macos() -> bool {
    cfg!(target_os = "macos")
}

pub fn resolve_apple_execution_plan(
    prefer_cloud_when_non_macos: bool,
    has_connected_device: bool,
) -> AppleExecutionPlan {
    if host_is_macos() {
        return AppleExecutionPlan {
            mode: AppleTargetMode::LocalMacOs,
            reason: "Host is macOS; using the local toolchain with Simulator or device."
                .to_string(),
        };
    }
    if has_connected_device && !prefer_cloud_when_non_macos {
        return AppleExecutionPlan {
            mode: AppleTargetMode::ConnectedDeviceUsbOrWireless,
            reason: "Host is not macOS and a device is connected; using USB or wireless path."
                .to_string(),
        };
    }
    AppleExecutionPlan {
        mode: AppleTargetMode::CloudGitHubActions,
        reason: "Host is not macOS; using the GitHub Actions cloud build path.".to_string(),
    }
}

pub async fn plan_handler(Json(req): Json<ApplePlanRequest>) -> impl IntoResponse {
    Json(resolve_apple_execution_plan(
        req.prefer_cloud_when_non_macos,
        req.has_connected_device,
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn resolves_local_macos_first() {
        let plan = resolve_apple_execution_plan(false, true);
        if host_is_macos() {
            assert_eq!(plan.mode, AppleTargetMode::LocalMacOs);
        } else {
            assert_eq!(plan.mode, AppleTargetMode::ConnectedDeviceUsbOrWireless);
        }
    }

    #[test]
    fn cloud_preference_wins_on_non_macos() {
        let plan = resolve_apple_execution_plan(true, true);
        if host_is_macos() {
            assert_eq!(plan.mode, AppleTargetMode::LocalMacOs);
        } else {
            assert_eq!(plan.mode, AppleTargetMode::CloudGitHubActions);
        }
    }
}
