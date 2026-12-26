#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod app;
mod din5480;
mod gear;
mod history;
mod span_pin;
mod spline;
mod std_tables_ui;
mod ui_common;

use eframe::egui;

fn main() -> eframe::Result<()> {
    let viewport = egui::ViewportBuilder::default()
        .with_title("机械传动件计算工具箱 — 渐开线圆柱齿轮 · 渐开线花键 · DIN 5480 · 公法线与量棒距")
        .with_inner_size([1280.0, 840.0])
        .with_min_inner_size([960.0, 640.0]);

    let options = eframe::NativeOptions {
        viewport,
        ..Default::default()
    };

    eframe::run_native(
        "mech-toolbox",
        options,
        Box::new(|cc| Ok(Box::new(app::ToolboxApp::new(cc)))),
    )
}
