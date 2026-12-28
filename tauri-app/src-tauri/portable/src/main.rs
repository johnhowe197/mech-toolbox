#![windows_subsystem = "windows"]

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::thread;
use std::time::Duration;

const APP_EXE: &[u8] = include_bytes!("../../target/release/mech-toolbox-tauri.exe");
const WEBVIEW_DLL: &[u8] = include_bytes!("../../target/release/WebView2Loader.dll");

fn fnv1a_hash(a: &[u8], b: &[u8]) -> u64 {
    let mut h: u64 = 0xcbf29ce484222325;
    for &byte in a.iter().chain(b.iter()) {
        h ^= byte as u64;
        h = h.wrapping_mul(0x100000001b3);
    }
    h
}

fn ensure_file(path: &Path, bytes: &[u8]) -> std::io::Result<()> {
    if let Ok(meta) = fs::metadata(path) {
        if meta.len() == bytes.len() as u64 {
            return Ok(());
        }
    }
    let tmp = path.with_extension("tmp");
    fs::write(&tmp, bytes)?;
    let _ = fs::rename(&tmp, path).or_else(|_| {
        let _ = fs::remove_file(&tmp);
        fs::write(path, bytes)
    });
    Ok(())
}

fn runtime_root() -> PathBuf {
    let base = std::env::var_os("LOCALAPPDATA")
        .map(PathBuf::from)
        .unwrap_or_else(std::env::temp_dir);
    base.join("mech-toolbox").join("runtime")
}

fn runtime_dir(tag: u64) -> PathBuf {
    runtime_root().join(format!("{tag:016x}"))
}

/// 清理上次原地升级遗留的 `.old` 备份文件（仅处理显式传入的 `.old` 文件）
fn cleanup_previous_old_exe() {
    let Some(old_path_os) = std::env::var_os("MECH_TOOLBOX_CLEANUP_OLD_EXE") else {
        return;
    };
    let old_path = PathBuf::from(old_path_os);
    let is_old = old_path
        .file_name()
        .and_then(|n| n.to_str())
        .map(|s| s.ends_with(".old"))
        .unwrap_or(false);
    if !is_old {
        return;
    }
    for _ in 0..8 {
        if !old_path.exists() || fs::remove_file(&old_path).is_ok() {
            break;
        }
        thread::sleep(Duration::from_millis(150));
    }
}

/// 清理过旧的 runtime 缓存目录（保留当前版本及最近 1 个历史目录）
fn cleanup_stale_runtimes(current_tag: &str) {
    let root = runtime_root();
    let Ok(entries) = fs::read_dir(&root) else {
        return;
    };
    let mut others: Vec<(std::time::SystemTime, PathBuf)> = Vec::new();
    for entry in entries.flatten() {
        let path = entry.path();
        if !path.is_dir() {
            continue;
        }
        if entry.file_name().to_string_lossy() == current_tag {
            continue;
        }
        let mtime = entry
            .metadata()
            .and_then(|m| m.modified())
            .unwrap_or(std::time::UNIX_EPOCH);
        others.push((mtime, path));
    }
    others.sort_by(|a, b| b.0.cmp(&a.0));
    for (_, stale_dir) in others.into_iter().skip(1) {
        let _ = fs::remove_dir_all(stale_dir);
    }
}

fn main() {
    cleanup_previous_old_exe();

    let tag = fnv1a_hash(APP_EXE, WEBVIEW_DLL);
    let tag_str = format!("{tag:016x}");
    let dir = runtime_dir(tag);
    if fs::create_dir_all(&dir).is_err() {
        return;
    }

    let exe_path = dir.join("mech-toolbox-core.exe");
    let dll_path = dir.join("WebView2Loader.dll");
    if ensure_file(&dll_path, WEBVIEW_DLL).is_err() || ensure_file(&exe_path, APP_EXE).is_err() {
        return;
    }

    cleanup_stale_runtimes(&tag_str);

    let mut cmd = Command::new(&exe_path);
    cmd.current_dir(&dir);
    cmd.args(std::env::args_os().skip(1));
    cmd.env_remove("MECH_TOOLBOX_CLEANUP_OLD_EXE");
    if let Ok(self_exe) = std::env::current_exe() {
        cmd.env("MECH_TOOLBOX_LAUNCHER_EXE", &self_exe);
        if let Some(parent) = self_exe.parent() {
            cmd.env("MECH_TOOLBOX_DATA_DIR", parent);
        }
    }
    let _ = cmd.spawn();
}
