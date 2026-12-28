//! Tauri v2 前后端 IPC 命令：封装全部经过 37 项单测验证的纯 Rust 工程计算内核。

use serde::Serialize;
use tauri::Emitter;

use crate::din5480::calc::{self as din_calc, Din5480Input, Din5480Result, DinPartType};
use crate::din5480::part2_pins::DIN5480_2_SPECS;
use crate::din5480::report as din_report;
use crate::din5480::tables::{
    self as din_tbl, DinProcess, DinTolRow, DEV_SERIES_EXT_A, DEV_SERIES_EXT_B, DEV_SERIES_EXT_C,
    DEV_SERIES_EXT_D, DEV_SERIES_EXT_M, DEV_SERIES_EXT_N, DEV_SERIES_EXT_P, DEV_SERIES_EXT_R,
    DEV_SERIES_EXT_S, DEV_SERIES_EXT_T, DEV_SERIES_EXT_U, DEV_SERIES_EXT_V, DEV_SERIES_NEG_J,
    DEV_SERIES_NEG_K, DEV_SERIES_NEG_M, DEV_SERIES_POS_F, DEV_SERIES_POS_G, DEV_SERIES_ZERO,
    DIN5480_1_TABLE1_MODS, DIN5480_1_TABLE1_ROWS, DIN5480_1_TABLE2_MODS, DIN5480_1_TABLE2_ROWS,
    DIN5480_2_TABLE1, DIN_TOL_TABLE, TABLE_CF_MIN,
};
use crate::gear::calc::{self as gear_calc, GearInput, GearResult};
use crate::gear::gb10095::{
    self as gb88, AccuracyInput, AccuracyResult, TABLE_FA_CENTER, TABLE_FF, TABLE_FPB, TABLE_FPT,
    TABLE_FP_CUM, TABLE_FR_88, TABLE_FW_88, TABLE_F_BETA,
};
use crate::gear::report as gear_report;
use crate::history::{HistoryPayload, SessionState, StoreData};
use crate::span_pin::calc::{self as sp_calc, SpanPinInput, SpanPinResult};
use crate::span_pin::report as sp_report;
use crate::spline::calc::{self as spline_calc, SplineInput, SplineResult};
use crate::spline::gb3478_2008::{
    TABLE22_FBETA_UM, TABLE23_ESV_UM, TABLE24_RADIAL_DEV_UM, TABLE25_IT_UM, TABLE_B1_FR_UM,
};
use crate::spline::report as spline_report;
use crate::updater::{
    self, ApplyUpdateResult, UpdateCheckResponse, UpdateState, CURRENT_VERSION,
};

#[derive(Serialize)]
pub struct InitialStateResponse {
    pub defaults: SessionState,
    pub store: StoreData,
    pub store_path: String,
    pub app_version: String,
    pub update_auto_check: bool,
}

#[derive(Serialize)]
pub struct GearCalcResponse {
    pub result: GearResult,
    pub acc: AccuracyResult,
    pub txt_report: String,
    pub csv_report: String,
    pub md_row_1: usize,
    pub md_row_2: usize,
}

#[derive(Serialize)]
pub struct SplineCalcResponse {
    pub result: SplineResult,
    pub txt_report: String,
    pub csv_report: String,
}

#[derive(Serialize)]
pub struct Din5480CalcResponse {
    pub result: Din5480Result,
    pub txt_report: String,
    pub csv_report: String,
    pub dev_col_idx: usize,
    pub db_band_idx: usize,
    pub mod_band_idx: usize,
    pub tg_row_idx: usize,
}

#[derive(Serialize)]
pub struct SpanPinCalcResponse {
    pub result: SpanPinResult,
    pub txt_report: String,
    pub csv_report: String,
}

#[derive(Serialize)]
pub struct DinPart2RowDto {
    pub db: u16,
    pub z: u16,
    pub d: f64,
    pub db_circ: f64,
    pub xm: f64,
    pub e2: f64,
    pub df2: f64,
    pub adf2: f64,
    pub dff2: f64,
    pub da2: f64,
    pub da1: f64,
    pub dff1: f64,
    pub df1: f64,
    pub adf1: f64,
    pub dm2: f64,
    pub m2: f64,
    pub a_star_m2: f64,
    pub dm1: f64,
    pub m1: f64,
    pub a_star_m1: f64,
    pub k: u32,
    pub wk: f64,
}

