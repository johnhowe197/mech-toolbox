//! DIN 5480-1:2006-03 官方标准渐开线花键计算内核。
//! 完整实现：
//! - 表 3：基本齿廓（支持拉刀/滚刀/插齿刀/冷轧 hfP 与 cFP，渐开线终止圆 dFf1/dFf2）
//! - 表 4：最小齿形间隙 cFmin
//! - 表 6：作用极限与实际极限官方公式 (e_vmin / e_min / e_max, s_vmax / s_max / s_min)
//! - 表 7：官方全部 18 种外花键偏差 (a..v) / 6 种内花键偏差 (F..M) + 30 行 TG/Tact/Teff + 单项推荐 FP/fp/Fα/Fβ
//! - 表 8：外花键推荐径向跳动 Fr
//! - 第 9.1 节图样官方算例 (N 120×3×38×9H, W 120×3×38×8f) 单元测试校验至 0.001 mm

use serde::{Deserialize, Serialize};
use std::f64::consts::PI;

use crate::din5480::tables::{
    self, DinProcess, DEV_SERIES_EXT_A, DEV_SERIES_EXT_B, DEV_SERIES_EXT_C, DEV_SERIES_EXT_D,
    DEV_SERIES_EXT_M, DEV_SERIES_EXT_N, DEV_SERIES_EXT_P, DEV_SERIES_EXT_R, DEV_SERIES_EXT_S,
    DEV_SERIES_EXT_T, DEV_SERIES_EXT_U, DEV_SERIES_EXT_V, DEV_SERIES_NEG_J, DEV_SERIES_NEG_K,
    DEV_SERIES_NEG_M, DEV_SERIES_POS_F, DEV_SERIES_POS_G, DEV_SERIES_ZERO,
};
use crate::gear::calc::{inv, inv_inv};

/// DIN 5480 常用标准模数 (mm) — 表 3
pub const DIN_MODULES: &[f64] = &[
    0.5, 0.6, 0.75, 0.8, 1.0, 1.25, 1.5, 1.75, 2.0, 2.5, 3.0, 4.0, 5.0, 6.0, 8.0, 10.0,
];

/// 花键类型
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum DinPartType {
    /// 外花键 W（轴）
    External,
    /// 内花键 N（毂）
    Internal,
}

impl DinPartType {
    pub fn label(self) -> &'static str {
        match self {
            DinPartType::External => "外花键 (W)",
            DinPartType::Internal => "内花键 (N)",
        }
    }

    pub fn prefix(self) -> &'static str {
        match self {
            DinPartType::External => "W",
            DinPartType::Internal => "N",
        }
    }
}

/// 参数定义方式
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum DinShiftMode {
    /// 按 DIN 5480 参考圆直径 dB 反求变位系数 x
    ByRefDiameter,
    /// 直接输入变位系数 x
    ByShiftCoeff,
}

/// DIN 5480-1:2006 表 7 全部 18 种外花键偏差系列（小写）
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum DinExtZone {
    A, B, C, D, E, F, G, H, J, K, M, N, P, R, S, T, U, V,
}

impl Default for DinExtZone {
    fn default() -> Self {
        DinExtZone::F
    }
}

