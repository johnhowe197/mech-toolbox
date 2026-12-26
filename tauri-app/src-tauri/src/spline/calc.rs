//! 渐开线花键几何尺寸、公差配合（GB/T 3478.1—2008 / 1995 & JASO）、量棒距、公法线、齿隙及强度计算内核。

use serde::{Deserialize, Serialize};
use std::f64::consts::PI;

use crate::spline::db_data::{self, JasoRow, ESV_TABLE, FR4_TABLE, FR5_TABLE, FR6_TABLE, FR7_TABLE};
use crate::spline::gb3478_2008::{self, FrGrade, GB2008_MODULES};

/// GB/T 3478.1-1995 常用标准模数
pub const GB_MODULES: &[f64] = &[
    0.5, 0.75, 1.0, 1.25, 1.5, 1.75, 2.0, 2.5, 3.0, 3.5, 4.0, 5.0, 6.0, 8.0, 10.0,
];

/// 计算标准
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum SplineStandard {
    /// 中国现行国标 GB/T 3478.1—2008 (ISO 4156-1:2005, MOD)
    Gb3478_2008,
    /// 中国旧版国标 GB/T 3478.1—1995 (兼容原库 datahj.xdb)
    #[serde(alias = "Gb3478")]
    Gb3478_1995,
    /// 日本汽车渐开线花键标准 JASO (源自原库 datahj.xdb)
    Jaso,
}

impl SplineStandard {
    pub fn label(self) -> &'static str {
        match self {
            SplineStandard::Gb3478_2008 => "GB/T 3478.1—2008",
            SplineStandard::Gb3478_1995 => "GB/T 3478.1—1995",
            SplineStandard::Jaso => "日本汽车花键 (JASO)",
        }
    }

    pub fn modules(self) -> &'static [f64] {
        match self {
            SplineStandard::Gb3478_2008 => GB2008_MODULES,
            SplineStandard::Gb3478_1995 => GB_MODULES,
            SplineStandard::Jaso => db_data::JASO_MODULES,
        }
    }
}

/// 齿根形式
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum RootForm {
    /// 平齿根 (P)
    Flat,
    /// 圆齿根 (R)
    Fillet,
}

impl RootForm {
    pub fn label(self) -> &'static str {
        match self {
            RootForm::Flat => "平齿根",
            RootForm::Fillet => "圆齿根",
        }
    }

    pub fn code(self) -> &'static str {
        match self {
            RootForm::Flat => "P",
            RootForm::Fillet => "R",
        }
    }
}

/// GB/T 3478 外花键基本偏差类别（2008 版表 23 含 k/js/h/f/e/d）
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ExtFitClass {
    K,
    Js,
    H,
    F,
    E,
    D,
}

impl ExtFitClass {
    pub const ALL: &'static [ExtFitClass] = &[
        ExtFitClass::K,
        ExtFitClass::Js,
        ExtFitClass::H,
        ExtFitClass::F,
        ExtFitClass::E,
        ExtFitClass::D,
    ];

    pub fn label(self) -> &'static str {
        match self {
            ExtFitClass::K => "k (过渡/小过盈, 2008)",
            ExtFitClass::Js => "js (对称过渡)",
            ExtFitClass::H => "h (零偏差/微隙)",
            ExtFitClass::F => "f (一般滑动)",
            ExtFitClass::E => "e (较大间隙)",
            ExtFitClass::D => "d (大间隙)",
        }
    }

    pub fn short(self) -> &'static str {
        match self {
            ExtFitClass::K => "k",
            ExtFitClass::Js => "js",
            ExtFitClass::H => "h",
            ExtFitClass::F => "f",
            ExtFitClass::E => "e",
            ExtFitClass::D => "d",
        }
    }
}

/// JASO 外花键配合类别 (a/b/c/d)
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum JasoFitClass {
    A,
    B,
    C,
    D,
}

impl JasoFitClass {
    pub const ALL: &'static [JasoFitClass] = &[
        JasoFitClass::A,
        JasoFitClass::B,
        JasoFitClass::C,
        JasoFitClass::D,
    ];

    pub fn label(self) -> &'static str {
        match self {
            JasoFitClass::A => "a 级 (大间隙)",
            JasoFitClass::B => "b 级 (常用滑动)",
            JasoFitClass::C => "c 级 (紧密过渡)",
            JasoFitClass::D => "d 级 (过盈/固定)",
        }
    }
}

/// 强度计算输入模式
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum LoadInputMode {
    PowerSpeed,
    Torque,
}

/// 输入参数集
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct SplineInput {
    pub standard: SplineStandard,
    pub m: f64,
    pub z: u32,
    pub alpha_deg: f64,
    pub root_form: RootForm,
    /// 变位系数 x（通常 0）
    pub x: f64,
    /// 齿侧间隙系数（附加减薄系数，通常 0）
    pub backlash_factor: f64,
    /// 公差等级（4 / 5 / 6 / 7）
    pub tol_grade: u8,
    /// GB/T 3478 外花键配合类别
    pub ext_fit: ExtFitClass,
    /// JASO 外花键配合类别
    pub jaso_fit: JasoFitClass,
    /// 花键配合长度 L (mm)
    pub fit_length: f64,
    /// GB/T 3478.1—2008：是否按表 7~21 基准长度 g = D/2 计算综合公差 λ
    pub use_std_lambda_len: bool,
    /// GB/T 3478.1—2008 附录 B 表 B.1：齿圈径向跳动公差 Fr 等级 (A~D)
    pub fr_grade: FrGrade,
    /// 是否手动输入 GB/T 3478.1 单项偏差 (Fp/Fα/Fβ) 与加工公差 T (mm)
    pub manual_spline_dev: bool,
    pub manual_fp_mm: f64,
    pub manual_ff_mm: f64,
    pub manual_fbeta_mm: f64,
    pub manual_t_mm: f64,
    /// 图号（可选，用于报告）
    pub int_drawing_no: String,
    pub ext_drawing_no: String,

    // 测量自定义
    pub custom_pin_int: Option<f64>,
    pub custom_pin_ext: Option<f64>,
    pub custom_k: Option<u32>,

    // 承载能力 / 强度计算
    pub load_mode: LoadInputMode,
    pub power_kw: f64,
    pub speed_rpm: f64,
    pub torque_nm: f64,
    /// 使用系数 KA
    pub ka: f64,
    /// 载荷分布不均匀系数 Km
    pub km: f64,
    /// 齿间载荷分配系数 K_alpha
    pub k_alpha: f64,
    /// 较弱材料抗拉强度 σb (MPa)
    pub sigma_b_mpa: f64,
    /// 较弱材料屈服强度 σs (MPa)
    pub sigma_s_mpa: f64,
    /// 是否为重载/滑动工况（影响许用挤压应力）
    pub is_sliding_under_load: bool,
}

