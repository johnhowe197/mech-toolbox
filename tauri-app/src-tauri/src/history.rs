//! 历史记录与上次退出状态持久化（JSON，优先保存在程序同目录，无写权限时回退到 %APPDATA%）。

use std::path::PathBuf;
use std::time::{SystemTime, UNIX_EPOCH};

use serde::{Deserialize, Serialize};

use crate::din5480::calc::Din5480Input;
use crate::gear::calc::GearInput;
use crate::gear::gb10095::AccuracyInput;
use crate::span_pin::calc::SpanPinInput;
use crate::spline::calc::SplineInput;

pub const MAX_HISTORY_ITEMS: usize = 50;
const FILE_NAME: &str = "mech_toolbox_history.json";

/// 模块标识（用于持久化与筛选）
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ModuleId {
    Gear,
    Spline,
    Din5480,
    SpanPin,
}

impl ModuleId {
    pub fn label(self) -> &'static str {
        match self {
            ModuleId::Gear => "渐开线圆柱齿轮",
            ModuleId::Spline => "渐开线花键",
            ModuleId::Din5480 => "DIN 5480 花键",
            ModuleId::SpanPin => "公法线与量棒距偏差",
        }
    }
}

/// 单条历史快照载荷
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "kind")]
pub enum HistoryPayload {
    Gear {
        input: GearInput,
        acc: AccuracyInput,
    },
    Spline {
        input: SplineInput,
    },
    Din5480 {
        input: Din5480Input,
    },
    SpanPin {
        input: SpanPinInput,
    },
}

impl HistoryPayload {
    pub fn module_id(&self) -> ModuleId {
        match self {
            HistoryPayload::Gear { .. } => ModuleId::Gear,
            HistoryPayload::Spline { .. } => ModuleId::Spline,
            HistoryPayload::Din5480 { .. } => ModuleId::Din5480,
            HistoryPayload::SpanPin { .. } => ModuleId::SpanPin,
        }
    }
}

/// 单条历史记录
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HistoryEntry {
    pub timestamp: String,
    pub summary: String,
    pub payload: HistoryPayload,
}

/// 上次退出时的完整会话状态
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct SessionState {
    pub active_module: ModuleId,
    pub dark_mode: bool,
    pub gear_input: GearInput,
    pub gear_acc: AccuracyInput,
    pub spline_input: SplineInput,
    pub din5480_input: Din5480Input,
    pub span_pin_input: SpanPinInput,
}

impl Default for SessionState {
    fn default() -> Self {
        Self {
            active_module: ModuleId::Gear,
            dark_mode: false,
            gear_input: GearInput::default(),
            gear_acc: AccuracyInput::default(),
            spline_input: SplineInput::default(),
            din5480_input: Din5480Input::default(),
            span_pin_input: SpanPinInput::default(),
        }
    }
}

/// 整体持久化文件结构
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct StoreData {
    pub auto_restore: bool,
    pub last_session: Option<SessionState>,
    pub entries: Vec<HistoryEntry>,
}

impl Default for StoreData {
    fn default() -> Self {
        Self {
            auto_restore: true,
            last_session: None,
            entries: Vec::new(),
        }
    }
}

impl StoreData {
    /// 获取持久化路径（Windows 优先同目录便携，macOS/Linux 优先用户应用数据目录）
    pub fn storage_path() -> PathBuf {
        if let Ok(dir) = std::env::var("MECH_TOOLBOX_DATA_DIR") {
            let p = PathBuf::from(dir);
            let candidate = p.join(FILE_NAME);
            if candidate.exists() {
                return candidate;
            }
            let probe = p.join(".mech_toolbox_write_test");
            if std::fs::write(&probe, b"").is_ok() {
                let _ = std::fs::remove_file(&probe);
                return candidate;
            }
        }
        #[cfg(target_os = "macos")]
        {
            if let Ok(home) = std::env::var("HOME") {
                let dir = PathBuf::from(home)
                    .join("Library")
                    .join("Application Support")
                    .join("mech-toolbox");
                let _ = std::fs::create_dir_all(&dir);
                return dir.join(FILE_NAME);
            }
        }
        #[cfg(not(target_os = "macos"))]
        if let Ok(exe) = std::env::current_exe() {
            if let Some(dir) = exe.parent() {
                let candidate = dir.join(FILE_NAME);
                if candidate.exists() {
                    return candidate;
                }
                // 测试目录是否可写
                let probe = dir.join(".mech_toolbox_write_test");
                if std::fs::write(&probe, b"").is_ok() {
                    let _ = std::fs::remove_file(&probe);
                    return candidate;
                }
            }
        }
        if let Ok(appdata) = std::env::var("APPDATA") {
            let dir = PathBuf::from(appdata).join("mech-toolbox");
            let _ = std::fs::create_dir_all(&dir);
            return dir.join(FILE_NAME);
        }
        if let Ok(home) = std::env::var("HOME") {
            let dir = PathBuf::from(home).join(".local").join("share").join("mech-toolbox");
            let _ = std::fs::create_dir_all(&dir);
            return dir.join(FILE_NAME);
        }
        PathBuf::from(FILE_NAME)
    }