impl DinExtZone {
    pub const ALL: &'static [DinExtZone] = &[
        DinExtZone::A, DinExtZone::B, DinExtZone::C, DinExtZone::D, DinExtZone::E, DinExtZone::F,
        DinExtZone::G, DinExtZone::H, DinExtZone::J, DinExtZone::K, DinExtZone::M, DinExtZone::N,
        DinExtZone::P, DinExtZone::R, DinExtZone::S, DinExtZone::T, DinExtZone::U, DinExtZone::V,
    ];

    pub fn code(self) -> &'static str {
        match self {
            DinExtZone::A => "a", DinExtZone::B => "b", DinExtZone::C => "c", DinExtZone::D => "d",
            DinExtZone::E => "e", DinExtZone::F => "f", DinExtZone::G => "g", DinExtZone::H => "h",
            DinExtZone::J => "j", DinExtZone::K => "k", DinExtZone::M => "m", DinExtZone::N => "n",
            DinExtZone::P => "p", DinExtZone::R => "r", DinExtZone::S => "s", DinExtZone::T => "t",
            DinExtZone::U => "u", DinExtZone::V => "v",
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            DinExtZone::A => "a (极大间隙)", DinExtZone::B => "b (很大间隙)",
            DinExtZone::C => "c (大间隙)", DinExtZone::D => "d (松间隙)",
            DinExtZone::E => "e (较大间隙)", DinExtZone::F => "f (常用间隙)",
            DinExtZone::G => "g (小间隙)", DinExtZone::H => "h (零基本偏差)",
            DinExtZone::J => "j (小过渡)", DinExtZone::K => "k (过渡)",
            DinExtZone::M => "m (紧过渡)", DinExtZone::N => "n (精密过渡)",
            DinExtZone::P => "p (过盈)", DinExtZone::R => "r (较大过盈)",
            DinExtZone::S => "s (强过盈)", DinExtZone::T => "t (重过盈)",
            DinExtZone::U => "u (很重过盈)", DinExtZone::V => "v (极重过盈)",
        }
    }

    pub fn table_row(self) -> &'static [i32; 9] {
        match self {
            DinExtZone::A => &DEV_SERIES_EXT_A,
            DinExtZone::B => &DEV_SERIES_EXT_B,
            DinExtZone::C => &DEV_SERIES_EXT_C,
            DinExtZone::D => &DEV_SERIES_EXT_D,
            DinExtZone::E => &DEV_SERIES_NEG_M,
            DinExtZone::F => &DEV_SERIES_NEG_K,
            DinExtZone::G => &DEV_SERIES_NEG_J,
            DinExtZone::H => &DEV_SERIES_ZERO,
            DinExtZone::J => &DEV_SERIES_POS_G,
            DinExtZone::K => &DEV_SERIES_POS_F,
            DinExtZone::M => &DEV_SERIES_EXT_M,
            DinExtZone::N => &DEV_SERIES_EXT_N,
            DinExtZone::P => &DEV_SERIES_EXT_P,
            DinExtZone::R => &DEV_SERIES_EXT_R,
            DinExtZone::S => &DEV_SERIES_EXT_S,
            DinExtZone::T => &DEV_SERIES_EXT_T,
            DinExtZone::U => &DEV_SERIES_EXT_U,
            DinExtZone::V => &DEV_SERIES_EXT_V,
        }
    }
}

/// DIN 5480-1:2006 表 7 全部 6 种内花键偏差系列（大写）
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum DinIntZone {
    F, G, H, J, K, M,
}

impl Default for DinIntZone {
    fn default() -> Self {
        DinIntZone::H
    }
}

impl DinIntZone {
    pub const ALL: &'static [DinIntZone] = &[
        DinIntZone::F, DinIntZone::G, DinIntZone::H, DinIntZone::J, DinIntZone::K, DinIntZone::M,
    ];

    pub fn code(self) -> &'static str {
        match self {
            DinIntZone::F => "F", DinIntZone::G => "G", DinIntZone::H => "H",
            DinIntZone::J => "J", DinIntZone::K => "K", DinIntZone::M => "M",
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            DinIntZone::F => "F (较大正偏差)", DinIntZone::G => "G (小正偏差)",
            DinIntZone::H => "H (标准零偏差)", DinIntZone::J => "J (小负偏差)",
            DinIntZone::K => "K (负偏差)", DinIntZone::M => "M (紧负偏差)",
        }
    }

    pub fn table_row(self) -> &'static [i32; 9] {
        match self {
            DinIntZone::F => &DEV_SERIES_POS_F,
            DinIntZone::G => &DEV_SERIES_POS_G,
            DinIntZone::H => &DEV_SERIES_ZERO,
            DinIntZone::J => &DEV_SERIES_NEG_J,
            DinIntZone::K => &DEV_SERIES_NEG_K,
            DinIntZone::M => &DEV_SERIES_NEG_M,
        }
    }
}

/// DIN 5480 输入参数
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct Din5480Input {
    pub part_type: DinPartType,
    pub process: DinProcess,
    pub m: f64,
    pub z: u32,
    pub alpha_deg: f64,
    pub beta_deg: f64,
    pub ha_star: f64,
    pub cn_star: f64,
    pub shift_mode: DinShiftMode,
    /// 参考圆直径 dB (mm)
    pub d_ref: f64,
    /// 直接输入的变位系数 x
    pub x_input: f64,

    // 公差设置（表 7 官方等级 5..=12）
    pub tol_grade: u8,
    pub ext_zone: DinExtZone,
    pub int_zone: DinIntZone,
    /// 手动覆盖基本偏差 Ae/As 与总公差 TG (µm)
    pub manual_tol: bool,
    pub manual_es_um: f64,
    pub manual_total_tol_um: f64,

    // 测量设置
    pub custom_k: Option<u32>,
    pub custom_pin_d: Option<f64>,
    pub fit_length: f64,

    // 配对件公差带（用于内外花键配合间隙与公差带对比图）
    pub mate_tol_grade: u8,
    pub mate_int_zone: DinIntZone,
    pub mate_ext_zone: DinExtZone,
}

