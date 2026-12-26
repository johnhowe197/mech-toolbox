fn main() {
    println!("cargo:rerun-if-changed=../target/release/mech-toolbox-tauri.exe");
    println!("cargo:rerun-if-changed=../target/release/WebView2Loader.dll");
    println!("cargo:rerun-if-changed=../icons/icon.ico");
    let mut res = tauri_winres::WindowsResource::new();
    res.set_icon("../icons/icon.ico");
    let _ = res.compile();
}
