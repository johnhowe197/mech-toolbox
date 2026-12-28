//! 在线检查更新与单文件便携版一键原地替换重启模块（Schema v1）。
//!
//! - 清单托管在 https://johnhowe.online/updates/mech-toolbox/latest.json（~1 KB，0 服务器安装包流量）
//! - 安装包直连 GitHub Releases 下载（显式挂载 Windows native-tls / SChannel 连接器），支持可选 fallback_url 回退
//! - 下载完成后强制校验精确字节数与 SHA-256，校验通过后原地原子替换外层便携 EXE 并自动重启清理旧版

use std::fs::{self, File};
use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::Arc;
use std::thread;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use native_tls::TlsConnector;
use semver::Version;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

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
    pub sha256: String,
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
    pub fallback_url: Option<String>,
    pub asset_filename: String,
    pub asset_size: u64,
    pub asset_sha256: String,
    pub can_self_replace: bool,
    pub auto_check: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UpdateProgressEvent {
    pub stage: String,
    pub downloaded: u64,
    pub total: u64,
    pub percent: u8,
    pub message: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ApplyUpdateResult {
    pub mode: String,
    pub target_path: String,
    pub message: String,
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

pub fn is_safe_filename(name: &str) -> bool {
    !name.is_empty()
        && !name.contains('/')
        && !name.contains('\\')
        && !name.contains("..")
        && !name.contains(':')
        && name.chars().all(|c| !c.is_control())
}

pub fn is_valid_sha256_hex(s: &str) -> bool {
    s.len() == 64 && s.bytes().all(|b| b.is_ascii_hexdigit())
}

fn build_http_agent(read_timeout_secs: u64) -> Result<ureq::Agent, String> {
    let tls = TlsConnector::new().map_err(|e| format!("初始化系统 TLS 失败: {e}"))?;
    Ok(ureq::AgentBuilder::new()
        .tls_connector(Arc::new(tls))
        .timeout_connect(Duration::from_secs(8))
        .timeout_read(Duration::from_secs(read_timeout_secs))
        .user_agent(&format!("{APP_ID}/{CURRENT_VERSION}"))
        .build())
}

fn is_dir_writable(dir: &Path) -> bool {
    let probe = dir.join(".mech_toolbox_update_probe");
    if fs::write(&probe, b"ok").is_ok() {
        let _ = fs::remove_file(&probe);
        true
    } else {
        false
    }
}

pub fn detect_launcher_exe() -> (Option<PathBuf>, bool) {
    let Some(raw) = std::env::var_os("MECH_TOOLBOX_LAUNCHER_EXE") else {
        return (None, false);
    };
    let path = PathBuf::from(raw);
    if !path.is_file() {
        return (Some(path), false);
    }
    let writable = path.parent().map(is_dir_writable).unwrap_or(false);
    (Some(path), writable)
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
    if !is_safe_filename(&asset.filename) {
        return Err(format!("清单文件名不安全：{}", asset.filename));
    }
    if !is_valid_https_url(&asset.url, allow_local_http) {
        return Err("下载地址必须为有效的 HTTPS 链接".to_string());
    }
    if let Some(fb) = &asset.fallback_url {
        if !fb.is_empty() && !is_valid_https_url(fb, allow_local_http) {
            return Err("备用下载地址必须为有效的 HTTPS 链接".to_string());
        }
    }
    if !is_valid_sha256_hex(&asset.sha256) {
        return Err("清单缺少有效的 64 位 SHA-256 校验值".to_string());
    }
    if asset.size == 0 {
        return Err("清单产物文件大小无效（0 字节）".to_string());
    }
    Ok(asset)
}

pub fn evaluate_manifest(
    current_ver_str: &str,
    manifest: &UpdateManifest,
    state: &UpdateState,
    can_self_replace: bool,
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
        fallback_url: asset.fallback_url.clone().filter(|s| !s.is_empty()),
        asset_filename: asset.filename.clone(),
        asset_size: asset.size,
        asset_sha256: asset.sha256.to_ascii_lowercase(),
        can_self_replace,
        auto_check: state.auto_check,
    })
}

pub fn check_for_update_blocking() -> Result<UpdateCheckResponse, String> {
    let (url, is_override) = manifest_url();
    if !is_valid_https_url(&url, is_override) {
        return Err(format!("无效的更新清单地址: {url}"));
    }

    let agent = build_http_agent(12)?;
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

    let (_, can_self_replace) = detect_launcher_exe();
    evaluate_manifest(CURRENT_VERSION, &manifest, &state, can_self_replace, is_override)
}