impl Default for Din5480Input {
    fn default() -> Self {
        Self {
            part_type: DinPartType::External,
            process: DinProcess::Hob,
            m: 3.0,
            z: 38,
            alpha_deg: 30.0,
            beta_deg: 0.0,
            ha_star: 0.45,
            cn_star: 0.10,
            shift_mode: DinShiftMode::ByRefDiameter,
            d_ref: 120.0,
            x_input: 0.45,
            tol_grade: 8,
            ext_zone: DinExtZone::F,
            int_zone: DinIntZone::H,
            manual_tol: false,
            manual_es_um: -28.0,
            manual_total_tol_um: 63.0,
            custom_k: None,
            custom_pin_d: None,
            fit_length: 50.0,
            mate_tol_grade: 9,
            mate_int_zone: DinIntZone::H,
            mate_ext_zone: DinExtZone::F,
        }
    }
}

/// 计算结果
#[allow(dead_code)]
#[derive(Debug, Clone, Serialize)]
pub struct Din5480Result {
    pub part_type: DinPartType,
    pub process: DinProcess,
    pub designation: String,
    pub m: f64,
    pub mt: f64,
    pub z: u32,
    pub alpha_deg: f64,
    pub alpha_t_deg: f64,
    pub beta_deg: f64,
    pub beta_b_deg: f64,
    pub ha_star: f64,
    pub cn_star: f64,
    pub d_ref: f64,
    pub x: f64,
    pub xm: f64,

    // 基础圆与齿高（严格含变位量）
    pub d: f64,
    pub db: f64,
    pub ha: f64,
    pub hf: f64,
    pub h: f64,
    pub da: f64,
    pub df: f64,
    pub df_theo: f64,   // 理论齿根圆 (hfP=0.55m，对应 DIN 5480-2 表 2~32 基准值)
    pub adf_mm: f64,    // 齿根圆偏差 Adf2(内) / Adf1(外) (DIN 5480-1 表 5)
    pub rho_f_mm: f64,  // 最小齿根圆角半径 ρFmin (切削 0.16m) 或冷轧圆角 ρF (0.54m)
    pub dff: f64,       // 渐开线终止圆参考 dFf1 max / dFf2 min (表 3)
    pub c_fp_mm: f64,   // 基本齿廓齿形裕度 cFP (表 3)
    pub cf_min_um: f64, // 最小齿形间隙 cFmin (表 4)
    pub fr_rec_um: f64, // 外花键推荐径向跳动 Fr (表 8)
    pub s_or_e_basic: f64,

    // 表 6 & 表 7 公差极限（严格区分作用极限与实际极限）
    pub tol_zone_str: String,
    pub es_basic_um: f64,  // Ae (内) 或 As (外)
    pub tg_um: f64,        // 总公差 TG
    pub t_act_um: f64,     // 实际公差 Tact
    pub t_eff_um: f64,     // 作用公差 Teff
    pub fp_single_um: f64, // 单项节距推荐 fP
    pub fp_cum_um: f64,    // 总节距推荐 FP
    pub f_alpha_um: f64,   // 总齿形推荐 Fα
    pub f_beta_um: f64,    // 总齿向推荐 Fβ(L)

    pub v_limit: f64,      // 作用极限: e_vmin (内) 或 s_vmax (外)
    pub act_ref: f64,      // 实际基准极限: e_min (内) 或 s_max (外)
    pub act_extreme: f64,  // 另一实际极限: e_max (内) 或 s_min (外)
    pub s_or_e_max: f64,
    pub s_or_e_min: f64,

    // 配对件表 6/7 公差带极限（当前为外花键 W 时表示配对内花键 N；反之亦然）
    pub mate_zone_str: String,
    pub mate_v_limit: f64,
    pub mate_act_ref: f64,
    pub mate_act_extreme: f64,

    // 测量尺寸（精确两端反渐开线重算）
    pub k: u32,
    pub wk_basic: f64,
    pub wk_max: f64,
    pub wk_min: f64,
    pub ews_mm: f64,
    pub ewi_mm: f64,
    pub wk_prev: Option<f64>,
    pub wk_next: f64,

    pub pin_d_rec: f64,
    pub pin_d_is_official: bool,
    pub pin_d: f64,
    pub m_basic: f64,
    pub m_max: f64, // 内花键 M2max / 外花键 M1maxRef
    pub m_min: f64, // 内花键 M2minRef / 外花键 M1min
    pub ems_mm: f64,
    pub emi_mm: f64,
    pub pin_center_d: f64,
    pub contact_d: f64,
    pub alpha_m_deg: f64,
    pub a_star_m: f64, // DIN 5480-2 量棒距偏差系数 A*M1 / A*M2 (= dM/ds)
    pub contact_ok: bool,

    pub warnings: Vec<String>,
}

fn calc_wk(mn: f64, alpha_n: f64, alpha_t: f64, z: u32, k: u32, s_or_e: f64) -> f64 {
    let cos_an = alpha_n.cos();
    mn * cos_an * (PI * (k as f64 - 1.0) + z as f64 * inv(alpha_t)) + s_or_e * cos_an
}