impl Default for SplineInput {
    fn default() -> Self {
        Self {
            standard: SplineStandard::Gb3478_2008,
            m: 1.5,
            z: 20,
            alpha_deg: 30.0,
            root_form: RootForm::Flat,
            x: 0.0,
            backlash_factor: 0.0,
            tol_grade: 5,
            ext_fit: ExtFitClass::F,
            jaso_fit: JasoFitClass::B,
            fit_length: 28.0,
            use_std_lambda_len: true,
            fr_grade: FrGrade::B,
            manual_spline_dev: false,
            manual_fp_mm: 0.045,
            manual_ff_mm: 0.032,
            manual_fbeta_mm: 0.016,
            manual_t_mm: 0.040,
            int_drawing_no: String::new(),
            ext_drawing_no: String::new(),
            custom_pin_int: None,
            custom_pin_ext: None,
            custom_k: None,
            load_mode: LoadInputMode::Torque,
            power_kw: 15.0,
            speed_rpm: 1500.0,
            torque_nm: 350.0,
            ka: 1.25,
            km: 1.2,
            k_alpha: 1.15,
            sigma_b_mpa: 800.0,
            sigma_s_mpa: 550.0,
            is_sliding_under_load: false,
        }
    }
}

/// 强度校核结果
#[derive(Debug, Clone, Serialize)]
pub struct StrengthResult {
    pub torque_nm: f64,
    pub power_kw: f64,
    pub speed_rpm: f64,
    /// 有效接触齿高 h_w (mm)
    pub contact_height_mm: f64,
    /// 计算齿面挤压应力 σ_p (MPa)
    pub crush_stress_mpa: f64,
    /// 许用挤压应力 [σ_p] (MPa)
    pub allow_crush_mpa: f64,
    /// 挤压安全系数
    pub crush_sf: f64,
    /// 齿根剪切应力 τ (MPa)
    pub shear_stress_mpa: f64,
    /// 许用剪切应力 [τ] (MPa)
    pub allow_shear_mpa: f64,
    /// 剪切安全系数
    pub shear_sf: f64,
    /// 轴心扭转切应力 τ_t (MPa)（按外花键小径估算）
    pub torsion_stress_mpa: f64,
    pub crush_ok: bool,
    pub shear_ok: bool,
}

/// 完整计算结果
#[derive(Debug, Clone, Serialize)]
pub struct SplineResult {
    pub standard: SplineStandard,
    pub m: f64,
    pub z: u32,
    pub alpha_deg: f64,
    pub root_form: RootForm,
    pub x: f64,
    pub designation_int: String,
    pub designation_ext: String,
    pub designation_pair: String,

    // 基础直径 (mm)
    pub d: f64,       // 分度圆直径 D
    pub db: f64,      // 基圆直径 Db
    pub p: f64,       // 齿距 p
    pub cf_mm: f64,   // 齿形裕度 CF = 0.1m

    // 内花键几何 (mm)
    pub dei: f64,     // 内花键大径 Dei min
    pub dei_max: f64, // 内花键大径 Dei max (2008: +IT12)
    pub dii: f64,     // 内花键小径 Dii min
    pub dii_max: f64, // 内花键小径 Dii max (2008: +H10/11/12)
    pub dii_it_grade: &'static str, // "10" / "11" / "12"
    pub dfei_max: f64,// 内花键渐开线终止圆 DFi min (2008: m(z+1|0.9|0.8)+2CF)
    pub e_basic: f64, // 基本齿槽宽 E
    pub ri_min_mm: f64, // 内花键齿根圆弧最小曲率半径

    // 外花键几何 (mm)
    pub dee: f64,     // 外花键大径 Dee max
    pub dee_min: f64, // 外花键大径 Dee min (2008: -IT10/11/12)
    pub die: f64,     // 外花键小径 Die max
    pub die_min: f64, // 外花键小径 Die min (2008: -IT12)
    pub dfee_min: f64,// 外花键渐开线起始圆最大值 DFe max (2008 表 3 精确式)
    pub s_basic: f64, // 基本齿厚 S
    pub re_min_mm: f64, // 外花键齿根圆弧最小曲率半径

    // 公差与齿隙 (mm / µm) — 严格区分作用极限与实际极限 (GB/T 3478.1 第 6 / 10 章)
    pub esv_um: f64,       // 外花键基本偏差 esv (µm)
    pub fp_mm: f64,        // 齿距累积公差 Fp (mm)
    pub ff_mm: f64,        // 齿廓/齿形公差 Fα (ff) (mm)
    pub fbeta_mm: f64,     // 用于 λ 计算的齿向公差 Fβ (mm)
    pub fbeta_actual_mm: f64, // 实际配合长度 L 对应的 Fβ (mm)
    pub fbeta_table22_um: f64,// 表 22 查表值 (µm)
    pub total_tol_mm: f64, // 总公差 T+λ (mm)
    pub mach_tol_mm: f64,  // 加工公差 T (mm)
    pub lambda_mm: f64,    // 综合公差 λ = 0.6*sqrt(Fp²+Fα²+Fβ²) (mm)
    pub ev_min: f64,       // 内花键作用齿槽宽最小 Ev min (= E_basic)
    pub ev_max: f64,       // 内花键作用齿槽宽最大 Ev max (= E_max - λ)
    pub e_min: f64,        // 内花键实际齿槽宽最小 E min (= E_basic + λ, 对应 MRe min)
    pub e_max: f64,        // 内花键实际齿槽宽最大 E max (= E_basic + T + λ, 对应 MRe max)
    pub sv_max: f64,       // 外花键作用齿厚最大 Sv max (= S_basic + esv)
    pub sv_min: f64,       // 外花键作用齿厚最小 Sv min (= S_min + λ)
    pub s_max: f64,        // 外花键实际齿厚最大 S max (= Sv max - λ, 对应 Me max)
    pub s_min: f64,        // 外花键实际齿厚最小 S min (= Sv max - T - λ, 对应 Me min)
    pub cv_min_um: f64,    // 最小作用齿隙 (µm)
    pub cv_max_um: f64,    // 最大实际齿隙 (µm)
    pub c_eff_min_um: f64, // 最小实际齿隙（含附加齿隙系数）(µm)
    pub esv_table_ref: [i32; 3],
    pub esv_2008_row: [i32; 6],
    pub fr_table_val_mm: f64,
    pub fr_b1_um: i32,

    // 内外花键测量尺寸 (mm)
    pub pin_int_rec: f64,
    pub pin_int_formula_mm: Option<f64>,
    pub pin_int: f64,
    pub mi_basic: f64,
    pub mi_max: f64,
    pub mi_min: f64,
    pub mi_coeff_k: f64,

    pub pin_ext_rec: f64,
    pub pin_ext_formula_mm: Option<f64>,
    pub pin_ext: f64,
    pub me_basic: f64,
    pub me_max: f64,
    pub me_min: f64,
    pub me_coeff_k: f64,

    pub k_span: u32,
    pub wk_basic: f64,
    pub wk_max: f64,
    pub wk_min: f64,
    pub wk_prev: Option<f64>,
    pub wk_next: f64,

    // JASO 原始查表行（仅 JASO 且查到时存在）
    pub jaso_row: Option<JasoRow>,
    pub jaso_em_selected: Option<String>,
    pub jaso_ew_selected: Option<String>,

    // 强度校核
    pub strength: StrengthResult,

    pub warnings: Vec<String>,
}