fn filename_contains_semver(name: &str) -> bool {
    let bytes = name.as_bytes();
    for i in 0..bytes.len() {
        if !bytes[i].is_ascii_digit() {
            continue;
        }
        let mut j = i;
        let mut dots = 0usize;
        let mut prev_dot = false;
        let mut valid = true;
        while j < bytes.len() && (bytes[j].is_ascii_digit() || bytes[j] == b'.') {
            if bytes[j] == b'.' {
                if prev_dot {
                    valid = false;
                    break;
                }
                dots += 1;
                prev_dot = true;
            } else {
                prev_dot = false;
            }
            j += 1;
        }
        if valid && dots == 2 && !prev_dot {
            return true;
        }
    }
    false
}

/// 若原文件名含版本号则更新为新版本文件名；若用户自定义了无版本号文件名则保留原名原地覆盖
pub fn compute_target_exe_path(launcher_exe: &Path, asset_filename: &str) -> PathBuf {
    let parent = launcher_exe.parent().unwrap_or_else(|| Path::new("."));
    let current_name = launcher_exe
        .file_name()
        .and_then(|n| n.to_str())
        .unwrap_or("");
    if filename_contains_semver(current_name) && is_safe_filename(asset_filename) {
        parent.join(asset_filename)
    } else {
        launcher_exe.to_path_buf()
    }
}

fn download_and_verify_single<F>(
    url: &str,
    expected_size: u64,
    expected_sha256: &str,
    tmp_path: &Path,
    on_progress: &mut F,
) -> Result<(), String>
where
    F: FnMut(UpdateProgressEvent),
{
    let _ = fs::remove_file(tmp_path);
    let agent = build_http_agent(30)?;
    let resp = agent
        .get(url)
        .call()
        .map_err(|e| format!("连接下载源失败: {e}"))?;

    let content_len = resp
        .header("Content-Length")
        .and_then(|s| s.parse::<u64>().ok())
        .unwrap_or(expected_size);
    let total = if content_len > 0 { content_len } else { expected_size };

    let mut reader = resp.into_reader();
    let mut out = File::create(tmp_path).map_err(|e| format!("创建临时文件失败: {e}"))?;
    let mut hasher = Sha256::new();
    let mut buf = [0u8; 64 * 1024];
    let mut downloaded: u64 = 0;
    let mut last_pct: u8 = 255;

    loop {
        let n = reader
            .read(&mut buf)
            .map_err(|e| format!("读取下载数据流失败: {e}"))?;
        if n == 0 {
            break;
        }
        out.write_all(&buf[..n])
            .map_err(|e| format!("写入临时文件失败: {e}"))?;
        hasher.update(&buf[..n]);
        downloaded += n as u64;

        let pct = if total > 0 {
            ((downloaded.saturating_mul(100)) / total).min(100) as u8
        } else {
            0
        };
        if pct != last_pct || downloaded == total {
            last_pct = pct;
            on_progress(UpdateProgressEvent {
                stage: "downloading".to_string(),
                downloaded,
                total,
                percent: pct,
                message: format!("正在下载新版安装包（{pct}%）..."),
            });
        }
    }
    out.flush().map_err(|e| format!("刷新临时文件失败: {e}"))?;
    drop(out);

    on_progress(UpdateProgressEvent {
        stage: "verifying".to_string(),
        downloaded,
        total,
        percent: 100,
        message: "正在校验文件完整性（SHA-256）...".to_string(),
    });

    if downloaded != expected_size {
        let _ = fs::remove_file(tmp_path);
        return Err(format!(
            "文件大小不匹配：期望 {expected_size} 字节，实际 {downloaded} 字节"
        ));
    }
    let actual_sha256 = format!("{:x}", hasher.finalize());
    if !actual_sha256.eq_ignore_ascii_case(expected_sha256) {
        let _ = fs::remove_file(tmp_path);
        return Err("SHA-256 哈希校验未通过，已自动删除异常文件".to_string());
    }
    Ok(())
}