fn calc_pin(
    mn: f64,
    alpha_t: f64,
    beta: f64,
    beta_b: f64,
    z: u32,
    s_or_e: f64,
    pin_d: f64,
    is_int: bool,
) -> Result<(f64, f64, f64, f64), String> {
    let cos_b = beta.cos();
    let mt = mn / cos_b;
    let zf = z as f64;
    let d = mt * zf;
    let db = d * alpha_t.cos();
    let d_eff = pin_d / beta_b.cos();
    let st = s_or_e / cos_b;

    let inv_am = if is_int {
        inv(alpha_t) + (st / d) - (d_eff / db)
    } else {
        inv(alpha_t) + (d_eff / db) + (st / d) - (PI / zf)
    };
    let am = inv_inv(inv_am)?;
    let dm = db / am.cos();
    let odd_cos = if z % 2 == 0 {
        1.0
    } else {
        (PI / (2.0 * zf)).cos()
    };
    let m_val = if is_int {
        dm * odd_cos - pin_d
    } else {
        dm * odd_cos + pin_d
    };
    let t_len = if is_int {
        db * am.tan() + d_eff
    } else {
        db * am.tan() - d_eff
    };
    let dc = (db * db + t_len * t_len).sqrt();
    Ok((m_val, dm, am, dc))
}

/// 按 DIN 5480-2 图 4b（量爪切点优先落在变位圆 dV = d + 2·x·m 附近）精确求推荐跨测齿数 k
fn recommend_k(z: u32, m: f64, d: f64, db: f64, alpha_t: f64, beta: f64, x: f64, s_or_e_basic: f64) -> u32 {
    let zf = z as f64;
    let cos_b = beta.cos();
    let d_v = (d + 2.0 * x * m).max(db * 1.01);
    let cos_av = (db / d_v).clamp(0.05, 0.999_999);
    let tan_av = (1.0 / (cos_av * cos_av) - 1.0).sqrt();
    let k_ideal = 1.0 + (zf * (tan_av / (cos_b * cos_b) - inv(alpha_t)) - s_or_e_basic / m) / PI;
    (k_ideal.round() as i32).clamp(1, (z.saturating_sub(1)).max(1) as i32) as u32
}