    pub fn load_from_path(path: &PathBuf) -> Self {
        std::fs::read_to_string(path)
            .ok()
            .and_then(|s| serde_json::from_str::<StoreData>(&s).ok())
            .unwrap_or_default()
    }

    pub fn save_to_path(&self, path: &PathBuf) -> Result<(), String> {
        if let Some(parent) = path.parent() {
            let _ = std::fs::create_dir_all(parent);
        }
        let json = serde_json::to_string_pretty(self)
            .map_err(|e| format!("序列化历史记录失败: {e}"))?;
        std::fs::write(path, json).map_err(|e| format!("写入历史记录失败: {e}"))
    }

    /// 添加一条历史记录（与首条同模块同摘要时仅更新时间戳，自动限制最大条数）
    pub fn push_entry(&mut self, summary: String, payload: HistoryPayload) -> bool {
        let ts = now_timestamp_local();
        let mod_id = payload.module_id();
        if let Some(first) = self.entries.first_mut() {
            if first.payload.module_id() == mod_id && first.summary == summary {
                first.timestamp = ts;
                first.payload = payload;
                return false;
            }
        }
        self.entries.insert(
            0,
            HistoryEntry {
                timestamp: ts,
                summary,
                payload,
            },
        );
        if self.entries.len() > MAX_HISTORY_ITEMS {
            self.entries.truncate(MAX_HISTORY_ITEMS);
        }
        true
    }
}

/// 生成东八区本地时间戳 `YYYY-MM-DD HH:MM:SS`（纯标准库，零额外依赖）
pub fn now_timestamp_local() -> String {
    let secs = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs() as i64
        + 8 * 3600;
    let days = secs.div_euclid(86400);
    let rem = secs.rem_euclid(86400);
    let hh = rem / 3600;
    let mm = (rem % 3600) / 60;
    let ss = rem % 60;
    let (y, m, d) = civil_from_days(days);
    format!("{y:04}-{m:02}-{d:02} {hh:02}:{mm:02}:{ss:02}")
}

/// Howard Hinnant civil-from-days 算法
fn civil_from_days(z: i64) -> (i64, u32, u32) {
    let z = z + 719468;
    let era = if z >= 0 { z } else { z - 146096 } / 146097;
    let doe = (z - era * 146097) as u64;
    let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146096) / 365;
    let y = (yoe as i64) + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let y = y + if m <= 2 { 1 } else { 0 };
    (y, m as u32, d as u32)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_store_roundtrip_and_dedup() {
        let mut store = StoreData::default();
        let added1 = store.push_entry(
            "外啮合 mn=4 z=20/45".into(),
            HistoryPayload::Gear {
                input: GearInput::default(),
                acc: AccuracyInput::default(),
            },
        );
        assert!(added1);
        let added2 = store.push_entry(
            "外啮合 mn=4 z=20/45".into(),
            HistoryPayload::Gear {
                input: GearInput::default(),
                acc: AccuracyInput::default(),
            },
        );
        assert!(!added2); // 同摘要自动去重
        assert_eq!(store.entries.len(), 1);

        let json = serde_json::to_string(&store).unwrap();
        let parsed: StoreData = serde_json::from_str(&json).unwrap();
        assert_eq!(parsed.entries.len(), 1);
        assert_eq!(parsed.entries[0].summary, "外啮合 mn=4 z=20/45");

        let ts = now_timestamp_local();
        assert_eq!(ts.len(), 19);
    }
}