pub fn atomic_replace_portable_exe(
    launcher_exe: &Path,
    tmp_new_exe: &Path,
    asset_filename: &str,
) -> Result<(PathBuf, PathBuf), String> {
    let target_exe = compute_target_exe_path(launcher_exe, asset_filename);
    let backup_old = PathBuf::from(format!("{}.old", launcher_exe.display()));
    let _ = fs::remove_file(&backup_old);

    let mut moved_old = false;
    let mut last_err = String::new();
    for _ in 0..4 {
        match fs::rename(launcher_exe, &backup_old) {
            Ok(()) => {
                moved_old = true;
                break;
            }
            Err(e) => {
                last_err = e.to_string();
                thread::sleep(Duration::from_millis(220));
            }
        }
    }
    if !moved_old {
        return Err(format!("无法移动旧程序文件（可能被占用或只读）: {last_err}"));
    }

    if target_exe != launcher_exe && target_exe.exists() {
        let _ = fs::remove_file(&target_exe);
    }

    if let Err(e) = fs::rename(tmp_new_exe, &target_exe) {
        let _ = fs::rename(&backup_old, launcher_exe);
        return Err(format!("写入新版程序失败（已自动回滚旧版）: {e}"));
    }

    Ok((target_exe, backup_old))
}

fn fallback_download_dir() -> PathBuf {
    if let Ok(profile) = std::env::var("USERPROFILE") {
        let dl = PathBuf::from(profile).join("Downloads");
        if dl.is_dir() && is_dir_writable(&dl) {
            return dl;
        }
    }
    std::env::temp_dir()
}