#[derive(Serialize)]
pub struct ThresholdRowDto {
    pub bound: f64,
    pub vals: Vec<f64>,
}

#[derive(Serialize)]
pub struct DinDevRowDto {
    pub ext_code: &'static str,
    pub int_code: &'static str,
    pub vals: [i32; 9],
}

#[derive(Serialize)]
pub struct DinPrefRowDto {
    pub db: u32,
    pub cells: Vec<&'static str>,
}

#[derive(Serialize)]
pub struct Din2Table1RowDto {
    pub m: f64,
    pub rho_f_min: &'static str,
    pub rho_f_cold: &'static str,
    pub a_star_wk: &'static str,
}

#[derive(Serialize)]
pub struct StdTablesPayload {
    pub gb88_fp: Vec<ThresholdRowDto>,
    pub gb88_fw: Vec<ThresholdRowDto>,
    pub gb88_fbeta: Vec<ThresholdRowDto>,
    pub gb88_fa: Vec<ThresholdRowDto>,
    pub gb88_fr: Vec<[f64; 12]>,
    pub gb88_ff: Vec<[f64; 12]>,
    pub gb88_fpt: Vec<[f64; 12]>,
    pub gb88_fpb: Vec<[f64; 12]>,
    pub gb3478_t22_fbeta: Vec<[f64; 6]>,
    pub gb3478_t23_esv: Vec<[i32; 6]>,
    pub gb3478_t24_die: Vec<[[i32; 3]; 3]>,
    pub gb3478_t25_it: Vec<[i32; 3]>,
    pub gb3478_b1_fr: Vec<[[i32; 4]; 4]>,
    pub din_t1_mods: Vec<f64>,
    pub din_t1_rows: Vec<DinPrefRowDto>,
    pub din_t2_mods: Vec<f64>,
    pub din_t2_rows: Vec<DinPrefRowDto>,
    pub din_t4_cfmin: Vec<[f64; 3]>,
    pub din_t7_dev: Vec<DinDevRowDto>,
    pub din_t7_tg: Vec<DinTolRow>,
    pub din2_t1: Vec<Din2Table1RowDto>,
}

#[tauri::command]
pub fn get_initial_state() -> InitialStateResponse {
    let path = StoreData::storage_path();
    let store = StoreData::load_from_path(&path);
    let upd_state = UpdateState::load();
    InitialStateResponse {
        defaults: SessionState::default(),
        store,
        store_path: path.display().to_string(),
        app_version: CURRENT_VERSION.to_string(),
        update_auto_check: upd_state.auto_check,
    }
}

#[tauri::command]
pub fn calc_gear(input: GearInput, acc_input: AccuracyInput) -> Result<GearCalcResponse, String> {
    let result = gear_calc::calculate(&input)?;
    let acc = gb88::calculate_accuracy(
        result.mn,
        result.alpha_n_deg,
        result.a_prime,
        result.g1.d,
        result.g1.b,
        result.g2.d,
        result.g2.b,
        &acc_input,
    );
    let txt_report = gear_report::generate_text_report(&input, &result, &acc);
    let csv_report = gear_report::generate_csv_report(&result, &acc);
    let md_row_1 = gb88::md_row_index(result.mn, result.g1.d);
    let md_row_2 = gb88::md_row_index(result.mn, result.g2.d);
    Ok(GearCalcResponse {
        result,
        acc,
        txt_report,
        csv_report,
        md_row_1,
        md_row_2,
    })
}

#[tauri::command]
pub fn calc_spline(input: SplineInput) -> Result<SplineCalcResponse, String> {
    let result = spline_calc::calculate(&input)?;
    let txt_report = spline_report::generate_text_report(&input, &result);
    let csv_report = spline_report::generate_csv_report(&result);
    Ok(SplineCalcResponse {
        result,
        txt_report,
        csv_report,
    })
}

#[tauri::command]
pub fn calc_din5480(input: Din5480Input) -> Result<Din5480CalcResponse, String> {
    let result = din_calc::calculate(&input)?;
    let txt_report = din_report::generate_text_report(&result);
    let csv_report = din_report::generate_csv_report(&result);
    let dev_col_idx = din_tbl::dev_col_index(result.d_ref, result.m);
    let db_band_idx = din_tbl::db_band(result.d_ref);
    let mod_band_idx = din_tbl::mod_band(result.m);
    let tg_row_idx = ((input.tol_grade.clamp(5, 12) as usize - 5) * 3 + db_band_idx + mod_band_idx)
        .min(DIN_TOL_TABLE.len() - 1);
    Ok(Din5480CalcResponse {
        result,
        txt_report,
        csv_report,
        dev_col_idx,
        db_band_idx,
        mod_band_idx,
        tg_row_idx,
    })
}

