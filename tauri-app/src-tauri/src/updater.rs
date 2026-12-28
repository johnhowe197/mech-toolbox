//! 轻量在线检查更新模块（仅拉取清单与展示下载链接，不内置下载与自替换）。
//!
//! - 清单默认托管在 https://johnhowe.online/updates/mech-toolbox/latest.json（~1 KB，0 安装包流量）
//! - 发现新版本后由前端弹窗展示更新日志与下载链接，用户点击浏览器打开或复制链接自行下载

use std::fs;
use std::path::PathBuf;
use std::process::Command;
use std::sync::Arc;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use native_tls::TlsConnector;
use semver::Version;
use serde::{Deserialize, Serialize};

use crate::history::StoreData;

pub const APP_ID: &str = "mech-toolbox";
pub const CURRENT_VERSION: &str = env!("CARGO_PKG_VERSION");
pub const DEFAULT_MANIFEST_URL: &str = "https://johnhowe.online/updates/mech-toolbox/latest.json";
const UPDATE_STATE_FILE: &str = "mech_toolbox_update_state.json";

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UpdateManifest {
    pub schema_version: u32,
    pub app: String,
    pub version: String,
    #[serde(default = "default_channel")]
    pub channel: String,
    #[serde(default)]
    pub min_supported_version: Option<String>,
    #[serde(default)]
    pub mandatory: bool,
    #[serde(default)]
    pub pub_date: String,
    #[serde(default)]
    pub notes: String,
    pub release_page: String,
    pub assets: UpdateAssets,
}