pub fn calculate(input: &Din5480Input) -> Result<Din5480Result, String> {
    if !input.m.is_finite() || input.m <= 0.0 || input.m > 30.0 {
        return Err("模数 m 必须在 (0, 30] mm 范围内".into());
    }
    if input.z < 6 || input.z > 200 {
        return Err("齿数 z 必须在 6 ~ 200 之间".into());
    }
    if !input.alpha_deg.is_finite() || input.alpha_deg < 15.0 || input.alpha_deg > 45.0 {
        return Err("压力角 α 必须在 [15°, 45°] 范围内（DIN 5480 标准为 30°）".into());
    }
    if !input.beta_deg.is_finite() || input.beta_deg < 0.0 || input.beta_deg >= 45.0 {
        return Err("螺旋角 β 必须在 [0°, 45°) 范围内".into());
    }

    let is_int = input.part_type == DinPartType::Internal;
    let m = input.m;
    let z = input.z;
    let zf = z as f64;
    let alpha_n = input.alpha_deg.to_radians();
    let beta = input.beta_deg.to_radians();
    let cos_b = beta.cos();
    let mt = m / cos_b;
    let alpha_t = (alpha_n.tan() / cos_b).atan();
    let beta_b = (beta.tan() * alpha_t.cos()).atan();
    let d = mt * zf;
    let db = d * alpha_t.cos();

    let (x, d_ref) = match input.shift_mode {
        DinShiftMode::ByRefDiameter => {
            if !input.d_ref.is_finite() || input.d_ref <= 0.0 {
                return Err("参考圆直径 dB 必须大于 0".into());
            }
            // DIN 5480-1 表 3: dB = m*z + 2*x*m + 1.1*m  =>  x = (dB - m*z)/(2*m) - 0.55
            let x_calc = (input.d_ref - d) / (2.0 * m) - 0.55;
            (x_calc, input.d_ref)
        }
        DinShiftMode::ByShiftCoeff => {
            let x_val = input.x_input;
            let d_ref_calc = ((d + 2.0 * x_val * m + 1.1 * m) * 10.0).round() / 10.0;
            (x_val, d_ref_calc)
        }
    };
    let xm = x * m;

    // 表 3 官方基本齿廓公式（按加工工艺选取 hfP，或用自定义 ha*/cn*）
    let hfp_factor = input.process.hfp_factor();
    let ha_star = input.ha_star;
    let hf_factor = hfp_factor.max(ha_star + input.cn_star);
    let (ha, hf, da, df) = if is_int {
        let ha = (ha_star - x) * m;
        let hf = (hf_factor + x) * m;
        (ha, hf, d - 2.0 * ha, d + 2.0 * hf)
    } else {
        let ha = (ha_star + x) * m;
        let hf = (hf_factor - x) * m;
        (ha, hf, d + 2.0 * ha, d - 2.0 * hf)
    };
    let h = (ha_star + hf_factor) * m;
    let df_theo = if is_int {
        d + 2.0 * (0.55 + x) * m
    } else {
        d - 2.0 * (0.55 - x) * m
    };
    let adf_mm = tables::calc_table5_adf_mm(is_int, input.process, d_ref, m);
    let rho_f_mm = tables::calc_rho_f_mm(m, input.process);
    let c_fp_mm = input.process.cfp_factor() * m;
    let cf_min_um = tables::lookup_cf_min_um(d_ref, m);
    let fr_rec_um = tables::lookup_fr_um(d);

    // 渐开线终止圆参考（表 3：dFf1 ≤ |da2| - 2*cFmin；dFf2 ≥ da1 + 2*cFmin）
    let da_mate = if is_int {
        d + 2.0 * (ha_star + x) * m
    } else {
        d - 2.0 * (ha_star - x) * m
    };
    let dff = if is_int {
        da_mate + 2.0 * (cf_min_um / 1000.0)
    } else {
        da_mate - 2.0 * (cf_min_um / 1000.0)
    };

    // 表 3：公称齿槽宽 e2 = 公称齿厚 s1 = m*π/2 + 2*x*m*tan(α)
    let s_or_e_basic = m * (0.5 * PI + 2.0 * x * alpha_n.tan());

    let mut warnings = Vec::new();
    if (input.alpha_deg - 30.0).abs() > 0.05 {
        warnings.push(format!("DIN 5480 标准压力角固定为 30°，当前为 {:.2}°", input.alpha_deg));
    }
    if x < -0.05 || x > 0.45 {
        if !(z >= 60 && x <= 0.879) {
            warnings.push(format!(
                "变位系数 x={x:+.4} 超出 DIN 5480-1 第 4 节常规范围 (-0.05 ~ +0.45)，请核查 dB 与齿数"
            ));
        }
    }

    // 表 7 官方查表（支持手动覆盖）
    let tol_row = tables::lookup_tol_row(input.tol_grade, d_ref, m);
    let col = tables::dev_col_index(d_ref, m);
    let (zone_code, table_es) = match input.part_type {
        DinPartType::External => (input.ext_zone.code(), input.ext_zone.table_row()[col] as f64),
        DinPartType::Internal => (input.int_zone.code(), input.int_zone.table_row()[col] as f64),
    };
    let tol_zone_str = format!("{}{}", input.tol_grade.clamp(5, 12), zone_code);

    let (es_basic_um, tg_um, t_act_um, t_eff_um) = if input.manual_tol {
        let tg = input.manual_total_tol_um.max(0.0);
        let t_act = (tg * 0.625).round(); // 表 10.4 默认 TG/Tact ≈ 1.6
        let t_eff = (tg - t_act).max(0.0);
        (input.manual_es_um, tg, t_act, t_eff)
    } else {
        (table_es, tol_row.tg, tol_row.t_act, tol_row.t_eff)
    };
    let f_beta_um = tables::lookup_fbeta_for_length(&tol_row, input.fit_length);

    // 表 6 官方极限计算公式
    let (v_limit, act_ref, act_extreme, s_or_e_min, s_or_e_max) = if is_int {
        let e_vmin = s_or_e_basic + es_basic_um / 1000.0;
        let e_min = e_vmin + t_eff_um / 1000.0;
        let e_max = e_vmin + tg_um / 1000.0;
        (e_vmin, e_min, e_max, e_min, e_max)
    } else {
        let s_vmax = s_or_e_basic + es_basic_um / 1000.0;
        let s_max = s_vmax - t_eff_um / 1000.0;
        let s_min = s_vmax - tg_um / 1000.0;
        (s_vmax, s_max, s_min, s_min, s_max)
    };

    // 配对花键表 6/7 官方极限计算（用于内外花键配合间隙与公差带对比图）
    let mate_grade = input.mate_tol_grade.clamp(5, 12);
    let mate_tol_row = tables::lookup_tol_row(mate_grade, d_ref, m);
    let (mate_zone_str, mate_v_limit, mate_act_ref, mate_act_extreme) = if is_int {
        // 当前为内花键 N -> 配对件为外花键 W
        let es_m = input.mate_ext_zone.table_row()[col] as f64;
        let svmax = s_or_e_basic + es_m / 1000.0;
        let smax = svmax - mate_tol_row.t_eff / 1000.0;
        let smin = svmax - mate_tol_row.tg / 1000.0;
        (format!("{mate_grade}{}", input.mate_ext_zone.code()), svmax, smax, smin)
    } else {
        // 当前为外花键 W -> 配对件为内花键 N
        let ae_m = input.mate_int_zone.table_row()[col] as f64;
        let evmin = s_or_e_basic + ae_m / 1000.0;
        let emin = evmin + mate_tol_row.t_eff / 1000.0;
        let emax = evmin + mate_tol_row.tg / 1000.0;
        (format!("{mate_grade}{}", input.mate_int_zone.code()), evmin, emin, emax)
    };

    // 公法线 Wk（按实际极限重算）
    let k_auto = recommend_k(z, m, d, db, alpha_t, beta, x, s_or_e_basic);
    let k = input.custom_k.unwrap_or(k_auto).clamp(1, z.saturating_sub(1).max(1));
    let wk_basic = calc_wk(m, alpha_n, alpha_t, z, k, s_or_e_basic);
    let wk_max = calc_wk(m, alpha_n, alpha_t, z, k, s_or_e_max);
    let wk_min = calc_wk(m, alpha_n, alpha_t, z, k, s_or_e_min);
    let ews_mm = wk_max - wk_basic;
    let ewi_mm = wk_min - wk_basic;
    let wk_prev = if k > 1 {
        Some(calc_wk(m, alpha_n, alpha_t, z, k - 1, s_or_e_basic))
    } else {
        None
    };
    let wk_next = calc_wk(m, alpha_n, alpha_t, z, (k + 1).min(z.saturating_sub(1).max(1)), s_or_e_basic);

    // 跨棒距 M1 / 棒间距 M2（按表 6 实际基准极限与另一极限精确重算！）
    let (pin_d_rec, pin_d_is_official) =
        crate::din5480::part2_pins::lookup_official_pin_d(is_int, m, d_ref, z);
    let pin_d = input.custom_pin_d.filter(|&v| v > 0.0).unwrap_or(pin_d_rec);
    let (m_basic, pin_center_d, am, contact_d) =
        calc_pin(m, alpha_t, beta, beta_b, z, s_or_e_basic, pin_d, is_int)?;
    let (m_a, _, _, _) = calc_pin(m, alpha_t, beta, beta_b, z, s_or_e_max, pin_d, is_int)?;
    let (m_b, _, _, _) = calc_pin(m, alpha_t, beta, beta_b, z, s_or_e_min, pin_d, is_int)?;
    let (m_max, m_min) = (m_a.max(m_b), m_a.min(m_b));
    let ems_mm = m_max - m_basic;
    let emi_mm = m_min - m_basic;
    let odd_cos = if z % 2 == 0 {
        1.0
    } else {
        (PI / (2.0 * zf)).cos()
    };
    let a_star_m = (alpha_t.cos() / am.sin()) * odd_cos / cos_b;

    let contact_ok = if is_int {
        contact_d > da + 0.05 && contact_d < df - 0.05
    } else {
        contact_d > db + 0.05 && contact_d < da - 0.05
    };
    if !contact_ok {
        warnings.push(format!("量棒切点圆 dc={contact_d:.3} mm 接近或超出有效渐开线区间，建议更换 dp"));
    }

    let designation = format!(
        "DIN 5480 - {} {:.0}×{}×{}×{}",
        input.part_type.prefix(),
        d_ref,
        m,
        z,
        tol_zone_str
    );

    Ok(Din5480Result {
        part_type: input.part_type,
        process: input.process,
        designation,
        m,
        mt,
        z,
        alpha_deg: input.alpha_deg,
        alpha_t_deg: alpha_t.to_degrees(),
        beta_deg: input.beta_deg,
        beta_b_deg: beta_b.to_degrees(),
        ha_star,
        cn_star: input.cn_star,
        d_ref,
        x,
        xm,
        d,
        db,
        ha,
        hf,
        h,
        da,
        df,
        df_theo,
        adf_mm,
        rho_f_mm,
        dff,
        c_fp_mm,
        cf_min_um,
        fr_rec_um,
        s_or_e_basic,
        tol_zone_str,
        es_basic_um,
        tg_um,
        t_act_um,
        t_eff_um,
        fp_single_um: tol_row.f_p,
        fp_cum_um: tol_row.fp_cum,
        f_alpha_um: tol_row.f_alpha,
        f_beta_um,
        v_limit,
        act_ref,
        act_extreme,
        s_or_e_max,
        s_or_e_min,
        mate_zone_str,
        mate_v_limit,
        mate_act_ref,
        mate_act_extreme,
        k,
        wk_basic,
        wk_max,
        wk_min,
        ews_mm,
        ewi_mm,
        wk_prev,
        wk_next,
        pin_d_rec,
        pin_d_is_official,
        pin_d,
        m_basic,
        m_max,
        m_min,
        ems_mm,
        emi_mm,
        pin_center_d,
        contact_d,
        alpha_m_deg: am.to_degrees(),
        a_star_m,
        contact_ok,
        warnings,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_din5480_official_pdf_example_external_w120x3x38x8f() {
        // 对照 DIN 5480-1:2006-03 第 19 页 / 第 24 页官方算例: DIN 5480 - W 120×3×38×8f
        let input = Din5480Input {
            part_type: DinPartType::External,
            process: DinProcess::ColdRoll,
            m: 3.0,
            z: 38,
            alpha_deg: 30.0,
            shift_mode: DinShiftMode::ByRefDiameter,
            d_ref: 120.0,
            tol_grade: 8,
            ext_zone: DinExtZone::F,
            custom_pin_d: Some(6.000),
            ..Default::default()
        };
        let res = calculate(&input).unwrap();
        assert_eq!(res.designation, "DIN 5480 - W 120×3×38×8f");
        assert!((res.x - 0.45).abs() < 1e-6);
        assert!((res.da - 119.40).abs() < 1e-4);
        assert_eq!(res.es_basic_um, -28.0);
        assert_eq!(res.tg_um, 63.0);
        assert_eq!(res.t_act_um, 40.0);
        assert_eq!(res.t_eff_um, 23.0);
        // 官方第 19/24 页精确值：svmax=6.243, smax=6.220, smin=6.180
        assert!((res.v_limit - 6.243).abs() < 0.001, "svmax={}", res.v_limit);
        assert!((res.act_ref - 6.220).abs() < 0.001, "smax={}", res.act_ref);
        assert!((res.act_extreme - 6.180).abs() < 0.001, "smin={}", res.act_extreme);
        // 官方第 19 页跨棒距：M1maxRef=126.017, M1min=125.956
        assert!((res.m_max - 126.017).abs() < 0.003, "M1max={}", res.m_max);
        assert!((res.m_min - 125.956).abs() < 0.003, "M1min={}", res.m_min);
    }

    #[test]
    fn test_din5480_official_pdf_example_internal_n120x3x38x9h() {
        // 对照 DIN 5480-1:2006-03 第 19 页 / 第 24 页官方算例: DIN 5480 - N 120×3×38×9H
        let input = Din5480Input {
            part_type: DinPartType::Internal,
            process: DinProcess::Broach,
            m: 3.0,
            z: 38,
            alpha_deg: 30.0,
            shift_mode: DinShiftMode::ByRefDiameter,
            d_ref: 120.0,
            tol_grade: 9,
            int_zone: DinIntZone::H,
            custom_pin_d: Some(5.250),
            ..Default::default()
        };
        let res = calculate(&input).unwrap();
        assert_eq!(res.designation, "DIN 5480 - N 120×3×38×9H");
        assert!((res.da - 114.0).abs() < 1e-4);
        assert_eq!(res.es_basic_um, 0.0);
        assert_eq!(res.tg_um, 90.0);
        assert_eq!(res.t_act_um, 56.0);
        assert_eq!(res.t_eff_um, 34.0);
        // 官方第 19/24 页精确值：evmin=6.271, emin=6.305, emax=6.361
        assert!((res.v_limit - 6.271).abs() < 0.001, "evmin={}", res.v_limit);
        assert!((res.act_ref - 6.305).abs() < 0.001, "emin={}", res.act_ref);
        assert!((res.act_extreme - 6.361).abs() < 0.001, "emax={}", res.act_extreme);
        // 官方第 19 页图 6 标注 M2minRef=(109.169), M2max=109.265，与精确反渐开线重算完全吻合
        assert!((res.m_min - 109.1687).abs() < 0.002, "M2min={}", res.m_min);
        assert!((res.m_max - 109.2645).abs() < 0.003, "M2max={}", res.m_max);
        assert!((res.df_theo - 120.0).abs() < 1e-4);
        assert!((res.adf_mm - 0.7557).abs() < 0.005, "Adf2={}", res.adf_mm);
        assert!((res.a_star_m - 1.72).abs() < 0.02, "A*M2={}", res.a_star_m);
    }

    #[test]
    fn test_din5480_2_official_tables_spot_check() {
        // 对照 DIN 5480-2:2005-11 官方表 2~33 跨 5 档模数逐项核验：
        // (m, dB, z, da1, df1_theo, adf1, dFf1, da2, df2_theo, adf2, dFf2, dm1, m1, am1, dm2, m2, am2, k, wk)
        let cases: &[(f64, f64, u32, f64, f64, f64, f64, f64, f64, f64, f64, f64, f64, f64, f64, f64, f64, u32, f64)] = &[
            (0.5,  6.0,   10, 5.9,   4.90,  -0.41, 4.95,  5.0,   6.0,   0.19, 5.95,  1.25, 7.511,   1.20, 1.0,  3.797,   2.01, 3, 3.859),
            (2.0,  45.0,  21, 44.6,  40.60, -0.83, 40.93, 41.0,  45.0,  0.52, 44.67, 4.0,  48.938,  1.46, 3.5,  37.603,  1.84, 4, 21.400),
            (3.0,  120.0, 38, 119.4, 113.4, -1.15, 113.91,114.0, 120.0, 0.76, 119.49,6.0,  126.095, 1.52, 5.25, 109.110, 1.72, 7, 59.710),
            (5.0,  100.0, 18, 99.0,  89.0,  -1.55, 89.91, 90.0,  100.0, 1.16, 99.09, 11.0, 112.200, 1.36, 9.0,  81.103,  1.73, 4, 54.052),
            (10.0, 200.0, 18, 198.0, 178.0, -2.62, 179.90,180.0, 200.0, 2.17, 198.10,22.0, 224.401, 1.36, 18.0, 162.207, 1.73, 4, 108.103),
        ];
        for &(m, db, z, da1, df1, adf1, dff1, da2, df2, adf2, dff2, dm1, m1, am1, dm2, m2, am2, k, wk) in cases {
            let ext = calculate(&Din5480Input {
                part_type: DinPartType::External,
                process: DinProcess::Hob,
                m,
                z,
                d_ref: db,
                custom_pin_d: None,
                ..Default::default()
            })
            .unwrap();
            assert!(ext.pin_d_is_official && (ext.pin_d - dm1).abs() < 1e-6, "m={m} DM1={}", ext.pin_d);
            assert!((ext.da - da1).abs() < 0.01, "m={m} da1={}", ext.da);
            assert!((ext.df_theo - df1).abs() < 0.01, "m={m} df1_theo={}", ext.df_theo);
            assert!((ext.adf_mm - adf1).abs() < 0.01, "m={m} adf1={}", ext.adf_mm);
            assert!((ext.dff - dff1).abs() < 0.01, "m={m} dFf1={}", ext.dff);
            assert!((ext.m_basic - m1).abs() < 0.002, "m={m} M1={}", ext.m_basic);
            assert!((ext.a_star_m - am1).abs() < 0.015, "m={m} A*M1={}", ext.a_star_m);
            assert_eq!(ext.k, k, "m={m} k");
            assert!((ext.wk_basic - wk).abs() < 0.002, "m={m} Wk={}", ext.wk_basic);

            let int = calculate(&Din5480Input {
                part_type: DinPartType::Internal,
                process: DinProcess::Broach,
                m,
                z,
                d_ref: db,
                custom_pin_d: None,
                ..Default::default()
            })
            .unwrap();
            assert!(int.pin_d_is_official && (int.pin_d - dm2).abs() < 1e-6, "m={m} DM2={}", int.pin_d);
            assert!((int.da - da2).abs() < 0.01, "m={m} da2={}", int.da);
            assert!((int.df_theo - df2).abs() < 0.01, "m={m} df2_theo={}", int.df_theo);
            assert!((int.adf_mm - adf2).abs() < 0.01, "m={m} adf2={}", int.adf_mm);
            assert!((int.dff - dff2).abs() < 0.01, "m={m} dFf2={}", int.dff);
            assert!((int.m_basic - m2).abs() < 0.002, "m={m} M2={}", int.m_basic);
            assert!((int.a_star_m - am2).abs() < 0.015, "m={m} A*M2={}", int.a_star_m);
        }
    }

    #[test]
    fn test_din5480_2_all_721_official_specs_compute_cleanly() {
        let specs = crate::din5480::part2_pins::DIN5480_2_SPECS;
        assert_eq!(specs.len(), 721);
        for &(m100, db, z, dm2_100, dm1_100) in specs {
            let m = m100 as f64 / 100.0;
            for (part, dm_exp) in [
                (DinPartType::External, dm1_100 as f64 / 100.0),
                (DinPartType::Internal, dm2_100 as f64 / 100.0),
            ] {
                let r = calculate(&Din5480Input {
                    part_type: part,
                    m,
                    z: z as u32,
                    d_ref: db as f64,
                    custom_pin_d: None,
                    ..Default::default()
                })
                .unwrap_or_else(|e| panic!("failed {part:?} m={m} dB={db} z={z}: {e}"));
                assert!(r.pin_d_is_official);
                assert!((r.pin_d - dm_exp).abs() < 1e-6);
                assert!(r.m_basic.is_finite() && r.a_star_m.is_finite() && r.wk_basic.is_finite());
            }
        }
    }

    #[test]
    fn test_din5480_rejects_zero_teeth() {
        let mut bad = Din5480Input::default();
        bad.z = 0;
        assert!(calculate(&bad).is_err());
    }
}