#[tauri::command]
pub fn calc_span_pin(input: SpanPinInput) -> Result<SpanPinCalcResponse, String> {
    let result = sp_calc::calculate(&input)?;
    let txt_report = sp_report::generate_text_report(&result);
    let csv_report = sp_report::generate_csv_report(&result);
    Ok(SpanPinCalcResponse {
        result,
        txt_report,
        csv_report,
    })
}

#[tauri::command]
pub fn get_din5480_part2_rows(m100: u16) -> Vec<DinPart2RowDto> {
    let m = m100 as f64 / 100.0;
    let mut rows = Vec::new();
    for &(sm, db, z, _, _) in DIN5480_2_SPECS {
        if sm != m100 {
            continue;
        }
        let ext = din_calc::calculate(&Din5480Input {
            part_type: DinPartType::External,
            process: DinProcess::Hob,
            m,
            z: z as u32,
            d_ref: db as f64,
            custom_pin_d: None,
            ..Default::default()
        });
        let int = din_calc::calculate(&Din5480Input {
            part_type: DinPartType::Internal,
            process: DinProcess::Broach,
            m,
            z: z as u32,
            d_ref: db as f64,
            custom_pin_d: None,
            ..Default::default()
        });
        if let (Ok(e), Ok(i)) = (ext, int) {
            rows.push(DinPart2RowDto {
                db,
                z,
                d: e.d,
                db_circ: e.db,
                xm: e.xm,
                e2: e.s_or_e_basic,
                df2: i.df_theo,
                adf2: i.adf_mm,
                dff2: i.dff,
                da2: i.da,
                da1: e.da,
                dff1: e.dff,
                df1: e.df_theo,
                adf1: e.adf_mm,
                dm2: i.pin_d,
                m2: i.m_basic,
                a_star_m2: i.a_star_m,
                dm1: e.pin_d,
                m1: e.m_basic,
                a_star_m1: e.a_star_m,
                k: e.k,
                wk: e.wk_basic,
            });
        }
    }
    rows
}

#[tauri::command]
pub fn get_std_tables() -> StdTablesPayload {
    let to_thr12 = |t: &[(f64, [f64; 12])]| -> Vec<ThresholdRowDto> {
        t.iter().map(|&(bound, vals)| ThresholdRowDto { bound, vals: vals.to_vec() }).collect()
    };
    let to_thr6 = |t: &[(f64, [f64; 6])]| -> Vec<ThresholdRowDto> {
        t.iter().map(|&(bound, vals)| ThresholdRowDto { bound, vals: vals.to_vec() }).collect()
    };
    let din_dev_raw: &[(&str, &str, [i32; 9])] = &[
        ("v", "—", DEV_SERIES_EXT_V),
        ("u", "—", DEV_SERIES_EXT_U),
        ("t", "—", DEV_SERIES_EXT_T),
        ("s", "—", DEV_SERIES_EXT_S),
        ("r", "—", DEV_SERIES_EXT_R),
        ("p", "—", DEV_SERIES_EXT_P),
        ("n", "—", DEV_SERIES_EXT_N),
        ("m", "—", DEV_SERIES_EXT_M),
        ("k", "F", DEV_SERIES_POS_F),
        ("j", "G", DEV_SERIES_POS_G),
        ("h", "H", DEV_SERIES_ZERO),
        ("g", "J", DEV_SERIES_NEG_J),
        ("f", "K", DEV_SERIES_NEG_K),
        ("e", "M", DEV_SERIES_NEG_M),
        ("d", "—", DEV_SERIES_EXT_D),
        ("c", "—", DEV_SERIES_EXT_C),
        ("b", "—", DEV_SERIES_EXT_B),
        ("a", "—", DEV_SERIES_EXT_A),
    ];
    StdTablesPayload {
        gb88_fp: to_thr12(TABLE_FP_CUM),
        gb88_fw: to_thr12(TABLE_FW_88),
        gb88_fbeta: to_thr12(TABLE_F_BETA),
        gb88_fa: to_thr6(TABLE_FA_CENTER),
        gb88_fr: TABLE_FR_88.to_vec(),
        gb88_ff: TABLE_FF.to_vec(),
        gb88_fpt: TABLE_FPT.to_vec(),
        gb88_fpb: TABLE_FPB.to_vec(),
        gb3478_t22_fbeta: TABLE22_FBETA_UM.to_vec(),
        gb3478_t23_esv: TABLE23_ESV_UM.to_vec(),
        gb3478_t24_die: TABLE24_RADIAL_DEV_UM.to_vec(),
        gb3478_t25_it: TABLE25_IT_UM.to_vec(),
        gb3478_b1_fr: TABLE_B1_FR_UM.to_vec(),
        din_t1_mods: DIN5480_1_TABLE1_MODS.to_vec(),
        din_t1_rows: DIN5480_1_TABLE1_ROWS
            .iter()
            .map(|&(db, cells)| DinPrefRowDto {
                db,
                cells: cells.to_vec(),
            })
            .collect(),
        din_t2_mods: DIN5480_1_TABLE2_MODS.to_vec(),
        din_t2_rows: DIN5480_1_TABLE2_ROWS
            .iter()
            .map(|&(db, cells)| DinPrefRowDto {
                db,
                cells: cells.to_vec(),
            })
            .collect(),
        din_t4_cfmin: TABLE_CF_MIN.to_vec(),
        din_t7_dev: din_dev_raw
            .iter()
            .map(|&(ext_code, int_code, vals)| DinDevRowDto {
                ext_code,
                int_code,
                vals,
            })
            .collect(),
        din_t7_tg: DIN_TOL_TABLE.to_vec(),
        din2_t1: DIN5480_2_TABLE1
            .iter()
            .map(|&(m, rho_f_min, rho_f_cold, a_star_wk)| Din2Table1RowDto {
                m,
                rho_f_min,
                rho_f_cold,
                a_star_wk,
            })
            .collect(),
    }
}

