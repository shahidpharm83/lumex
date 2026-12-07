use axum::{response::IntoResponse, Json};
use serde::{Deserialize, Serialize};
use std::{
    io::{Read, Write},
    net::{SocketAddr, TcpStream},
    time::Duration,
};

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct VncEndpointProbe {
    pub host: String,
    pub port: u16,
    pub timeout_ms: u64,
}

impl Default for VncEndpointProbe {
    fn default() -> Self {
        Self {
            host: "127.0.0.1".to_string(),
            port: 5901,
            timeout_ms: 2000,
        }
    }
}

#[derive(Debug, Clone, Serialize)]
pub struct VncProbeReport {
    pub address: String,
    pub banner: String,
    pub summary: String,
}

pub fn probe_vnc_endpoint(cfg: &VncEndpointProbe) -> Result<VncProbeReport, String> {
    if cfg.port == 0 {
        return Err("VNC port must be between 1 and 65535.".to_string());
    }
    let address_text = format!("{}:{}", cfg.host.trim(), cfg.port);
    let address: SocketAddr = address_text
        .parse()
        .map_err(|_| format!("Invalid VNC address: '{address_text}'"))?;
    let timeout = Duration::from_millis(if cfg.timeout_ms == 0 {
        2000
    } else {
        cfg.timeout_ms
    });
    let mut stream = TcpStream::connect_timeout(&address, timeout)
        .map_err(|error| format!("Could not connect to VNC port ({address_text}): {error}"))?;
    let _ = stream.set_read_timeout(Some(timeout));
    let _ = stream.set_write_timeout(Some(timeout));

    let mut banner = [0u8; 12];
    stream
        .read_exact(&mut banner)
        .map_err(|error| format!("Could not read VNC RFB banner: {error}"))?;
    let banner = String::from_utf8_lossy(&banner).trim().to_string();
    if !banner.starts_with("RFB ") {
        return Err(format!("Unexpected VNC response: '{banner}'"));
    }
    let _ = stream.write_all(b"RFB 003.008\n");

    Ok(VncProbeReport {
        address: address_text,
        summary: format!("VNC endpoint ready -> {banner}"),
        banner,
    })
}

pub async fn probe_handler(Json(cfg): Json<VncEndpointProbe>) -> impl IntoResponse {
    let result = tokio::task::spawn_blocking(move || probe_vnc_endpoint(&cfg)).await;
    match result {
        Ok(Ok(report)) => Json(serde_json::json!({ "success": true, "report": report })),
        Ok(Err(error)) => Json(serde_json::json!({ "success": false, "error": error })),
        Err(error) => Json(serde_json::json!({ "success": false, "error": error.to_string() })),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rejects_zero_port() {
        let config = VncEndpointProbe {
            port: 0,
            ..VncEndpointProbe::default()
        };
        assert!(probe_vnc_endpoint(&config).is_err());
    }

    #[test]
    fn default_probe_targets_local_forwarded_port() {
        let config = VncEndpointProbe::default();
        assert_eq!(config.host, "127.0.0.1");
        assert_eq!(config.port, 5901);
    }
}