fn default_channel() -> String {
    "stable".to_string()
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UpdateAssets {
    pub windows_x64: Option<UpdateAsset>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UpdateAsset {
    #[serde(default)]
    pub kind: String,
    pub filename: String,
    pub url: String,
    #[serde(default)]
    pub fallback_url: Option<String>,
    #[serde(default)]
    pub sha256: String,
    #[serde(default)]
    pub size: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct UpdateState {
    pub auto_check: bool,
    pub skipped_version: Option<String>,
    pub last_checked_at: Option<String>,
}

impl Default for UpdateState {
    fn default() -> Self {
        Self {
            auto_check: true,
            skipped_version: None,
            last_checked_at: None,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UpdateCheckResponse {
    pub current_version: String,
    pub latest_version: String,
    pub has_update: bool,
    pub mandatory: bool,
    pub is_skipped: bool,
    pub pub_date: String,
    pub notes: String,
    pub release_page: String,
    pub download_url: String,
    pub asset_filename: String,
    pub asset_size: u64,
    pub auto_check: bool,
}

fn now_unix_secs() -> String {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs().to_string())
        .unwrap_or_else(|_| "0".to_string())
}

pub fn update_state_path() -> PathBuf {
    let base = StoreData::storage_path();
    base.parent()
        .map(|p| p.join(UPDATE_STATE_FILE))
        .unwrap_or_else(|| PathBuf::from(UPDATE_STATE_FILE))
}

impl UpdateState {
    pub fn load() -> Self {
        let path = update_state_path();
        fs::read_to_string(&path)
            .ok()
            .and_then(|s| serde_json::from_str::<UpdateState>(&s).ok())
            .unwrap_or_default()
    }

    pub fn save(&self) -> Result<(), String> {
        let path = update_state_path();
        if let Some(parent) = path.parent() {
            let _ = fs::create_dir_all(parent);
        }
        let json = serde_json::to_string_pretty(self)
            .map_err(|e| format!("序列化更新状态失败: {e}"))?;
        fs::write(&path, json).map_err(|e| format!("保存更新状态失败: {e}"))
    }
}

fn manifest_url() -> (String, bool) {
    if let Ok(custom) = std::env::var("MECH_TOOLBOX_UPDATE_URL") {
        let trimmed = custom.trim().to_string();
        if !trimmed.is_empty() {
            return (trimmed, true);
        }
    }
    (DEFAULT_MANIFEST_URL.to_string(), false)
}

pub fn is_valid_https_url(url: &str, allow_local_http: bool) -> bool {
    if url.starts_with("https://") && !url.chars().any(|c| c.is_whitespace()) {
        return true;
    }
    if allow_local_http
        && (url.starts_with("http://127.0.0.1") || url.starts_with("http://localhost"))
        && !url.chars().any(|c| c.is_whitespace())
    {
        return true;
    }
    false
}

fn validate_manifest(m: &UpdateManifest, allow_local_http: bool) -> Result<&UpdateAsset, String> {
    if m.schema_version != 1 {
        return Err(format!("不支持的更新清单版本 schema_version={}", m.schema_version));
    }
    if m.app != APP_ID {
        return Err(format!("更新清单应用标识不匹配：期望 {APP_ID}，实际 {}", m.app));
    }
    Version::parse(&m.version).map_err(|e| format!("清单版本号无效（{}）: {e}", m.version))?;
    if !is_valid_https_url(&m.release_page, allow_local_http) {
        return Err("清单 release_page 必须为有效的 HTTPS 链接".to_string());
    }
    let asset = m
        .assets
        .windows_x64
        .as_ref()
        .ok_or_else(|| "更新清单缺少 windows_x64 产物信息".to_string())?;
    if !is_valid_https_url(&asset.url, allow_local_http) {
        return Err("下载地址必须为有效的 HTTPS 链接".to_string());
    }
    Ok(asset)
}

pub fn evaluate_manifest(
    current_ver_str: &str,
    manifest: &UpdateManifest,
    state: &UpdateState,
    allow_local_http: bool,
) -> Result<UpdateCheckResponse, String> {
    let asset = validate_manifest(manifest, allow_local_http)?;
    let current_ver =
        Version::parse(current_ver_str).map_err(|e| format!("当前版本号无效: {e}"))?;
    let remote_ver =
        Version::parse(&manifest.version).map_err(|e| format!("远端版本号无效: {e}"))?;

    let has_update = remote_ver > current_ver;
    let below_min = manifest
        .min_supported_version
        .as_deref()
        .and_then(|s| Version::parse(s).ok())
        .map(|min_v| current_ver < min_v)
        .unwrap_or(false);
    let mandatory = has_update && (manifest.mandatory || below_min);
    let is_skipped = !mandatory && state.skipped_version.as_deref() == Some(&manifest.version);

    Ok(UpdateCheckResponse {
        current_version: current_ver_str.to_string(),
        latest_version: manifest.version.clone(),
        has_update,
        mandatory,
        is_skipped,
        pub_date: manifest.pub_date.clone(),
        notes: manifest.notes.clone(),
        release_page: manifest.release_page.clone(),
        download_url: asset.url.clone(),
        asset_filename: asset.filename.clone(),
        asset_size: asset.size,
        auto_check: state.auto_check,
    })
}

pub fn check_for_update_blocking() -> Result<UpdateCheckResponse, String> {
    let (url, is_override) = manifest_url();
    if !is_valid_https_url(&url, is_override) {
        return Err(format!("无效的更新清单地址: {url}"));
    }

    let tls = TlsConnector::new().map_err(|e| format!("初始化系统 TLS 失败: {e}"))?;
    let agent = ureq::AgentBuilder::new()
        .tls_connector(Arc::new(tls))
        .timeout_connect(Duration::from_secs(6))
        .timeout_read(Duration::from_secs(12))
        .user_agent(&format!("{APP_ID}/{CURRENT_VERSION}"))
        .build();

    let resp = agent
        .get(&url)
        .call()
        .map_err(|e| format!("请求更新清单失败: {e}"))?;
    let manifest: UpdateManifest = resp
        .into_json()
        .map_err(|e| format!("解析更新清单 JSON 失败: {e}"))?;

    let mut state = UpdateState::load();
    state.last_checked_at = Some(now_unix_secs());
    let _ = state.save();

    evaluate_manifest(CURRENT_VERSION, &manifest, &state, is_override)
}

pub fn open_https_url(url: &str) -> Result<(), String> {
    if !is_valid_https_url(url, false) {
        return Err("仅允许打开安全的 HTTPS 链接".to_string());
    }
    #[cfg(target_os = "windows")]
    {
        Command::new("rundll32.exe")
            .args(["url.dll,FileProtocolHandler", url])
            .spawn()
            .map_err(|e| format!("打开浏览器失败: {e}"))?;
        Ok(())
    }
    #[cfg(target_os = "macos")]
    {
        Command::new("open")
            .arg(url)
            .spawn()
            .map_err(|e| format!("打开浏览器失败: {e}"))?;
        Ok(())
    }
    #[cfg(all(not(target_os = "windows"), not(target_os = "macos")))]
    {
        Command::new("xdg-open")
            .arg(url)
            .spawn()
            .map_err(|e| format!("打开浏览器失败: {e}"))?;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample_manifest(ver: &str) -> UpdateManifest {
        UpdateManifest {
            schema_version: 1,
            app: APP_ID.to_string(),
            version: ver.to_string(),
            channel: "stable".to_string(),
            min_supported_version: Some("2.0.0".to_string()),
            mandatory: false,
            pub_date: "2026-12-27T00:00:00Z".to_string(),
            notes: "测试更新日志".to_string(),
            release_page: "https://github.com/johnhowe197/mech-toolbox/releases/tag/v2.1.0"
                .to_string(),
            assets: UpdateAssets {
                windows_x64: Some(UpdateAsset {
                    kind: "portable_exe".to_string(),
                    filename: "mech-toolbox-v2.1.0-windows-x64.exe".to_string(),
                    url: "https://github.com/johnhowe197/mech-toolbox/releases/download/v2.1.0/mech-toolbox-v2.1.0-windows-x64.exe"
                        .to_string(),
                    fallback_url: None,
                    sha256: String::new(),
                    size: 8_500_000,
                }),
            },
        }
    }

    #[test]
    fn evaluate_detects_newer_version_and_mandatory_floor() {
        let mut m = sample_manifest("2.1.0");
        let st = UpdateState::default();
        let res = evaluate_manifest("2.0.0", &m, &st, false).unwrap();
        assert!(res.has_update);
        assert!(!res.mandatory);
        assert!(!res.is_skipped);

        m.min_supported_version = Some("2.0.5".to_string());
        let res2 = evaluate_manifest("2.0.0", &m, &st, false).unwrap();
        assert!(res2.has_update);
        assert!(res2.mandatory);

        let same = evaluate_manifest("2.1.0", &m, &st, false).unwrap();
        assert!(!same.has_update);
        assert!(!same.mandatory);
    }

    #[test]
    fn skipped_version_marks_optional_update_skipped() {
        let m = sample_manifest("2.1.0");
        let st = UpdateState {
            auto_check: true,
            skipped_version: Some("2.1.0".to_string()),
            last_checked_at: None,
        };
        let res = evaluate_manifest("2.0.0", &m, &st, false).unwrap();
        assert!(res.has_update);
        assert!(res.is_skipped);
    }

    #[test]
    fn manifest_validation_rejects_bad_inputs() {
        let mut bad_app = sample_manifest("2.1.0");
        bad_app.app = "other-app".to_string();
        assert!(validate_manifest(&bad_app, false).is_err());

        let mut bad_url = sample_manifest("2.1.0");
        bad_url.assets.windows_x64.as_mut().unwrap().url = "http://evil.example/a.exe".to_string();
        assert!(validate_manifest(&bad_url, false).is_err());
    }

    #[test]
    #[ignore = "live HTTPS smoke test against johnhowe.online"]
    fn live_https_manifest_fetch_succeeds() {
        let res = check_for_update_blocking().expect("live HTTPS request must succeed");
        assert!(!res.latest_version.is_empty());
        assert!(res.download_url.starts_with("https://"));
    }
}
