#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod commands;
mod din5480;
mod gear;
mod history;
mod span_pin;
mod spline;
mod ui_common;
mod updater;

fn main() {
    tauri::Builder::default()
        .invoke_handler(tauri::generate_handler![
            commands::get_initial_state,
            commands::calc_gear,
            commands::calc_spline,
            commands::calc_din5480,
            commands::calc_span_pin,
            commands::get_din5480_part2_rows,
            commands::get_std_tables,
            commands::save_report_file,
            commands::save_history_entry,
            commands::update_history_store,
            commands::check_for_update,
            commands::download_and_apply_update,
            commands::set_update_preferences,
            commands::open_external_url,
        ])
        .run(tauri::generate_context!())
        .expect("启动机械传动件计算工具箱失败");
}