#[inline]
pub fn inv(alpha: f64) -> f64 {
    alpha.tan() - alpha
}

pub fn inv_inv(target: f64) -> Result<f64, String> {
    if !target.is_finite() || target < 0.0 {
        return Err(format!("反渐开线目标值无效: {target:.6}"));
    }
    if target < 1e-15 {
        return Ok(0.0);
    }
    let mut a = if target < 0.01 {
        (3.0 * target).cbrt()
    } else if target < 1.0 {
        (3.0 * target).cbrt() - 0.1 * target
    } else {
        (target + 1.0).atan().max(1.2)
    }
    .clamp(1e-7, PI * 0.5 - 1e-4);

    for _ in 0..80 {
        let t = a.tan();
        let f = t - a - target;
        if f.abs() < 1e-13 {
            return Ok(a);
        }
        let df = t * t;
        if df < 1e-15 {
            break;
        }
        let next = (a - f / df).clamp(1e-9, PI * 0.5 - 1e-6);
        if (next - a).abs() < 1e-13 {
            return Ok(next);
        }
        a = next;
    }
    Err("反渐开线求解未收敛".into())
}

/// 查 GB/T 3478.1-1995 外花键基本偏差表 esv (µm)：[d, e, f]
fn lookup_esv_row(d: f64) -> [i32; 3] {
    const BOUNDS: [f64; 14] = [
        10.0, 18.0, 30.0, 50.0, 80.0, 120.0, 180.0, 250.0, 315.0, 400.0, 500.0, 630.0, 800.0,
        1000.0,
    ];
    let idx = BOUNDS.iter().position(|&b| d <= b).unwrap_or(14);
    ESV_TABLE[idx]
}

/// 查原库 Fr4~Fr7 综合偏差/总公差表 (mm)
/// 表结构：4 模数档 × 4 直径档共 16 行 × 3 配合长度档 (≤30 / ≤80 / >80 mm)
fn lookup_fr_table(m: f64, d: f64, fit_length: f64, grade: u8) -> f64 {
    let table = match grade {
        4 => FR4_TABLE,
        5 => FR5_TABLE,
        6 => FR6_TABLE,
        _ => FR7_TABLE,
    };
    let m_idx = if m <= 1.0 {
        0
    } else if m <= 2.0 {
        1
    } else if m <= 4.0 {
        2
    } else {
        3
    };
    let d_idx = if d <= 25.0 {
        0
    } else if d <= 63.0 {
        1
    } else if d <= 160.0 {
        2
    } else {
        3
    };
    let col = if fit_length <= 30.0 {
        0
    } else if fit_length <= 80.0 {
        1
    } else {
        2
    };
    table[m_idx * 4 + d_idx][col]
}

/// 计算外花键跨棒距 M_e、敏感系数 dMe/dS、接触切点圆直径 d_c 与求解是否成功
fn calc_ext_over_pins(m: f64, z: u32, alpha: f64, s_tooth: f64, pin_d: f64) -> (f64, f64, f64, bool) {
    let zf = z as f64;
    let d = m * zf;
    let db = d * alpha.cos();
    let inv_am = inv(alpha) + (pin_d / db) + (s_tooth / d) - (PI / zf);
    let (am, ok) = match inv_inv(inv_am) {
        Ok(v) => (v, true),
        Err(_) => (alpha, false),
    };
    let dm = db / am.cos();
    let span = if z % 2 == 0 {
        dm
    } else {
        dm * (PI / (2.0 * zf)).cos()
    };
    let me = span + pin_d;
    let t_len = db * am.tan() - pin_d;
    let dc = (db * db + t_len * t_len).sqrt();
    // 灵敏度系数 K = dMe / dS
    let k_sens = if z % 2 == 0 {
        alpha.cos() / am.sin()
    } else {
        alpha.cos() * (PI / (2.0 * zf)).cos() / am.sin()
    };
    (me, k_sens, dc, ok && t_len > 0.0)
}

/// 计算内花键棒间距 M_i、敏感系数 dMi/dE、接触切点圆直径 d_c 与求解是否成功
fn calc_int_between_pins(m: f64, z: u32, alpha: f64, e_space: f64, pin_d: f64) -> (f64, f64, f64, bool) {
    let zf = z as f64;
    let d = m * zf;
    let db = d * alpha.cos();
    // 标准内花键公式: inv(α_Mi) = inv(α) + E/D - d_re/Db
    let inv_am = inv(alpha) + (e_space / d) - (pin_d / db);
    let (am, ok) = match inv_inv(inv_am) {
        Ok(v) => (v, true),
        Err(_) => (alpha, false),
    };
    let dm = db / am.cos();
    let span = if z % 2 == 0 {
        dm
    } else {
        dm * (PI / (2.0 * zf)).cos()
    };
    let mi = span - pin_d;
    let t_len = db * am.tan() + pin_d;
    let dc = (db * db + t_len * t_len).sqrt();
    let k_sens = if z % 2 == 0 {
        alpha.cos() / am.sin()
    } else {
        alpha.cos() * (PI / (2.0 * zf)).cos() / am.sin()
    };
    (mi, k_sens, dc, ok)
}

/// 计算外花键公法线长度 Wk
fn calc_ext_wk(m: f64, z: u32, alpha: f64, s_tooth: f64, k: u32) -> f64 {
    let zf = z as f64;
    let kf = k as f64;
    m * alpha.cos() * (PI * (kf - 1.0) + zf * inv(alpha)) + s_tooth * alpha.cos()
}

/// 推荐公法线跨测齿数 k（按压力角与齿数使切点落在分度圆附近）
fn recommend_spline_k(z: u32, alpha_deg: f64) -> u32 {
    let kf = (z as f64 * alpha_deg / 180.0 + 0.5).round() as i32;
    kf.clamp(1, (z.saturating_sub(1)).max(1) as i32) as u32
}