#[tauri::command]
pub fn save_report_file(
    default_name: String,
    ext: String,
    content: String,
) -> Result<Option<String>, String> {
    let picked = rfd::FileDialog::new()
        .set_file_name(&default_name)
        .add_filter(ext.to_uppercase(), &[ext.as_str()])
        .save_file();
    if let Some(path) = picked {
        std::fs::write(&path, content).map_err(|e| format!("保存失败: {e}"))?;
        Ok(Some(path.display().to_string()))
    } else {
        Ok(None)
    }
}

#[tauri::command]
pub fn save_history_entry(summary: String, payload: HistoryPayload) -> Result<StoreData, String> {
    let path = StoreData::storage_path();
    let mut store = StoreData::load_from_path(&path);
    store.push_entry(summary, payload);
    store.save_to_path(&path)?;
    Ok(store)
}

#[tauri::command]
pub fn update_history_store(store: StoreData) -> Result<(), String> {
    let path = StoreData::storage_path();
    store.save_to_path(&path)
}

#[tauri::command]
pub async fn check_for_update() -> Result<UpdateCheckResponse, String> {
    tauri::async_runtime::spawn_blocking(updater::check_for_update_blocking)
        .await
        .map_err(|e| format!("检查更新任务异常: {e}"))?
}

#[tauri::command]
pub async fn download_and_apply_update(
    app: tauri::AppHandle,
    info: UpdateCheckResponse,
) -> Result<ApplyUpdateResult, String> {
    let app_for_emit = app.clone();
    let res = tauri::async_runtime::spawn_blocking(move || {
        updater::download_and_apply_blocking(&info, |ev| {
            let _ = app_for_emit.emit("update-progress", &ev);
        })
    })
    .await
    .map_err(|e| format!("升级任务异常: {e}"))??;

    if res.mode == "restarted" {
        let app_to_exit = app.clone();
        std::thread::spawn(move || {
            std::thread::sleep(std::time::Duration::from_millis(200));
            app_to_exit.exit(0);
        });
    }
    Ok(res)
}

#[tauri::command]
pub fn set_update_preferences(
    auto_check: Option<bool>,
    skipped_version: Option<String>,
    clear_skipped: Option<bool>,
) -> Result<UpdateState, String> {
    let mut st = UpdateState::load();
    if let Some(v) = auto_check {
        st.auto_check = v;
    }
    if clear_skipped == Some(true) {
        st.skipped_version = None;
    } else if let Some(skip) = skipped_version {
        st.skipped_version = Some(skip);
    }
    st.save()?;
    Ok(st)
}

#[tauri::command]
pub fn open_external_url(url: String) -> Result<(), String> {
    updater::open_https_url(&url)
}
