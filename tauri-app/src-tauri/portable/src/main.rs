#![windows_subsystem = "windows"]

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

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

fn runtime_dir(tag: u64) -> PathBuf {
    let base = std::env::var_os("LOCALAPPDATA")
        .map(PathBuf::from)
        .unwrap_or_else(std::env::temp_dir);
    base.join("mech-toolbox")
        .join("runtime")
        .join(format!("{tag:016x}"))
}

fn main() {
    let tag = fnv1a_hash(APP_EXE, WEBVIEW_DLL);
    let dir = runtime_dir(tag);
    if fs::create_dir_all(&dir).is_err() {
        return;
    }

    let exe_path = dir.join("mech-toolbox-core.exe");
    let dll_path = dir.join("WebView2Loader.dll");
    if ensure_file(&dll_path, WEBVIEW_DLL).is_err() || ensure_file(&exe_path, APP_EXE).is_err() {
        return;
    }

    let mut cmd = Command::new(&exe_path);
    cmd.current_dir(&dir);
    if let Ok(self_exe) = std::env::current_exe() {
        if let Some(parent) = self_exe.parent() {
            cmd.env("MECH_TOOLBOX_DATA_DIR", parent);
        }
    }
    let _ = cmd.spawn();
}