/// 主计算入口
pub fn calculate(input: &SplineInput) -> Result<SplineResult, String> {
    if !input.m.is_finite() || input.m <= 0.0 || input.m > 30.0 {
        return Err("模数 m 必须在 (0, 30] mm 范围内".into());
    }
    if input.z < 6 || input.z > 200 {
        return Err("齿数 z 必须在 6 ~ 200 之间".into());
    }
    if !input.alpha_deg.is_finite() || input.alpha_deg < 15.0 || input.alpha_deg > 50.0 {
        return Err("压力角 α 必须在 [15°, 50°] 范围内（标准为 30° / 37.5° / 45°）".into());
    }
    if !input.fit_length.is_finite() || input.fit_length <= 0.0 {
        return Err("花键配合长度 L 必须大于 0".into());
    }

    let m = input.m;
    let z = input.z;
    let zf = z as f64;
    let alpha = input.alpha_deg.to_radians();
    let p = PI * m;
    let d = m * zf;
    let db = d * alpha.cos();
    let mut warnings = Vec::new();

    if input.standard == SplineStandard::Gb3478_2008
        || input.standard == SplineStandard::Gb3478_1995
    {
        let is_std_a = (input.alpha_deg - 30.0).abs() < 0.05
            || (input.alpha_deg - 37.5).abs() < 0.05
            || (input.alpha_deg - 45.0).abs() < 0.05;
        if !is_std_a {
            warnings.push(format!(
                "{} 标准压力角为 30° / 37.5° / 45°，当前 α={:.2}° 为非标角度",
                input.standard.label(),
                input.alpha_deg
            ));
        }
        let mods = input.standard.modules();
        if !mods.iter().any(|&gm| (gm - m).abs() < 1e-4) {
            warnings.push(format!(
                "模数 m={m:.3} mm 不在 {} 标准模数序列内",
                input.standard.label()
            ));
        }
        if input.standard == SplineStandard::Gb3478_2008 {
            if (m - 0.25).abs() < 1e-4 && (input.alpha_deg - 45.0).abs() > 0.1 {
                warnings.push("GB/T 3478.1—2008 规定 m=0.25 mm 仅适用于 45° 压力角".into());
            }
            if m >= 2.99 && (input.alpha_deg - 45.0).abs() < 0.1 {
                warnings.push("GB/T 3478.1—2008 规定 45° 压力角标准模数上限为 2.5 mm".into());
            }
            if input.tol_grade < 4 || input.tol_grade > 7 {
                warnings.push("GB/T 3478.1—2008 标准公差等级为 4 ~ 7 级".into());
            }
            if ((input.alpha_deg - 37.5).abs() < 0.5 || (input.alpha_deg - 45.0).abs() < 0.5)
                && input.root_form == RootForm::Flat
            {
                warnings.push(
                    "GB/T 3478.1—2008 中 37.5° / 45° 压力角仅规定圆齿根 (R)，已按标准圆齿根尺寸计算".into(),
                );
            }
        }
        if input.x.abs() > 1e-6 {
            warnings.push(format!(
                "当前变位系数 x={:+.4} 仅作用于基本齿厚/齿槽宽（切向变位），大小径仍按标准模数公式计算",
                input.x
            ));
        }
    } else if db_data::lookup_jaso(m, z).is_none() {
        warnings.push(format!(
            "JASO 内置表仅覆盖标准模数 (0.5~10) 且齿数 z=6..=40，当前 m={m:.2}, z={z} 将按通用公式计算"
        ));
    }

    // 齿高系数、齿根圆弧最小曲率半径与基本大小径 (遵循 GB/T 3478.1—2008 图 2 & 表 3 / 表 26)
    let cf_mm = 0.1 * m;
    let (dei, dii_legacy, dee_basic, die_basic, hs_mm, ri_min_mm, re_min_mm) =
        if (input.alpha_deg - 30.0).abs() < 1.0 {
            let dei = match input.root_form {
                RootForm::Flat => m * (zf + 1.5),
                RootForm::Fillet => m * (zf + 1.8),
            };
            let dii = m * (zf - 1.0);
            let dee = m * (zf + 1.0);
            let (die, rf) = match input.root_form {
                RootForm::Flat => (m * (zf - 1.5), 0.2 * m),
                RootForm::Fillet => (m * (zf - 1.8), 0.4 * m),
            };
            (dei, dii, dee, die, 0.6 * m, rf, rf)
        } else if (input.alpha_deg - 37.5).abs() < 1.0 {
            (
                m * (zf + 1.4),
                m * (zf - 0.9),
                m * (zf + 0.9),
                m * (zf - 1.4),
                0.55 * m,
                0.3 * m,
                0.3 * m,
            )
        } else if (input.alpha_deg - 45.0).abs() < 1.0 {
            (
                m * (zf + 1.2),
                m * (zf - 0.8),
                m * (zf + 0.8),
                m * (zf - 1.2),
                0.50 * m,
                0.25 * m,
                0.25 * m,
            )
        } else {
            let ha_k = 0.5;
            let (hf_k, rf) = if input.root_form == RootForm::Flat {
                (0.75, 0.2 * m)
            } else {
                (0.9, 0.4 * m)
            };
            (
                m * (zf + 2.0 * hf_k),
                m * (zf - 2.0 * ha_k),
                m * (zf + 2.0 * ha_k),
                m * (zf - 2.0 * hf_k),
                0.6 * m,
                rf,
                rf,
            )
        };

    // 变位与齿厚/齿槽宽基本尺寸
    let e_basic = m * (0.5 * PI + 2.0 * input.x * alpha.tan());
    let s_basic = e_basic - input.backlash_factor * m;

    // 查 1995 参考表 (兼容旧版) 与 2008 官方表 (表 22~25 & 表 B.1)
    let esv_row = lookup_esv_row(d);
    let esv_2008_row = gb3478_2008::lookup_esv_row_2008(d);
    let fr_val = lookup_fr_table(m, d, input.fit_length, input.tol_grade.clamp(4, 7));
    let fr_b1_um = gb3478_2008::lookup_fr_b1_um(m, d, input.fr_grade);
    let fbeta_table22_um =
        gb3478_2008::lookup_fbeta_table22_um(input.fit_length, input.tol_grade.clamp(4, 7));

    // 计算公差 (T+λ, λ, Fp, Fα, Fβ, T)
    let (
        fp_mm,
        ff_mm,
        fbeta_mm,
        fbeta_actual_mm,
        lambda_mm,
        total_tol_mm,
        mach_tol_mm,
    ) = if input.manual_spline_dev {
        let fp = input.manual_fp_mm.max(0.0);
        let ff = input.manual_ff_mm.max(0.0);
        let fb = input.manual_fbeta_mm.max(0.0);
        let t_mach = input.manual_t_mm.max(0.0);
        let lam = 0.6 * (fp * fp + ff * ff + fb * fb).sqrt();
        (fp, ff, fb, fb, lam, t_mach + lam, t_mach)
    } else if input.standard == SplineStandard::Gb3478_2008 {
        let r = gb3478_2008::calc_tolerances(
            m,
            z,
            input.fit_length,
            input.tol_grade.clamp(4, 7),
            input.use_std_lambda_len,
        );
        let total = r.t_plus_lambda_um / 1000.0;
        let lam = r.lambda_um / 1000.0;
        let t_mach = (total - lam).max(0.0);
        (
            r.fp_um / 1000.0,
            r.f_alpha_um / 1000.0,
            r.f_beta_um / 1000.0,
            r.f_beta_actual_um / 1000.0,
            lam,
            total,
            t_mach,
        )
    } else {
        // GB/T 3478.1-1995 / JASO 近似
        let grade_scale = 1.6_f64.powi(input.tol_grade.clamp(4, 7) as i32 - 5);
        let fp = ((0.012 + 0.002 * d.sqrt() + 0.003 * m) * grade_scale * 1000.0).round() / 1000.0;
        let ff = ((0.008 + 0.0012 * d.sqrt() + 0.0025 * m) * grade_scale * 1000.0).round() / 1000.0;
        let fb = ((0.005 + 0.0022 * input.fit_length.sqrt()) * grade_scale * 1000.0).round() / 1000.0;
        let t_mach = ((0.015 + 0.008 * m + 0.003 * d.sqrt()) * grade_scale * 1000.0).round() / 1000.0;
        let lam = 0.6 * (fp * fp + ff * ff + fb * fb).sqrt();
        (fp, ff, fb, fb, lam, t_mach + lam, t_mach)
    };

    // 外花键基本偏差 esv (µm)
    let esv_um = match (input.standard, input.ext_fit) {
        (SplineStandard::Gb3478_2008, ExtFitClass::D) => esv_2008_row[0] as f64,
        (SplineStandard::Gb3478_2008, ExtFitClass::E) => esv_2008_row[1] as f64,
        (SplineStandard::Gb3478_2008, ExtFitClass::F) => esv_2008_row[2] as f64,
        (SplineStandard::Gb3478_2008, ExtFitClass::H) => 0.0,
        (SplineStandard::Gb3478_2008, ExtFitClass::Js) => total_tol_mm * 0.5 * 1000.0,
        (SplineStandard::Gb3478_2008, ExtFitClass::K) => esv_2008_row[5] as f64,
        (_, ExtFitClass::D) => esv_row[0] as f64,
        (_, ExtFitClass::E) => esv_row[1] as f64,
        (_, ExtFitClass::F) => esv_row[2] as f64,
        (_, ExtFitClass::H) => 0.0,
        (_, ExtFitClass::Js) => total_tol_mm * 0.5 * 1000.0,
        (_, ExtFitClass::K) => esv_2008_row[5] as f64,
    };
    let esv_mm = esv_um / 1000.0;

    // 极限尺寸计算：严格区分 2008 版表 3 / 表 24 / 表 25 与旧版近似
    let (dei_max, dii, dii_max, dii_it_grade, dfei_max, dee, dee_min, die, die_min, dfee_min) =
        if input.standard == SplineStandard::Gb3478_2008 {
            // 表 3 注 2：所有配合类别的 Dii_min 均按 H/h (esv=0) 取 DFe_max
            let dfe_hh = gb3478_2008::calc_dfe_max(d, db, alpha, hs_mm, 0.0);
            let dfe_fit = gb3478_2008::calc_dfe_max(d, db, alpha, hs_mm, esv_mm);
            let dii_min = dfe_hh + 2.0 * cf_mm;
            let dfi_min = dee_basic + 2.0 * cf_mm;

            // 表 24：d/e/f 的径向偏差 esv/tan(αD)；h/js/k 大径偏差取 0
            let radial_dev_mm = match input.ext_fit {
                ExtFitClass::D => gb3478_2008::lookup_table24_die_dev_um(d, 0, input.alpha_deg)
                    .map(|v| v as f64 / 1000.0)
                    .unwrap_or(esv_mm / alpha.tan()),
                ExtFitClass::E => gb3478_2008::lookup_table24_die_dev_um(d, 1, input.alpha_deg)
                    .map(|v| v as f64 / 1000.0)
                    .unwrap_or(esv_mm / alpha.tan()),
                ExtFitClass::F => gb3478_2008::lookup_table24_die_dev_um(d, 2, input.alpha_deg)
                    .map(|v| v as f64 / 1000.0)
                    .unwrap_or(esv_mm / alpha.tan()),
                ExtFitClass::H | ExtFitClass::Js | ExtFitClass::K => 0.0,
            };
            let die_dev_mm = match input.ext_fit {
                ExtFitClass::Js | ExtFitClass::K => esv_mm / alpha.tan(),
                _ => radial_dev_mm,
            };

            let dee_max = dee_basic + radial_dev_mm;
            let die_max = die_basic + die_dev_mm;

            let it12_dei = gb3478_2008::lookup_it12_um(dei) as f64 / 1000.0;
            let it12_die = gb3478_2008::lookup_it12_um(die_max) as f64 / 1000.0;
            let (it_dii_um, it_label) = gb3478_2008::lookup_it_dii_dee_um(dii_min, m);
            let (it_dee_um, _) = gb3478_2008::lookup_it_dii_dee_um(dee_max, m);

            (
                dei + it12_dei,
                dii_min,
                dii_min + it_dii_um as f64 / 1000.0,
                it_label,
                dfi_min,
                dee_max,
                dee_max - it_dee_um as f64 / 1000.0,
                die_max,
                die_max - it12_die,
                dfe_fit,
            )
        } else {
            let dfei = (dee_basic + 0.1 * m).min(dei - 0.1 * m);
            let dfee = (dii_legacy - 0.1 * m).max(die_basic + 0.1 * m);
            (dei, dii_legacy, dii_legacy, "-", dfei, dee_basic, dee_basic, die_basic, die_basic, dfee)
        };

    if dii <= db && input.alpha_deg < 35.0 {
        warnings.push(format!(
            "注意：内花键小径 Dii={dii:.3} mm 小于或接近基圆 Db={db:.3} mm，请核查渐开线干涉"
        ));
    }

    // 作用极限与实际极限 (GB/T 3478.1 第 6 / 10 章)
    let ev_min = e_basic;
    let e_min = e_basic + lambda_mm;
    let e_max = e_basic + total_tol_mm;
    let ev_max = e_max - lambda_mm;

    let sv_max = s_basic + esv_mm;
    let s_max = sv_max - lambda_mm;
    let s_min = sv_max - total_tol_mm;
    let sv_min = s_min + lambda_mm;

    let cv_min_um = -esv_mm * 1000.0; // 纯配合公差带最小作用齿隙 (不含附加齿隙系数)
    let cv_max_um = (e_max - s_min) * 1000.0;
    let c_eff_min_um = (ev_min - sv_max) * 1000.0; // 含附加齿隙系数 backlash_factor 的最小作用齿隙

    // 推荐量棒直径（2008 版优先按附录 C 第 l 步精确公式，圆整到 0.1/0.05 mm）
    let d_ci_ce = (dee + dii) * 0.5;
    let pin_int_formula_mm = if input.standard == SplineStandard::Gb3478_2008 {
        gb3478_2008::recommend_pin_int_2008(d, db, alpha, e_max, d_ci_ce)
    } else {
        None
    };
    let pin_ext_formula_mm = if input.standard == SplineStandard::Gb3478_2008 {
        gb3478_2008::recommend_pin_ext_2008(z, d, db, alpha, s_min, d_ci_ce)
    } else {
        None
    };

    let pin_round_step = if m < 0.8 { 0.05 } else { 0.1 };
    let round_pin = |v: f64| (v / pin_round_step).round() * pin_round_step;

    let pin_int_rec = pin_int_formula_mm.map(round_pin).unwrap_or_else(|| {
        if (input.alpha_deg - 45.0).abs() < 2.0 {
            (1.60 * m * 100.0).round() / 100.0
        } else {
            (1.44 * m * 100.0).round() / 100.0
        }
    });
    let pin_ext_rec = pin_ext_formula_mm.map(round_pin).unwrap_or_else(|| {
        if (input.alpha_deg - 45.0).abs() < 2.0 {
            (1.728 * m * 100.0).round() / 100.0
        } else {
            (1.92 * m * 100.0).round() / 100.0
        }
    });

    let pin_int = input.custom_pin_int.filter(|&v| v > 0.0).unwrap_or(pin_int_rec);
    let pin_ext = input.custom_pin_ext.filter(|&v| v > 0.0).unwrap_or(pin_ext_rec);

    // 内花键实际棒间距极限对应 E_min / E_max（含综合公差 λ）
    let (mi_basic, mi_k, mi_dc, mi_ok) = calc_int_between_pins(m, z, alpha, e_basic, pin_int);
    let (mi_max, _, _, mi_max_ok) = calc_int_between_pins(m, z, alpha, e_max, pin_int);
    let (mi_min, _, _, mi_min_ok) = calc_int_between_pins(m, z, alpha, e_min, pin_int);
    if !(mi_ok && mi_max_ok && mi_min_ok) || mi_dc <= dii || mi_dc >= dei {
        warnings.push(format!(
            "内花键量棒直径 d_re={pin_int:.3} mm 求解异常或切点圆 d_c={mi_dc:.3} mm 超出有效齿廓 ({dii:.3}~{dei:.3} mm)，建议更换量棒直径"
        ));
    }

    // 外花键实际跨棒距极限对应 S_min / S_max（含综合公差 λ）
    let (me_basic, me_k, me_dc, me_ok) = calc_ext_over_pins(m, z, alpha, s_basic, pin_ext);
    let (me_max, _, _, me_max_ok) = calc_ext_over_pins(m, z, alpha, s_max, pin_ext);
    let (me_min, _, _, me_min_ok) = calc_ext_over_pins(m, z, alpha, s_min, pin_ext);
    if !(me_ok && me_max_ok && me_min_ok) || me_dc <= db || me_dc >= dee {
        warnings.push(format!(
            "外花键量棒直径 d_re={pin_ext:.3} mm 求解异常或切点圆 d_c={me_dc:.3} mm 超出有效齿廓 ({db:.3}~{dee:.3} mm)，建议更换量棒直径"
        ));
    }

    let k_auto = recommend_spline_k(z, input.alpha_deg);
    let k_span = input.custom_k.unwrap_or(k_auto).clamp(1, z.saturating_sub(1).max(1));
    let wk_basic = calc_ext_wk(m, z, alpha, s_basic, k_span);
    let wk_max = calc_ext_wk(m, z, alpha, s_max, k_span);
    let wk_min = calc_ext_wk(m, z, alpha, s_min, k_span);
    let wk_prev = if k_span > 1 {
        Some(calc_ext_wk(m, z, alpha, s_basic, k_span - 1))
    } else {
        None
    };
    let wk_next = calc_ext_wk(m, z, alpha, s_basic, (k_span + 1).min(z.saturating_sub(1).max(1)));

    // JASO 查表
    let jaso_row = if input.standard == SplineStandard::Jaso {
        db_data::lookup_jaso(m, z)
    } else {
        None
    };
    let (jaso_em_selected, jaso_ew_selected) = match jaso_row {
        Some(row) => {
            let em = match input.jaso_fit {
                JasoFitClass::A => row.ema,
                JasoFitClass::B => row.emb,
                JasoFitClass::C => row.emc,
                JasoFitClass::D => row.emd,
            };
            let ew = match input.jaso_fit {
                JasoFitClass::A => row.ewa,
                JasoFitClass::B => row.ewb,
                JasoFitClass::C => row.ewc,
                JasoFitClass::D => row.ewd,
            };
            (Some(em.to_string()), Some(ew.to_string()))
        }
        None => (None, None),
    };

    // 花键标记代号 (GB/T 3478.1—2008 第 12.2 条)
    let profile_code_2008 = if (input.alpha_deg - 30.0).abs() < 0.5 {
        format!("30{}", input.root_form.code())
    } else if (input.alpha_deg - 37.5).abs() < 0.5 {
        "37.5".to_string()
    } else if (input.alpha_deg - 45.0).abs() < 0.5 {
        "45".to_string()
    } else {
        format!("{:.1}{}", input.alpha_deg, input.root_form.code())
    };
    let (designation_int, designation_ext, designation_pair) = match input.standard {
        SplineStandard::Gb3478_2008 => (
            format!(
                "INT {z}z×{m}m×{profile_code_2008}×{}H GB/T 3478.1—2008",
                input.tol_grade
            ),
            format!(
                "EXT {z}z×{m}m×{profile_code_2008}×{}{} GB/T 3478.1—2008",
                input.tol_grade,
                input.ext_fit.short()
            ),
            format!(
                "INT/EXT {z}z×{m}m×{profile_code_2008}×{}H/{}{} GB/T 3478.1—2008",
                input.tol_grade,
                input.tol_grade,
                input.ext_fit.short()
            ),
        ),
        SplineStandard::Gb3478_1995 => (
            format!(
                "INT {z}z×{m}×{}{}×{}H GB/T 3478.1-1995",
                input.alpha_deg,
                input.root_form.code(),
                input.tol_grade
            ),
            format!(
                "EXT {z}z×{m}×{}{}×{}{} GB/T 3478.1-1995",
                input.alpha_deg,
                input.root_form.code(),
                input.tol_grade,
                input.ext_fit.short()
            ),
            format!(
                "INT/EXT {z}z×{m}×{}{}×{}H/{}{} GB/T 3478.1-1995",
                input.alpha_deg,
                input.root_form.code(),
                input.tol_grade,
                input.tol_grade,
                input.ext_fit.short()
            ),
        ),
        SplineStandard::Jaso => (
            format!("INT m{m}×z{z} JASO"),
            format!(
                "EXT m{m}×z{z}-{} JASO",
                match input.jaso_fit {
                    JasoFitClass::A => "a",
                    JasoFitClass::B => "b",
                    JasoFitClass::C => "c",
                    JasoFitClass::D => "d",
                }
            ),
            format!("INT/EXT m{m}×z{z} JASO"),
        ),
    };

    // 承载能力与强度计算
    let (torque_nm, power_kw, speed_rpm) = match input.load_mode {
        LoadInputMode::Torque => {
            let t = input.torque_nm.max(0.0);
            let n = input.speed_rpm.max(1.0);
            (t, t * n / 9550.0, n)
        }
        LoadInputMode::PowerSpeed => {
            let pw = input.power_kw.max(0.0);
            let n = input.speed_rpm.max(1.0);
            (9550.0 * pw / n, pw, n)
        }
    };
    let h_w = ((dee - dii) * 0.5).max(0.1);
    let k_total = input.ka * input.km * input.k_alpha;
    let crush_stress = 2000.0 * torque_nm * k_total / (d * zf * input.fit_length * h_w);
    let shear_stress = 2000.0 * torque_nm * k_total / (d * zf * input.fit_length * s_basic.max(0.1));
    let torsion_stress = 16000.0 * torque_nm * input.ka / (PI * die.max(1.0).powi(3));

    let sigma_b_cap = input.sigma_b_mpa.max(100.0);
    let allow_crush = if input.is_sliding_under_load {
        (input.sigma_s_mpa * 0.12).min(sigma_b_cap * 0.10).max(20.0)
    } else {
        (input.sigma_s_mpa * 0.35).min(sigma_b_cap * 0.28).max(50.0)
    };
    let allow_shear = (input.sigma_s_mpa * 0.32).min(sigma_b_cap * 0.22).max(40.0);
    let allow_torsion = (input.sigma_s_mpa * 0.25).min(sigma_b_cap * 0.15).max(30.0);
    let crush_sf = if crush_stress > 1e-6 { allow_crush / crush_stress } else { 99.9 };
    let shear_sf = if shear_stress > 1e-6 { allow_shear / shear_stress } else { 99.9 };
    let crush_ok = crush_stress <= allow_crush;
    let shear_ok = shear_stress <= allow_shear;

    if !crush_ok {
        warnings.push(format!(
            "齿面挤压应力超限：σp={crush_stress:.1} MPa > [σp]={allow_crush:.1} MPa（建议加长配合长度 L 或提升材料强度）"
        ));
    }
    if !shear_ok {
        warnings.push(format!(
            "齿根剪切应力超限：τ={shear_stress:.1} MPa > [τ]={allow_shear:.1} MPa"
        ));
    }
    if torsion_stress > allow_torsion {
        warnings.push(format!(
            "外花键轴心扭转切应力偏高：τt={torsion_stress:.1} MPa > 参考许用值 {allow_torsion:.1} MPa（已计入 KA={:.2}）",
            input.ka
        ));
    }
    if input.fit_length > 1.5 * d {
        warnings.push(format!(
            "配合长度 L={:.1} mm > 1.5·D={:.1} mm，轴向载荷分布不均加剧，可适当增大 Km",
            input.fit_length,
            1.5 * d
        ));
    }

    Ok(SplineResult {
        standard: input.standard,
        m,
        z,
        alpha_deg: input.alpha_deg,
        root_form: input.root_form,
        x: input.x,
        designation_int,
        designation_ext,
        designation_pair,
        d,
        db,
        p,
        cf_mm,
        dei,
        dei_max,
        dii,
        dii_max,
        dii_it_grade,
        dfei_max,
        e_basic,
        ri_min_mm,
        dee,
        dee_min,
        die,
        die_min,
        dfee_min,
        s_basic,
        re_min_mm,
        esv_um,
        fp_mm,
        ff_mm,
        fbeta_mm,
        fbeta_actual_mm,
        fbeta_table22_um,
        total_tol_mm,
        mach_tol_mm,
        lambda_mm,
        ev_min,
        ev_max,
        e_min,
        e_max,
        sv_max,
        sv_min,
        s_max,
        s_min,
        cv_min_um,
        cv_max_um,
        c_eff_min_um,
        esv_table_ref: esv_row,
        esv_2008_row,
        fr_table_val_mm: fr_val,
        fr_b1_um,
        pin_int_rec,
        pin_int_formula_mm,
        pin_int,
        mi_basic,
        mi_max,
        mi_min,
        mi_coeff_k: mi_k,
        pin_ext_rec,
        pin_ext_formula_mm,
        pin_ext,
        me_basic,
        me_max,
        me_min,
        me_coeff_k: me_k,
        k_span,
        wk_basic,
        wk_max,
        wk_min,
        wk_prev,
        wk_next,
        jaso_row,
        jaso_em_selected,
        jaso_ew_selected,
        strength: StrengthResult {
            torque_nm,
            power_kw,
            speed_rpm,
            contact_height_mm: h_w,
            crush_stress_mpa: crush_stress,
            allow_crush_mpa: allow_crush,
            crush_sf,
            shear_stress_mpa: shear_stress,
            allow_shear_mpa: allow_shear,
            shear_sf,
            torsion_stress_mpa: torsion_stress,
            crush_ok,
            shear_ok,
        },
        warnings,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_gb3478_1995_legacy_30deg_flat() {
        let input = SplineInput {
            standard: SplineStandard::Gb3478_1995,
            m: 1.5,
            z: 20,
            alpha_deg: 30.0,
            root_form: RootForm::Flat,
            tol_grade: 5,
            ext_fit: ExtFitClass::F,
            ..Default::default()
        };
        let res = calculate(&input).unwrap();
        assert!((res.d - 30.0).abs() < 1e-6);
        assert!((res.dei - 32.25).abs() < 1e-6);
        assert!((res.dii - 28.5).abs() < 1e-6);
        assert!((res.dee - 31.5).abs() < 1e-6);
        assert!((res.die - 27.75).abs() < 1e-6);
        assert!(res.mi_min < res.mi_max);
        assert!(res.me_min < res.me_max);
        assert!(res.me_basic > res.d);
        assert!(res.mi_basic < res.d);
        assert!((res.mi_basic - 27.597).abs() < 0.05, "mi={}", res.mi_basic);
        assert!(res.cv_min_um > 0.0);
    }

    #[test]
    fn test_gb3478_2008_appendix_c1_c2_internal() {
        // C.1: INT 25z×1.0m×30P×5H GB/T 3478.1—2008
        let c1 = SplineInput {
            standard: SplineStandard::Gb3478_2008,
            m: 1.0,
            z: 25,
            alpha_deg: 30.0,
            root_form: RootForm::Flat,
            tol_grade: 5,
            ext_fit: ExtFitClass::H,
            fit_length: 12.5,
            use_std_lambda_len: true,
            custom_pin_int: Some(1.80),
            ..Default::default()
        };
        let r1 = calculate(&c1).unwrap();
        assert!((r1.d - 25.0).abs() < 1e-6);
        assert!((r1.db - 21.65064).abs() < 1e-4);
        assert!((r1.dei - 26.50).abs() < 1e-4);
        assert!((r1.dei_max - 26.71).abs() < 1e-4);
        assert!((r1.dfei_max - 26.20).abs() < 1e-4);
        assert!((r1.dii - 24.09).abs() < 0.01);
        assert!((r1.dii_max - 24.22).abs() < 0.01);
        assert!((r1.total_tol_mm - 0.055).abs() < 0.001);
        assert!((r1.lambda_mm - 0.023).abs() < 0.001);
        assert!((r1.mi_max - 22.324).abs() < 0.005, "c1 mi_max={}", r1.mi_max);
        assert!((r1.mi_min - 22.260).abs() < 0.005, "c1 mi_min={}", r1.mi_min);
        assert!((r1.pin_int_formula_mm.unwrap() - 1.79).abs() < 0.01);
        assert_eq!(r1.designation_int, "INT 25z×1m×30P×5H GB/T 3478.1—2008");

        // C.2: INT 25z×1.0m×30R×7H GB/T 3478.1—2008
        let c2 = SplineInput {
            standard: SplineStandard::Gb3478_2008,
            m: 1.0,
            z: 25,
            alpha_deg: 30.0,
            root_form: RootForm::Fillet,
            tol_grade: 7,
            ext_fit: ExtFitClass::H,
            fit_length: 12.5,
            use_std_lambda_len: true,
            custom_pin_int: Some(1.90),
            ..Default::default()
        };
        let r2 = calculate(&c2).unwrap();
        assert!((r2.dei - 26.80).abs() < 1e-4);
        assert!((r2.dei_max - 27.01).abs() < 1e-4);
        assert!((r2.total_tol_mm - 0.138).abs() < 0.001);
        assert!((r2.lambda_mm - 0.048).abs() < 0.001);
        assert!((r2.pin_int_formula_mm.unwrap() - 1.879).abs() < 0.01);
        assert!((r2.mi_max - 22.161).abs() < 0.005, "c2 mi_max={}", r2.mi_max);
        assert!((r2.mi_min - 21.981).abs() < 0.005, "c2 mi_min={}", r2.mi_min);
    }

    #[test]
    fn test_gb3478_2008_appendix_c3_c5_external() {
        // C.3: EXT 25z×1.0m×30R×4h
        let c3 = SplineInput {
            standard: SplineStandard::Gb3478_2008,
            m: 1.0,
            z: 25,
            alpha_deg: 30.0,
            root_form: RootForm::Fillet,
            tol_grade: 4,
            ext_fit: ExtFitClass::H,
            fit_length: 12.5,
            use_std_lambda_len: true,
            custom_pin_ext: Some(2.00),
            ..Default::default()
        };
        let r3 = calculate(&c3).unwrap();
        assert!((r3.dee - 26.00).abs() < 1e-4);
        assert!((r3.dee_min - 25.87).abs() < 1e-4);
        assert!((r3.die - 23.20).abs() < 1e-4);
        assert!((r3.die_min - 22.99).abs() < 1e-4);
        assert!((r3.me_max - 28.124).abs() < 0.005, "c3 me_max={}", r3.me_max);
        assert!((r3.me_min - 28.095).abs() < 0.005, "c3 me_min={}", r3.me_min);

        // C.5: EXT 25z×1.0m×30P×5js
        let c5 = SplineInput {
            standard: SplineStandard::Gb3478_2008,
            m: 1.0,
            z: 25,
            alpha_deg: 30.0,
            root_form: RootForm::Flat,
            tol_grade: 5,
            ext_fit: ExtFitClass::Js,
            fit_length: 12.5,
            use_std_lambda_len: true,
            custom_pin_ext: Some(2.00),
            custom_k: Some(5),
            ..Default::default()
        };
        let r5 = calculate(&c5).unwrap();
        assert!((r5.esv_um - 27.5).abs() < 0.5);
        assert!((r5.me_max - 28.155).abs() < 0.005, "c5 me_max={}", r5.me_max);
        assert!((r5.me_min - 28.105).abs() < 0.005, "c5 me_min={}", r5.me_min);
        assert!((r5.wk_min - 13.383).abs() < 0.005, "c5 wk_min={}", r5.wk_min);
        assert!((r5.wk_max - 13.410).abs() < 0.005, "c5 wk_max={}", r5.wk_max);

        // 验证 serde 向后兼容旧版历史 JSON 中的 "Gb3478"
        let old_std: SplineStandard = serde_json::from_str("\"Gb3478\"").unwrap();
        assert_eq!(old_std, SplineStandard::Gb3478_1995);
    }

    #[test]
    fn test_gb3478_2008_45deg_fillet() {
        let input = SplineInput {
            standard: SplineStandard::Gb3478_2008,
            m: 1.0,
            z: 24,
            alpha_deg: 45.0,
            root_form: RootForm::Fillet,
            ext_fit: ExtFitClass::F,
            ..Default::default()
        };
        let res = calculate(&input).unwrap();
        assert!((res.d - 24.0).abs() < 1e-6);
        assert!((res.dei - 25.2).abs() < 1e-6);
        // 2008 表 24：D=24 (>18~30)、45°、f 级时 Die 上偏差为 -13 µm = -0.013 mm
        assert!((res.die - (22.8 - 0.013)).abs() < 1e-6, "die={}", res.die);
        assert!(res.mi_basic < res.d);
        assert!(res.me_basic > res.d);

        let mut h_in = input;
        h_in.ext_fit = ExtFitClass::H;
        let rh = calculate(&h_in).unwrap();
        assert!((rh.die - 22.8).abs() < 1e-6);
    }

    #[test]
    fn test_jaso_lookup_matches_datahj() {
        let input = SplineInput {
            standard: SplineStandard::Jaso,
            m: 1.0,
            z: 6,
            jaso_fit: JasoFitClass::B,
            ..Default::default()
        };
        let res = calculate(&input).unwrap();
        let row = res.jaso_row.expect("m=1.0 z=6 应命中 JASO 表");
        assert_eq!(row.emm, "+0.058/0");
        assert_eq!(row.emb, "-0.010/-0.070");
        assert_eq!(row.ewb, "0/-0.047");
    }

    #[test]
    fn test_gb3478_exact_deviation_limits_with_lambda() {
        // 验证 GB/T 3478.1 第 6 章正统定义：λ = 0.6*sqrt(Fp²+ff²+Fβ²), E_min = E + λ, E_max = E + λ + T
        let input = SplineInput {
            m: 10.0,
            z: 45,
            alpha_deg: 30.0,
            root_form: RootForm::Flat,
            tol_grade: 7,
            manual_spline_dev: true,
            manual_fp_mm: 0.207,
            manual_ff_mm: 0.138,
            manual_fbeta_mm: 0.038,
            manual_t_mm: 0.187,
            custom_pin_int: Some(19.0),
            ..Default::default()
        };
        let res = calculate(&input).unwrap();
        assert!((res.lambda_mm - 0.15100).abs() < 1e-4);
        assert!((res.e_min - (res.ev_min + res.lambda_mm)).abs() < 1e-9);
        assert!((res.e_max - (res.e_min + 0.187)).abs() < 1e-9);
        assert!((res.mi_min - 419.7803).abs() < 0.005, "mi_min={}", res.mi_min);
        assert!((res.mi_max - 420.1312).abs() < 0.005, "mi_max={}", res.mi_max);
        // 外花键：S_max = Sv_max - λ, S_min = S_max - T
        assert!((res.s_max - (res.sv_max - res.lambda_mm)).abs() < 1e-9);
        assert!((res.s_min - (res.s_max - 0.187)).abs() < 1e-9);
    }

    #[test]
    fn test_odd_tooth_pins_and_invalid_input() {
        let input = SplineInput {
            m: 2.0,
            z: 19,
            alpha_deg: 30.0,
            ..Default::default()
        };
        let res = calculate(&input).unwrap();
        assert!(res.me_basic > res.d);
        assert!(res.mi_basic < res.d);

        let mut bad = SplineInput::default();
        bad.z = 3;
        assert!(calculate(&bad).is_err());
    }

    #[test]
    fn test_backlash_factor_not_double_counted_and_pin_warning() {
        let input = SplineInput {
            standard: SplineStandard::Gb3478_2008,
            m: 2.0,
            z: 20,
            alpha_deg: 30.0,
            ext_fit: ExtFitClass::H,
            backlash_factor: 0.05, // 0.05 * 2.0 = 0.100 mm = 100 µm
            custom_pin_ext: Some(0.1), // 极端小量棒，应触发越界告警
            ..Default::default()
        };
        let res = calculate(&input).unwrap();
        // H 配合 esv=0，纯公差带最小作用齿隙 cv_min_um = 0，含附加齿隙 c_eff_min_um = 100 µm（不再翻倍为 200）
        assert!((res.cv_min_um - 0.0).abs() < 1e-6);
        assert!((res.c_eff_min_um - 100.0).abs() < 1e-6);
        assert!(res.warnings.iter().any(|w| w.contains("外花键量棒直径")));
    }
}