pub fn download_and_apply_blocking<F>(
    info: &UpdateCheckResponse,
    mut on_progress: F,
) -> Result<ApplyUpdateResult, String>
where
    F: FnMut(UpdateProgressEvent),
{
    let (_, allow_local_http) = manifest_url();
    if !is_safe_filename(&info.asset_filename) {
        return Err("非法产物文件名".to_string());
    }
    if !is_valid_https_url(&info.download_url, allow_local_http) {
        return Err("下载地址非法".to_string());
    }

    let (launcher_opt, can_self_replace) = detect_launcher_exe();
    let download_dir = if can_self_replace {
        launcher_opt
            .as_ref()
            .and_then(|p| p.parent())
            .map(Path::to_path_buf)
            .unwrap_or_else(fallback_download_dir)
    } else {
        fallback_download_dir()
    };

    let tmp_path = download_dir.join(format!(".{}.update.tmp", info.asset_filename));

    let dl_res = match download_and_verify_single(
        &info.download_url,
        info.asset_size,
        &info.asset_sha256,
        &tmp_path,
        &mut on_progress,
    ) {
        Ok(()) => Ok(()),
        Err(primary_err) => {
            if let Some(fb) = info
                .fallback_url
                .as_deref()
                .filter(|u| *u != info.download_url && is_valid_https_url(u, allow_local_http))
            {
                on_progress(UpdateProgressEvent {
                    stage: "downloading".to_string(),
                    downloaded: 0,
                    total: info.asset_size,
                    percent: 0,
                    message: "主源失败，正在尝试备用下载源...".to_string(),
                });
                download_and_verify_single(
                    fb,
                    info.asset_size,
                    &info.asset_sha256,
                    &tmp_path,
                    &mut on_progress,
                )
                .map_err(|fb_err| format!("主源失败（{primary_err}）；备用源也失败（{fb_err}）"))
            } else {
                Err(primary_err)
            }
        }
    };

    if let Err(e) = dl_res {
        let _ = fs::remove_file(&tmp_path);
        return Err(e);
    }

    if can_self_replace {
        if let Some(launcher_exe) = launcher_opt {
            on_progress(UpdateProgressEvent {
                stage: "applying".to_string(),
                downloaded: info.asset_size,
                total: info.asset_size,
                percent: 100,
                message: "校验通过，正在替换旧版并重启...".to_string(),
            });

            let (new_exe, backup_old) =
                atomic_replace_portable_exe(&launcher_exe, &tmp_path, &info.asset_filename)
                    .map_err(|e| {
                        let _ = fs::remove_file(&tmp_path);
                        e
                    })?;

            let mut st = UpdateState::load();
            st.skipped_version = None;
            let _ = st.save();

            let mut cmd = Command::new(&new_exe);
            cmd.env("MECH_TOOLBOX_CLEANUP_OLD_EXE", &backup_old);
            cmd.spawn().map_err(|e| {
                format!(
                    "已替换至 {}，但自动重启失败（请手动双击打开）: {e}",
                    new_exe.display()
                )
            })?;

            on_progress(UpdateProgressEvent {
                stage: "done".to_string(),
                downloaded: info.asset_size,
                total: info.asset_size,
                percent: 100,
                message: "升级完成，正在启动新版本...".to_string(),
            });

            return Ok(ApplyUpdateResult {
                mode: "restarted".to_string(),
                target_path: new_exe.display().to_string(),
                message: format!("已替换旧版并升级至 v{}，正在重启", info.latest_version),
            });
        }
    }

    let final_path = download_dir.join(&info.asset_filename);
    if final_path.exists() {
        let _ = fs::remove_file(&final_path);
    }
    fs::rename(&tmp_path, &final_path).map_err(|e| format!("保存新版文件失败: {e}"))?;

    #[cfg(target_os = "windows")]
    {
        let _ = Command::new("explorer.exe")
            .arg(format!("/select,{}", final_path.display()))
            .spawn();
    }

    on_progress(UpdateProgressEvent {
        stage: "done".to_string(),
        downloaded: info.asset_size,
        total: info.asset_size,
        percent: 100,
        message: "新版已下载并校验通过".to_string(),
    });

    Ok(ApplyUpdateResult {
        mode: "downloaded_manual".to_string(),
        target_path: final_path.display().to_string(),
        message: format!("已下载至 {}，请手动运行", final_path.display()),
    })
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
            pub_date: "2026-12-28T00:00:00Z".to_string(),
            notes: "测试更新日志".to_string(),
            release_page: "https://github.com/johnhowe197/mech-toolbox/releases/tag/v2.2.0"
                .to_string(),
            assets: UpdateAssets {
                windows_x64: Some(UpdateAsset {
                    kind: "portable_exe".to_string(),
                    filename: "mech-toolbox-v2.2.0-windows-x64.exe".to_string(),
                    url: "https://github.com/johnhowe197/mech-toolbox/releases/download/v2.2.0/mech-toolbox-v2.2.0-windows-x64.exe"
                        .to_string(),
                    fallback_url: None,
                    sha256: "a".repeat(64),
                    size: 8_500_000,
                }),
            },
        }
    }

    #[test]
    fn evaluate_detects_newer_version_and_mandatory_floor() {
        let mut m = sample_manifest("2.2.0");
        let st = UpdateState::default();
        let res = evaluate_manifest("2.1.1", &m, &st, true, false).unwrap();
        assert!(res.has_update);
        assert!(!res.mandatory);
        assert!(res.can_self_replace);

        m.min_supported_version = Some("2.1.5".to_string());
        let res2 = evaluate_manifest("2.1.1", &m, &st, true, false).unwrap();
        assert!(res2.mandatory);
    }

    #[test]
    fn target_exe_path_handles_versioned_and_custom_names() {
        let v = Path::new(r"C:\Tools\mech-toolbox-v2.1.1-windows-x64.exe");
        assert_eq!(
            compute_target_exe_path(v, "mech-toolbox-v2.2.0-windows-x64.exe"),
            PathBuf::from(r"C:\Tools\mech-toolbox-v2.2.0-windows-x64.exe")
        );
        let c = Path::new(r"C:\Tools\机械工具箱.exe");
        assert_eq!(
            compute_target_exe_path(c, "mech-toolbox-v2.2.0-windows-x64.exe"),
            PathBuf::from(r"C:\Tools\机械工具箱.exe")
        );
    }

    #[test]
    fn atomic_replace_swaps_files_cleanly() {
        let dir = std::env::temp_dir().join(format!(
            "mech_toolbox_upd_test_{}",
            SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        fs::create_dir_all(&dir).unwrap();
        let old_exe = dir.join("mech-toolbox-v2.1.1-windows-x64.exe");
        let tmp_new = dir.join(".new.tmp");
        fs::write(&old_exe, b"OLD").unwrap();
        fs::write(&tmp_new, b"NEW").unwrap();

        let (new_path, backup_old) = atomic_replace_portable_exe(
            &old_exe,
            &tmp_new,
            "mech-toolbox-v2.2.0-windows-x64.exe",
        )
        .unwrap();

        assert_eq!(new_path, dir.join("mech-toolbox-v2.2.0-windows-x64.exe"));
        assert_eq!(fs::read(&new_path).unwrap(), b"NEW");
        assert_eq!(fs::read(&backup_old).unwrap(), b"OLD");
        assert!(!old_exe.exists());
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    #[ignore = "live HTTPS smoke test against johnhowe.online"]
    fn live_https_manifest_fetch_succeeds() {
        let res = check_for_update_blocking().expect("live HTTPS request must succeed");
        assert!(!res.latest_version.is_empty());
        assert!(res.download_url.starts_with("https://"));
    }
}
